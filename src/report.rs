//! The dashboard's view model: everything the UI renders, in one JSON
//! document. The same document is embedded in static exports.

use crate::codes::{carc_label, procedure_label};
use crate::detect::{self, Config, Drift};
use crate::model::{Dataset, week_start};
use crate::stats;
use chrono::{Datelike, Duration, NaiveDate, Weekday};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};

#[derive(Serialize)]
pub struct Report {
    pub meta: Meta,
    pub kpis: Kpis,
    pub drifts: Vec<Drift>,
    pub payers: Vec<PayerProfile>,
    pub files: Vec<FileRow>,
    pub warnings: Vec<String>,
    pub worklist: crate::worklist::Worklist,
    pub rules: crate::rules::RuleBook,
    pub underpaid: crate::underpay::Underpaid,
    pub matching: crate::matching::Matching,
    pub analytics: crate::analytics::Analytics,
}

#[derive(Serialize)]
pub struct Meta {
    pub product: &'static str,
    pub version: &'static str,
    pub generated_at: String,
    pub source: String,
    pub synthetic: bool,
    pub files: usize,
    pub remittances: usize,
    pub claims: usize,
    pub lines: usize,
    pub payers: usize,
    pub first_date: Option<NaiveDate>,
    pub last_date: Option<NaiveDate>,
    pub total_billed: f64,
    pub total_paid: f64,
    pub recent_window_days: i64,
}

#[derive(Serialize, Default)]
pub struct Kpis {
    pub active: usize,
    pub critical: usize,
    pub high: usize,
    pub medium: usize,
    pub low: usize,
    pub monthly_at_risk: f64,
    pub ar_delayed: f64,
    pub resolved: usize,
    pub improvements: usize,
    pub stable_payers: usize,
    pub denial_rate: f64,
    pub denial_rate_recent: f64,
    pub weekly_denial_rate: Vec<f64>,
    /// Whether there is any history before the recent window to compare with.
    pub baseline: bool,
}

#[derive(Serialize)]
pub struct FileRow {
    pub kind: &'static str,
    pub name: String,
    pub payer: String,
    pub payment_date: Option<NaiveDate>,
    pub claims: usize,
    pub lines: usize,
    pub paid: f64,
    pub billed: f64,
    /// For acknowledgments: the 837 transaction sets a 999 answers.
    #[serde(skip_serializing_if = "is_zero")]
    pub batches: usize,
    pub bytes: usize,
    pub warnings: usize,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

#[derive(Serialize)]
pub struct CarcRate {
    pub carc: String,
    pub label: String,
    pub normal: f64,
    pub recent: f64,
}

#[derive(Serialize)]
pub struct CodeProfile {
    pub code: String,
    pub label: String,
    pub lines: usize,
    pub share: f64,
    pub denial_normal: f64,
    pub denial_recent: f64,
    pub allowed_normal: f64,
    pub allowed_recent: f64,
    pub weekly_denial: Vec<f64>,
    pub drifting: bool,
}

#[derive(Serialize)]
pub struct WeekPoint {
    pub t: NaiveDate,
    pub lines: f64,
    pub paid: f64,
    pub denial: f64,
}

#[derive(Serialize)]
pub struct PayerProfile {
    pub id: String,
    pub name: String,
    /// Too little history to have learned a normal yet.
    pub learning: bool,
    pub lines: usize,
    pub claims: usize,
    pub billed: f64,
    pub paid: f64,
    pub share_of_paid: f64,
    pub paid_to_billed: f64,
    pub denial_normal: f64,
    pub denial_recent: f64,
    pub days_normal: f64,
    pub days_recent: f64,
    pub cadence: String,
    pub cadence_days: Vec<String>,
    pub method: String,
    pub remits: usize,
    pub first_seen: Option<NaiveDate>,
    pub last_seen: Option<NaiveDate>,
    pub top_carcs: Vec<CarcRate>,
    pub codes: Vec<CodeProfile>,
    pub weekly: Vec<WeekPoint>,
    pub drift_ids: Vec<String>,
    pub stability: u32,
    pub state: &'static str,
}

const RECENT_DAYS: i64 = 90;

fn weekday_short(w: Weekday) -> &'static str {
    match w {
        Weekday::Mon => "Mon",
        Weekday::Tue => "Tue",
        Weekday::Wed => "Wed",
        Weekday::Thu => "Thu",
        Weekday::Fri => "Fri",
        Weekday::Sat => "Sat",
        Weekday::Sun => "Sun",
    }
}

/// Learn the payer's payment rhythm from its remittance dates.
fn cadence(dates: &[NaiveDate]) -> (String, Vec<String>) {
    let mut ds = dates.to_vec();
    ds.sort();
    ds.dedup();
    if ds.len() < 4 {
        return ("Too few payments to learn".into(), Vec::new());
    }
    let mut hist: BTreeMap<u32, usize> = BTreeMap::new();
    for d in &ds {
        *hist.entry(d.weekday().num_days_from_monday()).or_default() += 1;
    }
    let mut by: Vec<(u32, usize)> = hist.into_iter().collect();
    by.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let total = ds.len();
    let mut picked = Vec::new();
    let mut covered = 0;
    for (wd, n) in &by {
        if covered as f64 / total as f64 >= 0.85 || picked.len() >= 3 {
            break;
        }
        picked.push(*wd);
        covered += n;
    }
    picked.sort();
    let names: Vec<String> = picked
        .iter()
        .map(|w| weekday_short(Weekday::try_from(*w as u8).unwrap_or(Weekday::Mon)).to_string())
        .collect();
    let gaps: Vec<f64> = ds
        .windows(2)
        .map(|w| (w[1] - w[0]).num_days() as f64)
        .collect();
    let gap = stats::median(&gaps);
    let label = if covered as f64 / (total as f64) < 0.7 {
        "Irregular".to_string()
    } else if picked.len() == 1 && gap >= 12.0 {
        format!("Every other {}", names[0])
    } else if picked.len() == 1 {
        format!("Weekly on {}", names[0])
    } else {
        format!("{}\u{00d7} weekly", picked.len())
    };
    (label, names)
}

/// Build the report, stamped with the local time.
#[cfg(feature = "cli")]
pub fn build(ds: &Dataset, cfg: &Config) -> Report {
    build_at(ds, cfg, chrono::Local::now().fixed_offset())
}

/// Build the report as of `now`. The browser engine passes its own clock,
/// since WebAssembly has none.
pub fn build_at(ds: &Dataset, cfg: &Config, now: chrono::DateTime<chrono::FixedOffset>) -> Report {
    let all = ds;
    let drifts = detect::detect(all, cfg);
    let range = all.date_range();
    // Profiles and KPIs describe first-pass adjudication, like detection.
    let first_pass = all.first_pass();
    let ds: &Dataset = &first_pass;
    let last = range.map(|r| r.1).unwrap_or_else(|| now.date_naive());
    let recent_start = last - Duration::days(RECENT_DAYS);
    let total_paid: f64 = ds.lines.iter().map(|l| l.paid).sum();

    // Weekly overall denial rate (last 26 weeks) for the KPI sparkline.
    let mut wk: BTreeMap<NaiveDate, (f64, f64)> = BTreeMap::new();
    for l in &ds.lines {
        let e = wk.entry(week_start(l.remit)).or_default();
        e.1 += 1.0;
        if l.denied {
            e.0 += 1.0;
        }
    }
    let weekly_denial_rate: Vec<f64> = wk
        .values()
        .rev()
        .take(26)
        .rev()
        .map(|(k, n)| k / n)
        .collect();

    let rate = |pred: &dyn Fn(&crate::model::Line) -> bool| {
        let (mut k, mut n) = (0.0, 0.0);
        for l in ds.lines.iter().filter(|l| pred(l)) {
            n += 1.0;
            if l.denied {
                k += 1.0;
            }
        }
        if n > 0.0 { k / n } else { 0.0 }
    };

    let mut payers = Vec::new();
    for (pi, meta) in ds.payers.iter().enumerate() {
        let p = pi as u16;
        let lines: Vec<&crate::model::Line> = ds.lines.iter().filter(|l| l.payer == p).collect();
        if lines.is_empty() {
            continue;
        }
        let claims: Vec<&crate::model::ClaimFact> =
            ds.claims.iter().filter(|c| c.payer == p).collect();
        let billed: f64 = lines.iter().map(|l| l.charge).sum();
        let paid: f64 = lines.iter().map(|l| l.paid).sum();
        // Normal is learned before any active deterioration began, so a
        // months-old drift does not leak into the payer's baseline.
        let normal_end = drifts
            .iter()
            .filter(|d| d.payer_id == meta.key && d.status == "active" && d.direction == "worse")
            .map(|d| d.onset)
            .min()
            .map(|o| o.min(recent_start))
            .unwrap_or(recent_start);
        let norm = |l: &crate::model::Line| l.remit < normal_end;
        let rec = |l: &crate::model::Line| l.remit >= recent_start;
        let den = |xs: Vec<&crate::model::Line>| {
            if xs.is_empty() {
                0.0
            } else {
                xs.iter().filter(|l| l.denied).count() as f64 / xs.len() as f64
            }
        };
        let denial_normal = den(lines.iter().copied().filter(|l| norm(l)).collect());
        let denial_recent = den(lines.iter().copied().filter(|l| rec(l)).collect());
        let lag_of = |recent: bool| {
            let xs: Vec<f64> = claims
                .iter()
                .filter(|c| {
                    if recent {
                        c.remit >= recent_start
                    } else {
                        c.remit < normal_end
                    }
                })
                .filter_map(|c| c.lag_days().map(|x| x as f64))
                .collect();
            stats::median(&xs)
        };
        let (cad, cad_days) = cadence(&meta.remit_dates);
        let method = meta
            .methods
            .iter()
            .max_by_key(|(k, v)| (**v, std::cmp::Reverse((*k).clone())))
            .map(|(m, _)| match m.as_str() {
                "ACH" => "EFT (ACH)".to_string(),
                "CHK" => "Paper check".to_string(),
                "NON" => "No payment".to_string(),
                "FWT" => "Wire".to_string(),
                "BOP" => "Financial institution option".to_string(),
                "VCC" => "Virtual card".to_string(),
                other => other.to_string(),
            })
            .unwrap_or_default();

        // Reason-code incidence, normal vs recent.
        let n_norm = lines.iter().filter(|l| norm(l)).count().max(1) as f64;
        let n_rec = lines.iter().filter(|l| rec(l)).count().max(1) as f64;
        let mut carc_n: HashMap<u32, (f64, f64)> = HashMap::new();
        for l in &lines {
            for (c, _) in &l.adj {
                let e = carc_n.entry(*c).or_default();
                if l.remit < normal_end {
                    e.0 += 1.0;
                } else if l.remit >= recent_start {
                    e.1 += 1.0;
                }
            }
        }
        let mut top_carcs: Vec<CarcRate> = carc_n
            .iter()
            .map(|(c, (a, b))| {
                let key = ds.carcs.name(*c).to_string();
                let reason = key.split_once('-').map(|x| x.1).unwrap_or("").to_string();
                CarcRate {
                    label: carc_label(&reason).to_string(),
                    carc: key,
                    normal: a / n_norm,
                    recent: b / n_rec,
                }
            })
            .collect();
        top_carcs.sort_by(|a, b| {
            b.normal
                .max(b.recent)
                .total_cmp(&a.normal.max(a.recent))
                .then(a.carc.cmp(&b.carc))
        });
        top_carcs.truncate(6);

        // Per-procedure learned norms.
        let mut by_code: HashMap<u32, Vec<&crate::model::Line>> = HashMap::new();
        for l in &lines {
            by_code.entry(l.code).or_default().push(l);
        }
        let weeks: Vec<NaiveDate> = (0..52)
            .rev()
            .map(|i| week_start(last) - Duration::weeks(i))
            .collect();
        let drift_codes: Vec<String> = drifts
            .iter()
            .filter(|d| d.payer_id == meta.key && d.status == "active" && d.direction == "worse")
            .filter_map(|d| d.code.clone())
            .collect();
        let mut codes: Vec<CodeProfile> = by_code
            .iter()
            .map(|(c, ls)| {
                let name = ds.codes.name(*c).to_string();
                let allowed = |recent: bool| {
                    let xs: Vec<f64> = ls
                        .iter()
                        .filter(|l| {
                            let d = l.dos.unwrap_or(l.remit);
                            !l.denied
                                && l.paid > 0.0
                                && if recent {
                                    d >= recent_start
                                } else {
                                    d < normal_end
                                }
                        })
                        .map(|l| l.allowed / l.units)
                        .collect();
                    stats::median(&xs)
                };
                let mut wmap: HashMap<NaiveDate, (f64, f64)> = HashMap::new();
                for l in ls {
                    let e = wmap.entry(week_start(l.remit)).or_default();
                    e.1 += 1.0;
                    if l.denied {
                        e.0 += 1.0;
                    }
                }
                // Four-week rolling denial rate keeps sparse weeks readable.
                let weekly_denial = weeks
                    .iter()
                    .map(|w| {
                        let (mut k, mut n) = (0.0, 0.0);
                        for j in 0..4 {
                            if let Some((a, b)) = wmap.get(&(*w - Duration::weeks(j))) {
                                k += a;
                                n += b;
                            }
                        }
                        if n > 0.0 { k / n } else { 0.0 }
                    })
                    .collect();
                CodeProfile {
                    label: procedure_label(&name),
                    drifting: drift_codes.contains(&name) || drift_codes.iter().any(|d| d == "ALL"),
                    lines: ls.len(),
                    share: ls.len() as f64 / lines.len() as f64,
                    denial_normal: den(ls.iter().copied().filter(|l| norm(l)).collect()),
                    denial_recent: den(ls.iter().copied().filter(|l| rec(l)).collect()),
                    allowed_normal: allowed(false),
                    allowed_recent: allowed(true),
                    weekly_denial,
                    code: name,
                }
            })
            .collect();
        codes.sort_by(|a, b| b.lines.cmp(&a.lines).then(a.code.cmp(&b.code)));

        let mut wmap: BTreeMap<NaiveDate, (f64, f64, f64)> = BTreeMap::new();
        for l in &lines {
            let e = wmap.entry(week_start(l.remit)).or_default();
            e.0 += 1.0;
            e.1 += l.paid;
            if l.denied {
                e.2 += 1.0;
            }
        }
        let weekly = weeks
            .iter()
            .map(|w| {
                let (n, pd, k) = wmap.get(w).copied().unwrap_or_default();
                WeekPoint {
                    t: *w,
                    lines: n,
                    paid: pd,
                    denial: if n > 0.0 { k / n } else { 0.0 },
                }
            })
            .collect();

        let mine: Vec<&Drift> = drifts.iter().filter(|d| d.payer_id == meta.key).collect();
        let penalty: u32 = mine
            .iter()
            .filter(|d| d.status == "active" && d.direction == "worse")
            .map(|d| match d.severity {
                "critical" => 34,
                "high" => 22,
                "medium" => 12,
                _ => 5,
            })
            .sum();
        let stability = 100u32.saturating_sub(penalty).max(8);
        let recovered = mine.iter().any(|d| {
            d.status == "resolved"
                && d.direction == "worse"
                && d.resolved_on.is_some_and(|r| (last - r).num_days() <= 120)
        });
        let improving = mine
            .iter()
            .any(|d| d.status == "active" && d.direction == "better");
        let first_seen = meta.remit_dates.iter().min().copied();
        let learning =
            mine.is_empty() && (first_seen.is_none_or(|f| f >= recent_start) || lines.len() < 40);
        let state = match stability {
            _ if learning => "Learning",
            90..=100 if recovered => "Recovered",
            90..=100 if improving => "Improving",
            90..=100 => "Stable",
            70..=89 => "Shifting",
            _ => "Drifting",
        };
        let mut rd = meta.remit_dates.clone();
        rd.sort();
        payers.push(PayerProfile {
            id: meta.key.clone(),
            name: meta.name.clone(),
            learning,
            lines: lines.len(),
            claims: claims.len(),
            billed,
            paid,
            share_of_paid: if total_paid > 0.0 {
                paid / total_paid
            } else {
                0.0
            },
            paid_to_billed: if billed > 0.0 { paid / billed } else { 0.0 },
            denial_normal,
            denial_recent,
            days_normal: lag_of(false),
            days_recent: lag_of(true),
            cadence: cad,
            cadence_days: cad_days,
            method,
            remits: rd.len(),
            first_seen: rd.first().copied(),
            last_seen: rd.last().copied(),
            top_carcs,
            codes,
            weekly,
            drift_ids: mine.iter().map(|d| d.id.clone()).collect(),
            stability,
            state,
        });
    }
    payers.sort_by(|a, b| {
        a.stability
            .cmp(&b.stability)
            .then(b.paid.total_cmp(&a.paid))
    });

    let active: Vec<&Drift> = drifts
        .iter()
        .filter(|d| d.status == "active" && d.direction == "worse")
        .collect();
    let kpis = Kpis {
        active: active.len(),
        critical: active.iter().filter(|d| d.severity == "critical").count(),
        high: active.iter().filter(|d| d.severity == "high").count(),
        medium: active.iter().filter(|d| d.severity == "medium").count(),
        low: active.iter().filter(|d| d.severity == "low").count(),
        monthly_at_risk: active.iter().map(|d| d.impact_monthly.max(0.0)).sum(),
        ar_delayed: active
            .iter()
            .filter(|d| d.metric == "days")
            .map(|d| d.impact_total.max(0.0))
            .sum(),
        resolved: drifts.iter().filter(|d| d.status == "resolved").count(),
        improvements: drifts.iter().filter(|d| d.direction == "better").count(),
        stable_payers: payers.iter().filter(|p| p.stability >= 90).count(),
        denial_rate: rate(&|l| l.remit < recent_start),
        denial_rate_recent: rate(&|l| l.remit >= recent_start),
        weekly_denial_rate,
        baseline: ds.lines.iter().any(|l| l.remit < recent_start),
    };

    let rules = crate::rules::mine(ds, &drifts);
    let worklist = crate::worklist::build(all, &drifts, &rules);
    let underpaid = crate::underpay::build(all, &drifts);
    let matching = crate::matching::build(all, &drifts);
    let mut files: Vec<FileRow> = all
        .files
        .iter()
        .map(|f| FileRow {
            kind: f.kind,
            name: f.name.clone(),
            payer: f.payer.clone(),
            payment_date: f.payment_date,
            claims: f.claims,
            lines: f.lines,
            paid: f.paid,
            billed: f.billed,
            batches: if f.kind == "ack" { f.remittances } else { 0 },
            bytes: f.bytes,
            warnings: f.warnings.len(),
        })
        .collect();
    // Fee schedules first, then claims sent and their acknowledgments, then
    // remittances newest first.
    let rank = |k: &str| match k {
        "contract" => 0,
        "sent" => 1,
        "ack" => 2,
        _ => 3,
    };
    files.sort_by(|a, b| {
        rank(a.kind)
            .cmp(&rank(b.kind))
            .then(b.payment_date.cmp(&a.payment_date))
            .then(a.name.cmp(&b.name))
    });

    Report {
        meta: Meta {
            product: "Payer Drift",
            version: env!("CARGO_PKG_VERSION"),
            generated_at: now.format("%Y-%m-%dT%H:%M:%S%:z").to_string(),
            source: all.source.clone(),
            synthetic: all.synthetic,
            files: all.files.len(),
            remittances: all.files.iter().map(|f| f.remittances).sum(),
            claims: all.claims.len(),
            lines: all.lines.len(),
            payers: payers.len(),
            first_date: range.map(|r| r.0),
            last_date: range.map(|r| r.1),
            total_billed: all.lines.iter().map(|l| l.charge).sum(),
            total_paid: all.lines.iter().map(|l| l.paid).sum(),
            recent_window_days: RECENT_DAYS,
        },
        kpis,
        drifts,
        payers,
        files,
        warnings: all.warnings.iter().take(200).cloned().collect(),
        worklist,
        rules,
        underpaid,
        matching,
        analytics: crate::analytics::build(all),
    }
}
