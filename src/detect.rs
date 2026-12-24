//! Drift detection: turns the facts table into ranked, explained alerts.
//!
//! Three families of series are learned per payer:
//!
//! * **Adjustment incidence**: for every payer × procedure × reason code
//!   (and payer × all procedures × reason code), the share of service lines
//!   that carry the reason, bucketed by remittance date.
//! * **Allowed amount**: per payer × procedure, the allowed amount per unit
//!   on paid lines, bucketed by date of service (fee schedules key on DOS).
//! * **Payment velocity**: per payer, days from service to payment.
//!
//! Each series is segmented with likelihood-ratio change-point tests
//! (see `stats`). Changes are grouped into episodes, filtered by effect size,
//! sized in dollars and written up as a sentence a biller can act on.

use crate::codes::{self, carc_label, group_label, procedure_label, rarc_label};
use crate::model::{Dataset, week_start};
use crate::stats::{self, BernBucket, GaussBucket, Split, SplitRules};
use chrono::NaiveDate;
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};

const ALL: u32 = u32::MAX;

#[derive(Debug, Clone)]
pub struct Config {
    pub rate_threshold: f64,
    pub amount_threshold: f64,
    pub lag_threshold: f64,
    pub min_lines: f64,
    pub min_days: i64,
    pub min_hits_after: f64,
    pub min_rate_delta: f64,
    pub min_amount_rel: f64,
    pub min_lag_days: f64,
    pub max_changes: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            rate_threshold: 14.0,
            amount_threshold: 30.0,
            lag_threshold: 30.0,
            min_lines: 20.0,
            min_days: 21,
            min_hits_after: 8.0,
            min_rate_delta: 0.05,
            min_amount_rel: 0.03,
            min_lag_days: 5.0,
            max_changes: 3,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Part {
    pub k: &'static str,
    pub t: String,
}

fn part(k: &'static str, t: impl Into<String>) -> Part {
    Part { k, t: t.into() }
}

#[derive(Debug, Clone, Serialize)]
pub struct Regime {
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub value: f64,
    pub lo: f64,
    pub hi: f64,
    pub n: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub k: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Point {
    pub t: NaiveDate,
    pub v: f64,
    pub n: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Example {
    pub pcn: String,
    pub payer_claim_id: String,
    pub dos: Option<NaiveDate>,
    pub remit: NaiveDate,
    pub code: String,
    pub modifiers: String,
    pub billed: f64,
    pub paid: f64,
    pub detail: String,
    pub remarks: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AffectedCode {
    pub code: String,
    pub label: String,
    pub before: f64,
    pub after: f64,
    pub lines_after: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct RemarkShare {
    pub code: String,
    pub label: String,
    pub share: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Drift {
    pub id: String,
    pub kind: &'static str,
    pub kind_label: &'static str,
    pub direction: &'static str,
    pub severity: &'static str,
    pub status: &'static str,
    pub payer_id: String,
    pub payer: String,
    pub code: Option<String>,
    pub code_label: String,
    pub carc: Option<String>,
    pub carc_label: String,
    pub group_label: String,
    pub headline: String,
    pub headline_parts: Vec<Part>,
    pub summary: String,
    pub onset: NaiveDate,
    pub resolved_on: Option<NaiveDate>,
    pub as_of: NaiveDate,
    pub metric: &'static str,
    pub before: Regime,
    pub after: Regime,
    pub delta: f64,
    pub delta_rel: f64,
    pub llr: f64,
    pub p_value: f64,
    pub confidence: f64,
    pub impact_monthly: f64,
    pub impact_total: f64,
    pub impact_label: String,
    pub lines_after: f64,
    pub affected_codes: Vec<AffectedCode>,
    pub insights: Vec<String>,
    pub remarks: Vec<RemarkShare>,
    pub series: Vec<Point>,
    pub regimes: Vec<Regime>,
    pub examples: Vec<Example>,
    pub explanation: String,
    pub playbook: Vec<String>,
    pub method: String,
    #[serde(skip)]
    pub rank: f64,
}

// ---------------------------------------------------------------------------
// formatting helpers (shared with the CLI)

pub fn fmt_money(v: f64) -> String {
    let neg = v < 0.0;
    let r = v.abs().round() as i64;
    let s = r.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    format!("{}${}", if neg { "-" } else { "" }, out)
}

pub fn fmt_money_cents(v: f64) -> String {
    let whole = fmt_money(v.trunc());
    format!(
        "{}.{:02}",
        whole,
        ((v.abs().fract()) * 100.0).round() as i64 % 100
    )
}

pub fn fmt_pct(v: f64) -> String {
    let p = v * 100.0;
    if p > 0.0 && p < 0.1 {
        "<0.1%".into()
    } else {
        format!("{p:.1}%")
    }
}

pub fn fmt_int(v: f64) -> String {
    let s = fmt_money(v);
    s.replacen('$', "", 1)
}

pub fn fmt_date(d: NaiveDate) -> String {
    d.format("%B %-d, %Y").to_string()
}

fn slug(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_string()
}

// ---------------------------------------------------------------------------
// episodes

#[derive(Debug, Clone, Copy)]
struct Episode {
    before: usize,
    /// First regime after the change (onset).
    first: usize,
    /// Last regime of the episode (current level).
    after: usize,
    resolved_regime: Option<usize>,
    llr: f64,
}

/// Regime index ranges `[lo, hi)` over buckets, given sorted change points.
fn regimes_of(splits: &[Split], len: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut lo = 0;
    for s in splits {
        out.push((lo, s.idx));
        lo = s.idx;
    }
    out.push((lo, len));
    out
}

/// Group same-direction changes and pair a deterioration with its recovery.
fn episodes(values: &[f64], splits: &[Split]) -> Vec<Episode> {
    if splits.is_empty() {
        return Vec::new();
    }
    // (first change, last change, sign, max llr); change j sits between regime j-1 and j.
    let mut groups: Vec<(usize, usize, f64, f64)> = Vec::new();
    for j in 1..values.len() {
        let sign = (values[j] - values[j - 1]).signum();
        let llr = splits[j - 1].llr;
        match groups.last_mut() {
            Some(g) if g.2 == sign => {
                g.1 = j;
                g.3 = g.3.max(llr);
            }
            _ => groups.push((j, j, sign, llr)),
        }
    }
    let mut out = Vec::new();
    let mut e = 0;
    while e < groups.len() {
        let (first, last, sign, llr) = groups[e];
        let before = first - 1;
        let after = last;
        if e + 1 < groups.len() && groups[e + 1].2 != sign {
            let ret = groups[e + 1].1;
            let gap = (values[after] - values[before]).abs();
            if (values[ret] - values[before]).abs() <= 0.35 * gap {
                out.push(Episode {
                    before,
                    first,
                    after,
                    resolved_regime: Some(groups[e + 1].0),
                    llr,
                });
                e += 2;
                continue;
            }
        }
        if e == groups.len() - 1 {
            out.push(Episode {
                before,
                first,
                after,
                resolved_regime: None,
                llr,
            });
        }
        e += 1;
    }
    out
}

// ---------------------------------------------------------------------------

struct Ctx<'a> {
    ds: &'a Dataset,
    cfg: &'a Config,
    as_of: NaiveDate,
    /// payer × code → typical allowed per line on paid lines (expected value).
    expected: HashMap<(u16, u32), f64>,
    /// claim → contiguous `[start, end)` range of its lines.
    claim_range: Vec<(usize, usize)>,
}

fn months(a: NaiveDate, b: NaiveDate) -> f64 {
    (((b - a).num_days() + 7) as f64 / 30.44).max(0.25)
}

fn severity_for(direction: &str, impact: f64, rate_after: Option<f64>, delta: f64) -> &'static str {
    if direction == "better" {
        return "positive";
    }
    let big_rate = rate_after
        .map(|r| r >= 0.3 && delta >= 0.2)
        .unwrap_or(false);
    if impact >= 3000.0 || big_rate {
        "critical"
    } else if impact >= 1000.0 || (rate_after.is_some() && delta >= 0.1) {
        "high"
    } else if impact >= 250.0 {
        "medium"
    } else {
        "low"
    }
}

fn severity_rank(s: &str) -> f64 {
    match s {
        "critical" => 4.0,
        "high" => 3.0,
        "medium" => 2.0,
        "low" => 1.0,
        _ => 0.0,
    }
}

pub fn detect(ds: &Dataset, cfg: &Config) -> Vec<Drift> {
    let Some(as_of) = ds.last_date() else {
        return Vec::new();
    };
    // Learn from first-pass decisions only: a later appeal or resubmission
    // outcome is not how the payer adjudicates new claims.
    let first_pass = ds.first_pass();
    let ds: &Dataset = &first_pass;
    let mut expected_acc: HashMap<(u16, u32), Vec<f64>> = HashMap::new();
    for l in ds.lines.iter().filter(|l| !l.denied && l.paid > 0.0) {
        expected_acc
            .entry((l.payer, l.code))
            .or_default()
            .push(l.allowed);
        expected_acc
            .entry((l.payer, ALL))
            .or_default()
            .push(l.allowed);
    }
    let expected = expected_acc
        .into_iter()
        .map(|(k, v)| (k, stats::median(&v)))
        .collect();
    let mut claim_range = vec![(0usize, 0usize); ds.claims.len()];
    for (i, l) in ds.lines.iter().enumerate() {
        let r = &mut claim_range[l.claim as usize];
        if r.1 == 0 {
            r.0 = i;
        }
        r.1 = i + 1;
    }
    let ctx = Ctx {
        ds,
        cfg,
        as_of,
        expected,
        claim_range,
    };

    let mut drifts = Vec::new();
    drifts.extend(rate_drifts(&ctx));
    drifts.extend(amount_drifts(&ctx));
    drifts.extend(lag_drifts(&ctx));

    for d in &mut drifts {
        let status_w = if d.status == "active" { 10.0 } else { 0.0 };
        let dir_w = if d.direction == "worse" { 100.0 } else { 0.0 };
        d.rank = dir_w
            + status_w
            + severity_rank(d.severity) * 10.0
            + (d.impact_monthly.abs() + 1.0).log10();
    }
    drifts.sort_by(|a, b| b.rank.total_cmp(&a.rank).then(b.onset.cmp(&a.onset)));
    drifts
}

// ---------------------------------------------------------------------------
// adjustment-incidence drifts

fn rate_drifts(ctx: &Ctx) -> Vec<Drift> {
    let ds = ctx.ds;
    let mut n_map: HashMap<(u16, u32), BTreeMap<NaiveDate, f64>> = HashMap::new();
    let mut k_map: HashMap<(u16, u32, u32), BTreeMap<NaiveDate, f64>> = HashMap::new();
    for l in &ds.lines {
        for code in [l.code, ALL] {
            *n_map
                .entry((l.payer, code))
                .or_default()
                .entry(l.remit)
                .or_default() += 1.0;
            for (carc, _) in &l.adj {
                *k_map
                    .entry((l.payer, code, *carc))
                    .or_default()
                    .entry(l.remit)
                    .or_default() += 1.0;
            }
        }
    }
    let rules = SplitRules {
        min_n: ctx.cfg.min_lines,
        min_days: ctx.cfg.min_days,
    };
    let mut code_level = Vec::new();
    let mut payer_level = Vec::new();

    let mut keys: Vec<_> = k_map.keys().copied().collect();
    keys.sort();
    for key in keys {
        let (p, code, carc) = key;
        let kseries = &k_map[&key];
        let total_k: f64 = kseries.values().sum();
        if total_k < 6.0 {
            continue;
        }
        let nseries = &n_map[&(p, code)];
        let buckets: Vec<BernBucket> = nseries
            .iter()
            .map(|(d, n)| BernBucket {
                date: *d,
                n: *n,
                k: kseries.get(d).copied().unwrap_or(0.0),
            })
            .collect();
        let splits = stats::segment(&buckets, ctx.cfg.rate_threshold, ctx.cfg.max_changes, |b| {
            stats::best_bern_split(b, &rules)
        });
        if splits.is_empty() {
            continue;
        }
        let regs = regimes_of(&splits, buckets.len());
        let sums: Vec<(f64, f64)> = regs
            .iter()
            .map(|&(lo, hi)| {
                buckets[lo..hi]
                    .iter()
                    .fold((0.0, 0.0), |a, b| (a.0 + b.k, a.1 + b.n))
            })
            .collect();
        let values: Vec<f64> = sums.iter().map(|(k, n)| k / n).collect();
        for ep in episodes(&values, &splits) {
            let (kb, nb) = sums[ep.before];
            let (ka, na) = sums[ep.first..=ep.after]
                .iter()
                .fold((0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
            let (rb, ra) = (kb / nb, ka / na);
            let worse = ra > rb;
            let delta = ra - rb;
            if worse {
                let novel = kb == 0.0;
                let ok_delta = delta >= ctx.cfg.min_rate_delta || (novel && ra >= 0.03);
                if !ok_delta || ra < 2.0 * rb || ka < ctx.cfg.min_hits_after {
                    continue;
                }
            } else if -delta < ctx.cfg.min_rate_delta || ra > 0.5 * rb || kb < 10.0 {
                continue;
            }
            let reg = |i: usize| {
                let (lo, hi) = regs[i];
                let (k, n) = sums[i];
                let (wl, wh) = stats::wilson(k, n);
                Regime {
                    start: buckets[lo].date,
                    end: buckets[hi - 1].date,
                    value: k / n,
                    lo: wl,
                    hi: wh,
                    n,
                    k: Some(k),
                }
            };
            let before = reg(ep.before);
            let after = {
                let (wl, wh) = stats::wilson(ka, na);
                Regime {
                    start: buckets[regs[ep.first].0].date,
                    end: buckets[regs[ep.after].1 - 1].date,
                    value: ka / na,
                    lo: wl,
                    hi: wh,
                    n: na,
                    k: Some(ka),
                }
            };
            let resolved_on = ep.resolved_regime.map(|r| buckets[regs[r].0].date);
            let all_regs: Vec<Regime> = (0..regs.len()).map(reg).collect();
            let d = build_rate_drift(
                ctx,
                p,
                code,
                carc,
                before,
                after,
                resolved_on,
                ep.llr,
                buckets.len(),
                all_regs,
            );
            if code == ALL {
                payer_level.push(d);
            } else {
                code_level.push(d);
            }
        }
    }
    rollup(ctx, code_level, payer_level)
}

#[allow(clippy::too_many_arguments)]
fn build_rate_drift(
    ctx: &Ctx,
    p: u16,
    code: u32,
    carc: u32,
    before: Regime,
    after: Regime,
    resolved_on: Option<NaiveDate>,
    llr: f64,
    candidates: usize,
    regimes: Vec<Regime>,
) -> Drift {
    let ds = ctx.ds;
    let payer = &ds.payers[p as usize];
    let carc_key = ds.carcs.name(carc).to_string();
    let (group, reason) = carc_key.split_once('-').unwrap_or(("", &carc_key));
    let code_name = if code == ALL {
        "ALL".to_string()
    } else {
        ds.codes.name(code).to_string()
    };
    let worse = after.value > before.value;
    let end = resolved_on
        .map(|d| d - chrono::Duration::days(1))
        .unwrap_or(ctx.as_of);

    // Lines hit in the after-regime.
    let in_series = |l: &crate::model::Line| l.payer == p && (code == ALL || l.code == code);
    let after_lines: Vec<usize> = ds
        .lines
        .iter()
        .enumerate()
        .filter(|(_, l)| in_series(l) && l.remit >= after.start && l.remit <= after.end)
        .map(|(i, _)| i)
        .collect();
    let hits: Vec<usize> = after_lines
        .iter()
        .copied()
        .filter(|&i| ds.lines[i].adj.iter().any(|(c, _)| *c == carc))
        .collect();
    // Size the change from whichever regime holds the adjustments.
    let sizing: Vec<usize> = if worse {
        hits.clone()
    } else {
        ds.lines
            .iter()
            .enumerate()
            .filter(|(_, l)| in_series(l) && l.remit >= before.start && l.remit <= before.end)
            .filter(|(_, l)| l.adj.iter().any(|(c, _)| *c == carc))
            .map(|(i, _)| i)
            .collect()
    };
    let denied_share = if sizing.is_empty() {
        0.0
    } else {
        sizing.iter().filter(|&&i| ds.lines[i].denied).count() as f64 / sizing.len() as f64
    };
    let mean_adj = if sizing.is_empty() {
        0.0
    } else {
        sizing
            .iter()
            .map(|&i| {
                ds.lines[i]
                    .adj
                    .iter()
                    .find(|(c, _)| *c == carc)
                    .map(|x| x.1)
                    .unwrap_or(0.0)
            })
            .sum::<f64>()
            / sizing.len() as f64
    };

    let kind: &'static str = if !worse {
        "improvement"
    } else if before.k == Some(0.0) {
        "new_code"
    } else if denied_share >= 0.5 {
        "denial_spike"
    } else {
        "adjustment_spike"
    };
    let kind_label = match kind {
        "improvement" => "Improvement",
        "new_code" => "New denial reason",
        "denial_spike" => "Denial spike",
        _ => "Reduction spike",
    };

    // Dollar impact.
    let per_line = if denied_share >= 0.5 {
        ctx.expected.get(&(p, code)).copied().unwrap_or(mean_adj)
    } else {
        mean_adj
    };
    let lines_per_month = after.n / months(after.start, after.end);
    let delta = after.value - before.value;
    let monthly = delta * lines_per_month * per_line;
    let total = delta * after.n * per_line;
    let direction = if worse { "worse" } else { "better" };
    let impact_metric = if resolved_on.is_some() {
        total.abs()
    } else {
        monthly.abs()
    };
    let severity = severity_for(direction, impact_metric, Some(after.value), delta.abs());

    let date_s = fmt_date(after.start);
    let verb_denying = if kind == "adjustment_spike" {
        "reducing"
    } else {
        "denying"
    };
    let code_part = if code == ALL {
        part("code", "claims")
    } else {
        part("code", code_name.clone())
    };
    let mut parts = vec![part("payer", payer.name.clone())];
    match (worse, resolved_on) {
        (true, None) => {
            parts.push(part("text", format!(" began {verb_denying} ")));
            parts.push(code_part);
            parts.push(part("text", " with "));
            parts.push(part("carc", carc_key.clone()));
            parts.push(part("text", " on "));
            parts.push(part("date", date_s.clone()));
            parts.push(part("text", "."));
        }
        (true, Some(r)) => {
            parts.push(part("text", format!(" was {verb_denying} ")));
            parts.push(code_part);
            parts.push(part("text", " with "));
            parts.push(part("carc", carc_key.clone()));
            parts.push(part("text", " from "));
            parts.push(part("date", fmt_date(after.start)));
            parts.push(part("text", " until "));
            parts.push(part("date", fmt_date(r)));
            parts.push(part("text", "."));
        }
        (false, _) => {
            parts.push(part("text", " stopped denying "));
            parts.push(code_part);
            parts.push(part("text", " with "));
            parts.push(part("carc", carc_key.clone()));
            parts.push(part("text", " on "));
            parts.push(part("date", date_s.clone()));
            parts.push(part("text", "."));
        }
    }
    let headline: String = parts.iter().map(|p| p.t.as_str()).collect();
    let scope = if code == ALL {
        "across all codes".to_string()
    } else {
        format!("for {code_name}")
    };
    let rate_word = if kind == "adjustment_spike" {
        "Reduction rate"
    } else {
        "Denial rate"
    };
    let summary = match (worse, resolved_on) {
        (true, None) => format!(
            "{rate_word} with {carc_key} {scope} rose from {} to {}: {} of {} lines since onset.",
            fmt_pct(before.value),
            fmt_pct(after.value),
            fmt_int(after.k.unwrap_or(0.0)),
            fmt_int(after.n)
        ),
        (true, Some(r)) => format!(
            "{rate_word} with {carc_key} {scope} jumped from {} to {} for {} days, then returned to {}.",
            fmt_pct(before.value),
            fmt_pct(after.value),
            (r - after.start).num_days(),
            fmt_pct(
                regimes
                    .iter()
                    .find(|g| g.start == r)
                    .map(|g| g.value)
                    .unwrap_or(before.value)
            )
        ),
        (false, _) => format!(
            "{rate_word} with {carc_key} {scope} fell from {} to {} across {} lines since the change.",
            fmt_pct(before.value),
            fmt_pct(after.value),
            fmt_int(after.n)
        ),
    };
    let impact_label = match (worse, resolved_on) {
        (true, None) => format!("{} / month at risk", fmt_money(monthly)),
        (true, Some(_)) => format!("{} lost during episode", fmt_money(total)),
        (false, _) => format!("{} / month recovered", fmt_money(-monthly)),
    };

    // Evidence and insights.
    let mut insights = Vec::new();
    let mut remark_counts: HashMap<String, usize> = HashMap::new();
    for &i in &sizing {
        for r in &ds.lines[i].remarks {
            *remark_counts.entry(r.clone()).or_default() += 1;
        }
    }
    let mut remarks: Vec<RemarkShare> = remark_counts
        .into_iter()
        .map(|(c, n)| RemarkShare {
            label: rarc_label(&c).to_string(),
            code: c,
            share: n as f64 / sizing.len().max(1) as f64,
        })
        .collect();
    remarks.sort_by(|a, b| b.share.total_cmp(&a.share).then(a.code.cmp(&b.code)));
    remarks.truncate(3);

    if worse && code != ALL && !hits.is_empty() {
        // Co-billed procedures on the same claim (bundling signal).
        let mut co: HashMap<u32, usize> = HashMap::new();
        for &i in &hits {
            let (s0, s1) = ctx.claim_range[ds.lines[i].claim as usize];
            let mut seen = Vec::new();
            for l in ds.lines[s0..s1].iter().filter(|l| l.code != code) {
                if !seen.contains(&l.code) {
                    seen.push(l.code);
                    *co.entry(l.code).or_default() += 1;
                }
            }
        }
        if let Some((&c, &n)) = co.iter().max_by_key(|(c, n)| (**n, std::cmp::Reverse(**c))) {
            let share = n as f64 / hits.len() as f64;
            if share >= 0.5 && matches!(reason, "97" | "236" | "59" | "4") {
                insights.push(format!(
                    "{} of affected lines were billed on the same claim as {} ({}).",
                    fmt_pct(share).replace(".0%", "%"),
                    ds.codes.name(c),
                    procedure_label(ds.codes.name(c)).to_lowercase()
                ));
            }
        }
        if matches!(reason, "97" | "236" | "59") {
            let with_mod = hits
                .iter()
                .filter(|&&i| {
                    ds.lines[i]
                        .modifiers
                        .split(':')
                        .any(|m| matches!(m, "59" | "XE" | "XS" | "XP" | "XU"))
                })
                .count() as f64
                / hits.len() as f64;
            insights.push(format!(
                "{} of affected lines carried a distinct-service modifier (59, XE, XP, XS or XU).",
                fmt_pct(with_mod).replace(".0%", "%")
            ));
        }
        // Cross-payer comparison over the same window.
        let (mut on, mut ok) = (0.0, 0.0);
        for l in ds
            .lines
            .iter()
            .filter(|l| l.payer != p && l.code == code && l.remit >= after.start && l.remit <= end)
        {
            on += 1.0;
            if l.adj.iter().any(|(c, _)| *c == carc) {
                ok += 1.0;
            }
        }
        if on >= 30.0 {
            insights.push(format!(
                "Other payers applied {carc_key} to {code_name} on {} of {} lines over the same period, so this is specific to {}.",
                fmt_pct(ok / on),
                fmt_int(on),
                payer.name
            ));
        }
    }
    if kind == "new_code" {
        insights.insert(
            0,
            format!(
                "{} had never used {carc_key} on {} before {}, across {} earlier lines.",
                payer.name,
                if code == ALL {
                    "any code".to_string()
                } else {
                    code_name.clone()
                },
                fmt_date(after.start),
                fmt_int(before.n)
            ),
        );
    }
    if let Some(top) = remarks.first()
        && top.share >= 0.3
    {
        let lead = if worse { "appears on" } else { "accompanied" };
        let tail = if worse {
            "of affected lines"
        } else {
            "of these denials before the change"
        };
        insights.push(format!(
            "Remark {} {lead} {} {tail}: \u{201c}{}\u{201d}.",
            top.code,
            fmt_pct(top.share).replace(".0%", "%"),
            top.label
        ));
    }

    let mut examples: Vec<Example> = hits
        .iter()
        .rev()
        .take(8)
        .map(|&i| {
            let l = &ds.lines[i];
            let c = &ds.claims[l.claim as usize];
            let amt = l
                .adj
                .iter()
                .find(|(c, _)| *c == carc)
                .map(|x| x.1)
                .unwrap_or(0.0);
            Example {
                pcn: c.pcn.clone(),
                payer_claim_id: c.payer_claim_id.clone(),
                dos: l.dos,
                remit: l.remit,
                code: ds.codes.name(l.code).to_string(),
                modifiers: l.modifiers.clone(),
                billed: l.charge,
                paid: l.paid,
                detail: format!("{carc_key} {}", fmt_money_cents(amt)),
                remarks: l.remarks.clone(),
            }
        })
        .collect();
    if !worse {
        examples.clear();
    }

    // Weekly series for the chart.
    let mut weekly: BTreeMap<NaiveDate, (f64, f64)> = BTreeMap::new();
    for l in ds.lines.iter().filter(|l| in_series(l)) {
        let e = weekly.entry(week_start(l.remit)).or_default();
        e.1 += 1.0;
        if l.adj.iter().any(|(c, _)| *c == carc) {
            e.0 += 1.0;
        }
    }
    let series = weekly
        .into_iter()
        .map(|(t, (k, n))| Point { t, v: k / n, n })
        .collect();

    let p_value = stats::p_value(llr, candidates);
    let explanation = format!(
        "{} ({}): {}.",
        carc_key,
        group_label(group),
        carc_label(reason)
    );
    let playbook = if worse {
        codes::playbook(
            group,
            reason,
            if code == ALL { None } else { Some(&code_name) },
        )
    } else {
        codes::playbook_improvement()
    };
    let method = format!(
        "Bernoulli change-point on {} remittance dates. LLR {:.1} at the onset; {} lines in the baseline ({} to {}) against {} lines after.",
        candidates,
        llr,
        fmt_int(before.n),
        before.start.format("%b %-d, %Y"),
        before.end.format("%b %-d, %Y"),
        fmt_int(after.n)
    );

    Drift {
        id: slug(&format!(
            "{}-{}-{}-{}-{}",
            kind, payer.name, code_name, carc_key, after.start
        )),
        kind,
        kind_label,
        direction,
        severity,
        status: if resolved_on.is_some() {
            "resolved"
        } else {
            "active"
        },
        payer_id: payer.key.clone(),
        payer: payer.name.clone(),
        code: Some(code_name.clone()),
        code_label: procedure_label(&code_name),
        carc: Some(carc_key.clone()),
        carc_label: carc_label(reason).to_string(),
        group_label: group_label(group).to_string(),
        headline,
        headline_parts: parts,
        summary,
        onset: after.start,
        resolved_on,
        as_of: ctx.as_of,
        metric: "rate",
        delta,
        delta_rel: if before.value > 0.0 {
            delta / before.value
        } else {
            f64::INFINITY.min(99.0)
        },
        before,
        after: after.clone(),
        llr,
        p_value,
        confidence: 1.0 - p_value,
        impact_monthly: monthly,
        impact_total: total,
        impact_label,
        lines_after: after.n,
        affected_codes: Vec::new(),
        insights,
        remarks,
        series,
        regimes,
        examples,
        explanation,
        playbook,
        method,
        rank: 0.0,
    }
}

/// Decide whether a payer-wide drift is really payer-wide, then drop the
/// per-code alerts it explains (or drop it in favour of the one code).
fn rollup(ctx: &Ctx, mut code_level: Vec<Drift>, payer_level: Vec<Drift>) -> Vec<Drift> {
    let ds = ctx.ds;
    let mut kept = Vec::new();
    for mut w in payer_level {
        let Some(p) = ds.payers.iter().position(|m| m.key == w.payer_id) else {
            continue;
        };
        let carc = ds
            .carcs
            .get(w.carc.as_deref().unwrap_or(""))
            .unwrap_or(u32::MAX);
        let mut per_code: HashMap<u32, (f64, f64, f64, f64)> = HashMap::new();
        for l in ds.lines.iter().filter(|l| l.payer as usize == p) {
            let hit = l.adj.iter().any(|(c, _)| *c == carc) as u8 as f64;
            let e = per_code.entry(l.code).or_default();
            if l.remit >= w.before.start && l.remit <= w.before.end {
                e.0 += hit;
                e.1 += 1.0;
            } else if l.remit >= w.after.start && l.remit <= w.after.end {
                e.2 += hit;
                e.3 += 1.0;
            }
        }
        let mut excess: Vec<(u32, f64, f64, f64, f64)> = per_code
            .iter()
            .map(|(&c, &(kb, nb, ka, na))| {
                let pb = if nb > 0.0 { kb / nb } else { 0.0 };
                (
                    c,
                    ka - na * pb,
                    pb,
                    if na > 0.0 { ka / na } else { 0.0 },
                    na,
                )
            })
            .collect();
        excess.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
        let total: f64 = excess.iter().map(|e| e.1).sum();
        if total.abs() < 1e-9 {
            continue;
        }
        let top_share = excess.first().map(|e| e.1 / total).unwrap_or(1.0);
        if top_share >= 0.7 {
            continue;
        }
        w.affected_codes = excess
            .iter()
            .filter(|e| e.1 / total >= 0.03 && e.4 >= 5.0)
            .map(|e| AffectedCode {
                code: ds.codes.name(e.0).to_string(),
                label: procedure_label(ds.codes.name(e.0)),
                before: e.2,
                after: e.3,
                lines_after: e.4,
            })
            .collect();
        let n_aff = w.affected_codes.len();
        w.insights.insert(
            0,
            format!(
                "Payer-wide: spread across {n_aff} procedure codes; no single code accounts for more than {} of the excess.",
                fmt_pct(top_share).replace(".0%", "%")
            ),
        );
        code_level.retain(|c| {
            !(c.payer_id == w.payer_id
                && c.carc == w.carc
                && c.direction == w.direction
                && (c.onset - w.onset).num_days().abs() <= 21)
        });
        kept.push(w);
    }
    kept.extend(code_level);
    kept
}

// ---------------------------------------------------------------------------
// allowed-amount drifts

/// One observation: (date, value, index into lines or claims).
type Obs = (NaiveDate, f64, usize);

fn amount_drifts(ctx: &Ctx) -> Vec<Drift> {
    let ds = ctx.ds;
    let mut series: HashMap<(u16, u32), Vec<Obs>> = HashMap::new();
    for (i, l) in ds.lines.iter().enumerate() {
        if l.denied || l.paid <= 0.0 || l.allowed <= 0.0 {
            continue;
        }
        let d = l.dos.unwrap_or(l.remit);
        series
            .entry((l.payer, l.code))
            .or_default()
            .push((d, l.allowed / l.units, i));
    }
    let rules = SplitRules {
        min_n: ctx.cfg.min_lines,
        min_days: ctx.cfg.min_days,
    };
    let mut out = Vec::new();
    let mut keys: Vec<_> = series.keys().copied().collect();
    keys.sort();
    for key in keys {
        let mut vals = series.remove(&key).unwrap_or_default();
        if vals.len() < (ctx.cfg.min_lines * 2.0) as usize {
            continue;
        }
        vals.sort_by(|a, b| a.0.cmp(&b.0).then(a.2.cmp(&b.2)));
        // A fee schedule change moves every line; a line paid short on its
        // own (fewer units, a one-off reduction) is an underpayment, not a
        // change, and would otherwise sway the means.
        let per_unit: Vec<f64> = vals.iter().map(|v| v.1).collect();
        let keep = stats::level_consistent(&per_unit, 15, 0.15);
        let mut k = keep.into_iter();
        vals.retain(|_| k.next().unwrap_or(true));
        let raw: Vec<f64> = vals.iter().map(|v| v.1).collect();
        let med = stats::median(&raw);
        let keyed: Vec<(NaiveDate, f64)> = vals.iter().map(|v| (v.0, v.1)).collect();
        let sigma = stats::robust_sigma_grouped(&keyed)
            .max(0.004 * med.abs())
            .max(0.01);
        let mut b: BTreeMap<NaiveDate, GaussBucket> = BTreeMap::new();
        for (d, v, _) in &vals {
            let e = b.entry(*d).or_insert(GaussBucket {
                date: *d,
                n: 0.0,
                sum: 0.0,
                sumsq: 0.0,
            });
            e.n += 1.0;
            e.sum += v;
            e.sumsq += v * v;
        }
        let buckets: Vec<GaussBucket> = b.into_values().collect();
        let splits = stats::segment(
            &buckets,
            ctx.cfg.amount_threshold,
            ctx.cfg.max_changes,
            |s| stats::best_mean_split(s, sigma, &rules),
        );
        if splits.is_empty() {
            continue;
        }
        let regs = regimes_of(&splits, buckets.len());
        let span_reg = |a: usize, b: usize| {
            let (s, e) = (buckets[regs[a].0].date, buckets[regs[b].1 - 1].date);
            let xs: Vec<f64> = vals
                .iter()
                .filter(|v| v.0 >= s && v.0 <= e)
                .map(|v| v.1)
                .collect();
            let (m, l, h) = stats::mean_ci(&xs);
            Regime {
                start: s,
                end: e,
                value: m,
                lo: l,
                hi: h,
                n: xs.len() as f64,
                k: None,
            }
        };
        let all: Vec<Regime> = (0..regs.len()).map(|i| span_reg(i, i)).collect();
        let values: Vec<f64> = all.iter().map(|r| r.value).collect();
        for ep in episodes(&values, &splits) {
            let before = all[ep.before].clone();
            let after = span_reg(ep.first, ep.after);
            let rel = (after.value - before.value) / before.value;
            if rel.abs() < ctx.cfg.min_amount_rel {
                continue;
            }
            let resolved_on = ep.resolved_regime.map(|r| all[r].start);
            out.push(build_amount_drift(
                ctx,
                key,
                &vals,
                before,
                after,
                resolved_on,
                ep.llr,
                buckets.len(),
                all.clone(),
            ));
        }
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn build_amount_drift(
    ctx: &Ctx,
    key: (u16, u32),
    vals: &[(NaiveDate, f64, usize)],
    before: Regime,
    after: Regime,
    resolved_on: Option<NaiveDate>,
    llr: f64,
    candidates: usize,
    regimes: Vec<Regime>,
) -> Drift {
    let ds = ctx.ds;
    let (p, code) = key;
    let payer = &ds.payers[p as usize];
    let code_name = ds.codes.name(code).to_string();
    let delta = after.value - before.value;
    let rel = delta / before.value;
    let worse = delta < 0.0;
    let direction = if worse { "worse" } else { "better" };
    let units_after: f64 = vals
        .iter()
        .filter(|v| v.0 >= after.start && v.0 <= after.end)
        .map(|v| ds.lines[v.2].units)
        .sum();
    let monthly = -delta * units_after / months(after.start, after.end);
    let total = -delta * units_after;
    let impact_metric = if resolved_on.is_some() {
        total.abs()
    } else {
        monthly.abs()
    };
    let severity = severity_for(direction, impact_metric, None, 0.0);
    let pct = format!("{:.1}%", rel.abs() * 100.0);
    let verb = if worse { "cut" } else { "raised" };
    let mut parts = vec![
        part("payer", payer.name.clone()),
        part("text", format!(" {verb} the allowed amount for ")),
        part("code", code_name.clone()),
        part("text", " by "),
        part("num", pct.clone()),
    ];
    match resolved_on {
        None => {
            parts.push(part("text", " on "));
            parts.push(part("date", fmt_date(after.start)));
        }
        Some(r) => {
            parts.push(part("text", " from "));
            parts.push(part("date", fmt_date(after.start)));
            parts.push(part("text", " until "));
            parts.push(part("date", fmt_date(r)));
        }
    }
    parts.push(part("text", "."));
    let headline: String = parts.iter().map(|p| p.t.as_str()).collect();
    let summary = format!(
        "Average allowed per unit moved from {} to {} for dates of service from {}, across {} paid lines.",
        fmt_money_cents(before.value),
        fmt_money_cents(after.value),
        after.start.format("%b %-d, %Y"),
        fmt_int(after.n)
    );
    let impact_label = match (worse, resolved_on) {
        (true, None) => format!("{} / month underpaid", fmt_money(monthly)),
        (true, Some(_)) => format!("{} underpaid during episode", fmt_money(total)),
        (false, _) => format!("{} / month more", fmt_money(-monthly)),
    };
    let mut insights = vec![format!(
        "The change keys on date of service, not payment date, which is the pattern of a fee-schedule update effective {}.",
        fmt_date(after.start)
    )];
    let others: Vec<f64> = ds
        .lines
        .iter()
        .filter(|l| {
            l.payer != p
                && l.code == code
                && !l.denied
                && l.paid > 0.0
                && l.dos.unwrap_or(l.remit) >= after.start
        })
        .map(|l| l.allowed / l.units)
        .collect();
    let others_before: Vec<f64> = ds
        .lines
        .iter()
        .filter(|l| {
            l.payer != p
                && l.code == code
                && !l.denied
                && l.paid > 0.0
                && l.dos.unwrap_or(l.remit) < after.start
        })
        .map(|l| l.allowed / l.units)
        .collect();
    if others.len() >= 30 && others_before.len() >= 30 {
        let ob = stats::median(&others_before);
        let oa = stats::median(&others);
        insights.push(format!(
            "Other payers' allowed amounts for {code_name} moved {}% over the same dates, so the change is specific to {}.",
            format!("{:+.1}", (oa - ob) / ob * 100.0).replace('-', "\u{2212}"),
            payer.name
        ));
    }
    insights.push(format!(
        "95% interval for the new average: {} to {}.",
        fmt_money_cents(after.lo),
        fmt_money_cents(after.hi)
    ));

    let examples = vals
        .iter()
        .rev()
        .filter(|v| v.0 >= after.start)
        .take(8)
        .map(|v| {
            let l = &ds.lines[v.2];
            let c = &ds.claims[l.claim as usize];
            Example {
                pcn: c.pcn.clone(),
                payer_claim_id: c.payer_claim_id.clone(),
                dos: l.dos,
                remit: l.remit,
                code: code_name.clone(),
                modifiers: l.modifiers.clone(),
                billed: l.charge,
                paid: l.paid,
                detail: format!(
                    "{} / unit vs {}",
                    fmt_money_cents(v.1),
                    fmt_money_cents(before.value)
                ),
                remarks: l.remarks.clone(),
            }
        })
        .collect();

    let mut weekly: BTreeMap<NaiveDate, (f64, f64)> = BTreeMap::new();
    for v in vals {
        let e = weekly.entry(week_start(v.0)).or_default();
        e.0 += v.1;
        e.1 += 1.0;
    }
    let series = weekly
        .into_iter()
        .map(|(t, (s, n))| Point { t, v: s / n, n })
        .collect();
    let p_value = stats::p_value(llr, candidates);
    let n_before = regimes_n_before(&regimes, &after);
    Drift {
        id: slug(&format!("allowed-{}-{}-{}", payer.name, code_name, after.start)),
        kind: if worse { "payment_cut" } else { "payment_raise" },
        kind_label: if worse { "Payment cut" } else { "Payment increase" },
        direction,
        severity,
        status: if resolved_on.is_some() { "resolved" } else { "active" },
        payer_id: payer.key.clone(),
        payer: payer.name.clone(),
        code: Some(code_name.clone()),
        code_label: procedure_label(&code_name),
        carc: None,
        carc_label: String::new(),
        group_label: String::new(),
        headline,
        headline_parts: parts,
        summary,
        onset: after.start,
        resolved_on,
        as_of: ctx.as_of,
        metric: "amount",
        delta,
        delta_rel: rel,
        before,
        after: after.clone(),
        llr,
        p_value,
        confidence: 1.0 - p_value,
        impact_monthly: monthly,
        impact_total: total,
        impact_label,
        lines_after: after.n,
        affected_codes: Vec::new(),
        insights,
        remarks: Vec::new(),
        series,
        regimes,
        examples,
        explanation: "Allowed amount is what the payer agrees the service is worth: paid plus patient responsibility. A step change on paid lines points to a fee-schedule or contract change, not to denials.".into(),
        playbook: if worse { codes::playbook_payment_cut(&code_name) } else { codes::playbook_improvement() },
        method: format!(
            "Gaussian mean-shift change-point on {} dates of service, robust noise scale. LLR {:.1}; {} paid lines before against {} after.",
            candidates,
            llr,
            fmt_int(n_before),
            fmt_int(after.n)
        ),
        rank: 0.0,
    }
}

fn regimes_n_before(regimes: &[Regime], after: &Regime) -> f64 {
    regimes
        .iter()
        .filter(|r| r.end < after.start)
        .map(|r| r.n)
        .sum()
}

// ---------------------------------------------------------------------------
// payment-velocity drifts

fn lag_drifts(ctx: &Ctx) -> Vec<Drift> {
    let ds = ctx.ds;
    let mut out = Vec::new();
    let rules = SplitRules {
        min_n: ctx.cfg.min_lines,
        min_days: ctx.cfg.min_days,
    };
    for (p, payer) in ds.payers.iter().enumerate() {
        let mut vals: Vec<(NaiveDate, f64, usize)> = ds
            .claims
            .iter()
            .enumerate()
            .filter(|(_, c)| c.payer as usize == p)
            .filter_map(|(i, c)| c.lag_days().map(|l| (c.remit, l as f64, i)))
            .collect();
        if vals.len() < 100 {
            continue;
        }
        vals.sort_by(|a, b| a.0.cmp(&b.0).then(a.2.cmp(&b.2)));
        let logs: Vec<f64> = vals.iter().map(|v| (1.0 + v.1).ln()).collect();
        let keyed: Vec<(NaiveDate, f64)> = vals.iter().zip(&logs).map(|(v, l)| (v.0, *l)).collect();
        let sigma = stats::robust_sigma_grouped(&keyed).max(0.02);
        let mut b: BTreeMap<NaiveDate, GaussBucket> = BTreeMap::new();
        for (v, lv) in vals.iter().zip(&logs) {
            let e = b.entry(v.0).or_insert(GaussBucket {
                date: v.0,
                n: 0.0,
                sum: 0.0,
                sumsq: 0.0,
            });
            e.n += 1.0;
            e.sum += lv;
            e.sumsq += lv * lv;
        }
        let buckets: Vec<GaussBucket> = b.into_values().collect();
        let splits = stats::segment(&buckets, ctx.cfg.lag_threshold, ctx.cfg.max_changes, |s| {
            stats::best_mean_split(s, sigma, &rules)
        });
        if splits.is_empty() {
            continue;
        }
        let regs = regimes_of(&splits, buckets.len());
        let span_reg = |a: usize, b: usize| {
            let (s, e) = (buckets[regs[a].0].date, buckets[regs[b].1 - 1].date);
            let mut xs: Vec<f64> = vals
                .iter()
                .filter(|v| v.0 >= s && v.0 <= e)
                .map(|v| v.1)
                .collect();
            xs.sort_by(|a, b| a.total_cmp(b));
            Regime {
                start: s,
                end: e,
                value: stats::quantile(&xs, 0.5),
                lo: stats::quantile(&xs, 0.25),
                hi: stats::quantile(&xs, 0.75),
                n: xs.len() as f64,
                k: None,
            }
        };
        let all: Vec<Regime> = (0..regs.len()).map(|i| span_reg(i, i)).collect();
        let values: Vec<f64> = all.iter().map(|r| r.value).collect();
        for ep in episodes(&values, &splits) {
            let before = all[ep.before].clone();
            let after = span_reg(ep.first, ep.after);
            let delta = after.value - before.value;
            if delta.abs() < ctx.cfg.min_lag_days || delta.abs() / before.value.max(1.0) < 0.2 {
                continue;
            }
            let resolved_on = ep.resolved_regime.map(|r| all[r].start);
            let worse = delta > 0.0;
            let direction = if worse { "worse" } else { "better" };
            let paid_after: f64 = vals
                .iter()
                .filter(|v| v.0 >= after.start && v.0 <= after.end)
                .map(|v| ds.claims[v.2].paid)
                .sum();
            let per_day = paid_after / ((after.end - after.start).num_days().max(7) as f64);
            let ar = delta * per_day;
            let severity = if !worse {
                "positive"
            } else if delta >= 21.0 {
                "critical"
            } else if delta >= 10.0 {
                "high"
            } else {
                "medium"
            };
            let days = delta.abs().round();
            let mut parts = vec![
                part("payer", payer.name.clone()),
                part("text", " began paying "),
                part("num", format!("{days} days")),
                part("text", if worse { " slower on " } else { " faster on " }),
                part("date", fmt_date(after.start)),
                part("text", "."),
            ];
            if let Some(r) = resolved_on {
                parts = vec![
                    part("payer", payer.name.clone()),
                    part("text", " paid "),
                    part("num", format!("{days} days")),
                    part(
                        "text",
                        if worse {
                            " slower from "
                        } else {
                            " faster from "
                        },
                    ),
                    part("date", fmt_date(after.start)),
                    part("text", " until "),
                    part("date", fmt_date(r)),
                    part("text", "."),
                ];
            }
            let headline: String = parts.iter().map(|p| p.t.as_str()).collect();
            let summary = format!(
                "Median days from service to payment moved from {} to {}; the middle half of claims now take {}\u{2013}{} days.",
                before.value.round(),
                after.value.round(),
                after.lo.round(),
                after.hi.round()
            );
            let mut slowest: Vec<&(NaiveDate, f64, usize)> = vals
                .iter()
                .filter(|v| v.0 >= after.start && v.0 <= after.end)
                .collect();
            slowest.sort_by(|a, b| b.1.total_cmp(&a.1).then(b.0.cmp(&a.0)));
            let examples = slowest
                .into_iter()
                .take(8)
                .map(|v| {
                    let c = &ds.claims[v.2];
                    Example {
                        pcn: c.pcn.clone(),
                        payer_claim_id: c.payer_claim_id.clone(),
                        dos: c.dos,
                        remit: c.remit,
                        code: String::new(),
                        modifiers: String::new(),
                        billed: c.charge,
                        paid: c.paid,
                        detail: format!("{} days to pay", v.1),
                        remarks: Vec::new(),
                    }
                })
                .collect();
            let mut weekly: BTreeMap<NaiveDate, Vec<f64>> = BTreeMap::new();
            for v in &vals {
                weekly.entry(week_start(v.0)).or_default().push(v.1);
            }
            let series = weekly
                .into_iter()
                .map(|(t, xs)| Point {
                    t,
                    v: stats::median(&xs),
                    n: xs.len() as f64,
                })
                .collect();
            let cadence_note = format!(
                "About {} of payments are now waiting an extra {days} days in accounts receivable.",
                fmt_money(ar.abs())
            );
            let p_value = stats::p_value(ep.llr, buckets.len());
            out.push(Drift {
                id: slug(&format!("velocity-{}-{}", payer.name, after.start)),
                kind: if worse { "slowdown" } else { "speedup" },
                kind_label: if worse { "Payment slowdown" } else { "Faster payment" },
                direction,
                severity,
                status: if resolved_on.is_some() { "resolved" } else { "active" },
                payer_id: payer.key.clone(),
                payer: payer.name.clone(),
                code: None,
                code_label: String::new(),
                carc: None,
                carc_label: String::new(),
                group_label: String::new(),
                headline,
                headline_parts: parts,
                summary,
                onset: after.start,
                resolved_on,
                as_of: ctx.as_of,
                metric: "days",
                delta,
                delta_rel: delta / before.value.max(1.0),
                before: before.clone(),
                after: after.clone(),
                llr: ep.llr,
                p_value,
                confidence: 1.0 - p_value,
                impact_monthly: 0.0,
                impact_total: ar,
                impact_label: format!("{} more in A/R", fmt_money(ar.abs())),
                lines_after: after.n,
                affected_codes: Vec::new(),
                insights: vec![
                    cadence_note,
                    "Velocity is measured per claim from first date of service to the payment date (BPR16).".into(),
                ],
                remarks: Vec::new(),
                series,
                regimes: all.clone(),
                examples,
                explanation: "Payment velocity: how long this payer takes to turn a service into cash. A step change usually follows a claims-system migration, a pend backlog or new pre-payment review.".into(),
                playbook: if worse { codes::playbook_slowdown() } else { codes::playbook_improvement() },
                method: format!(
                    "Gaussian mean-shift change-point on log days-to-pay over {} payment dates. LLR {:.1}; {} claims before against {} after.",
                    buckets.len(),
                    ep.llr,
                    fmt_int(before.n),
                    fmt_int(after.n)
                ),
                rank: 0.0,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn money_formatting() {
        assert_eq!(fmt_money(18420.4), "$18,420");
        assert_eq!(fmt_money(-950.0), "-$950");
        assert_eq!(fmt_money_cents(131.4), "$131.40");
        assert_eq!(fmt_pct(0.379), "37.9%");
    }

    #[test]
    fn pairs_spike_with_recovery() {
        let s = |idx| Split { idx, llr: 50.0 };
        let eps = episodes(&[0.01, 0.2, 0.012], &[s(10), s(20)]);
        assert_eq!(eps.len(), 1);
        assert_eq!(eps[0].before, 0);
        assert_eq!(eps[0].after, 1);
        assert_eq!(eps[0].resolved_regime, Some(2));
    }

    #[test]
    fn keeps_latest_unresolved_change() {
        let s = |idx| Split { idx, llr: 50.0 };
        let eps = episodes(&[0.01, 0.2, 0.3], &[s(10), s(20)]);
        assert_eq!(eps.len(), 1);
        assert_eq!(
            (
                eps[0].before,
                eps[0].first,
                eps[0].after,
                eps[0].resolved_regime
            ),
            (0, 1, 2, None)
        );
    }
}
