//! Pre-submission check: claims about to be sent are tested against what was
//! learned from each payer's remittances, so a denial can be fixed before
//! it happens.
//!
//! A line is flagged when it matches a mined denial rule, when the payer
//! recently began denying its code, when the claim was already paid or
//! denied, or when there is nothing learned to check it against. Each line
//! is valued at the payer's recent allowed amount, so the dollars at risk
//! are what the practice would actually lose.

use crate::claims::{self, ClaimIn, LineIn};
use crate::codes;
use crate::detect::{Drift, fmt_date, fmt_int, fmt_money};
use crate::model::{Dataset, display_name};
use crate::report::Report;
use crate::rules::{Cond, Facts, Rule, norm_mod};
use crate::stats::{median, quantile};
use chrono::NaiveDate;
use serde::Serialize;
use std::collections::{HashMap, HashSet};

/// Paid lines per payer and code used for the current price.
const PRICE_LINES: usize = 30;
/// Paid lines needed before "more units than ever paid" is said.
const UNITS_HISTORY: usize = 20;

struct PayerInfo {
    key: String,
    name: String,
    norm: String,
    /// Median allowed share of the charge.
    share: Option<f64>,
    /// The quickest tenth of decisions, in days from service.
    lag_fast: i64,
}

#[derive(Default)]
struct CodeStats {
    paid_lines: usize,
    max_paid_units: f64,
    per_unit: Option<f64>,
}

struct PriorLine {
    code: String,
    dos: Option<NaiveDate>,
    paid: f64,
    reason: Option<String>,
}

struct Prior {
    remit: NaiveDate,
    payer_claim_id: String,
    lines: Vec<PriorLine>,
    worklist: Option<String>,
}

/// What the check needs from the learned data. It owns its copy so a server
/// or the browser engine can keep it and check batch after batch.
pub struct Learned {
    source: String,
    synthetic: bool,
    data_end: Option<NaiveDate>,
    files: usize,
    payers: Vec<PayerInfo>,
    codes: HashMap<(usize, String), CodeStats>,
    history: HashMap<(usize, String), Vec<Prior>>,
    rules: Vec<Rule>,
    drifts: Vec<Drift>,
    /// Contracted rates, which value a line before the payer's history.
    contract: crate::contract::Index,
}

fn normalize_name(s: &str) -> String {
    let s = s.to_uppercase().replace('&', " AND ");
    s.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn is_denial_kind(d: &Drift) -> bool {
    matches!(d.kind, "denial_spike" | "new_code" | "adjustment_spike")
}

fn is_active_worse(d: &Drift) -> bool {
    d.status == "active" && d.direction == "worse"
}

/// Paid lines of one payer and code: (paid date, allowed, units).
type PaidLines = HashMap<(usize, u32), Vec<(NaiveDate, f64, f64)>>;

impl Learned {
    pub fn new(ds: &Dataset, rep: &Report) -> Learned {
        let fp = ds.first_pass();
        let data_end = ds.last_date();

        // Payers, their usual allowed share and quickest turnaround.
        let mut share: Vec<Vec<f64>> = vec![Vec::new(); ds.payers.len()];
        let mut by_code: PaidLines = HashMap::new();
        let mut seen_codes: HashSet<(usize, u32)> = HashSet::new();
        for l in &fp.lines {
            let p = l.payer as usize;
            seen_codes.insert((p, l.code));
            if l.denied || l.paid <= 0.0 {
                continue;
            }
            if l.charge > 0.0 && l.allowed > 0.0 {
                share[p].push((l.allowed / l.charge).min(1.0));
            }
            by_code
                .entry((p, l.code))
                .or_default()
                .push((l.remit, l.allowed, l.units));
        }
        let mut lags: Vec<Vec<f64>> = vec![Vec::new(); ds.payers.len()];
        for c in &fp.claims {
            if let Some(d) = c.lag_days().filter(|d| (0..=730).contains(d)) {
                lags[c.payer as usize].push(d as f64);
            }
        }
        let payers = ds
            .payers
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let mut lg = std::mem::take(&mut lags[i]);
                lg.sort_by(|a, b| a.total_cmp(b));
                PayerInfo {
                    key: p.key.clone(),
                    name: p.name.clone(),
                    norm: normalize_name(&p.name),
                    share: (!share[i].is_empty()).then(|| median(&share[i])),
                    lag_fast: if lg.is_empty() {
                        14
                    } else {
                        quantile(&lg, 0.1).round() as i64
                    },
                }
            })
            .collect();

        // What each code pays now and the most units ever paid on a line.
        let mut codes: HashMap<(usize, String), CodeStats> = HashMap::new();
        for &(p, code) in &seen_codes {
            codes.insert((p, fp.codes.name(code).to_string()), CodeStats::default());
        }
        for ((p, code), mut v) in by_code {
            v.sort_by_key(|x| x.0);
            let st = codes
                .entry((p, fp.codes.name(code).to_string()))
                .or_default();
            st.paid_lines = v.len();
            st.max_paid_units = v.iter().map(|x| x.2).fold(0.0, f64::max);
            let recent: Vec<f64> = v
                .iter()
                .rev()
                .filter(|x| x.1 > 0.0 && x.2 > 0.0)
                .take(PRICE_LINES)
                .map(|x| x.1 / x.2)
                .collect();
            if recent.len() >= 3 {
                st.per_unit = Some(median(&recent));
            }
        }

        // Every decision on every claim number, re-decisions included.
        let worklist: HashSet<&str> = rep.worklist.items.iter().map(|i| i.key.as_str()).collect();
        let ranges = ds.claim_ranges();
        let mut history: HashMap<(usize, String), Vec<Prior>> = HashMap::new();
        for (ci, c) in ds.claims.iter().enumerate() {
            let (s0, s1) = ranges[ci];
            let lines: Vec<PriorLine> = ds.lines[s0..s1]
                .iter()
                .map(|l| {
                    let reason = l
                        .adj
                        .iter()
                        .filter(|(_, amt)| *amt >= 0.5)
                        .map(|(k, _)| ds.carcs.name(*k))
                        .find(|k| {
                            let (g, r) = k.split_once('-').unwrap_or(("", k));
                            codes::denial_category(g, r).is_some()
                        })
                        .map(str::to_string);
                    PriorLine {
                        code: ds.codes.name(l.code).to_string(),
                        dos: l.dos,
                        paid: l.paid,
                        reason,
                    }
                })
                .collect();
            let p = c.payer as usize;
            let key = format!("{}|{}|{}", ds.payers[p].key, c.pcn, c.remit);
            history.entry((p, c.pcn.clone())).or_default().push(Prior {
                remit: c.remit,
                payer_claim_id: c.payer_claim_id.clone(),
                lines,
                worklist: worklist.contains(key.as_str()).then_some(key),
            });
        }

        Learned {
            source: ds.source.clone(),
            synthetic: ds.synthetic,
            data_end,
            files: ds.files.len(),
            payers,
            codes,
            history,
            rules: rep.rules.rules.clone(),
            drifts: rep.drifts.clone(),
            contract: crate::contract::Index::new(
                &ds.contract,
                &ds.payers
                    .iter()
                    .map(|p| (p.key.clone(), p.name.clone()))
                    .collect::<Vec<_>>(),
            ),
        }
    }

    /// The learned payer a claim is billed to: by payer ID, then by name.
    fn resolve(&self, c: &ClaimIn) -> Option<usize> {
        let id = c.payer_id.trim().to_uppercase();
        if !id.is_empty()
            && let Some(i) = self.payers.iter().position(|p| p.key.to_uppercase() == id)
        {
            return Some(i);
        }
        let name = normalize_name(&c.payer_name);
        if name.is_empty() {
            return None;
        }
        if let Some(i) = self
            .payers
            .iter()
            .position(|p| p.norm == name || normalize_name(&p.key) == name)
        {
            return Some(i);
        }
        // "Northwind" for "Northwind Health": every word of the shorter name
        // in the longer, when only one payer fits.
        let words = |s: &str| -> Vec<String> {
            s.split(' ')
                .filter(|w| w.len() >= 3 && *w != "AND" && *w != "THE")
                .map(str::to_string)
                .collect()
        };
        let mine = words(&name);
        if mine.is_empty() {
            return None;
        }
        let fits: Vec<usize> = self
            .payers
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                let theirs = words(&p.norm);
                !theirs.is_empty()
                    && (mine.iter().all(|w| theirs.contains(w))
                        || theirs.iter().all(|w| mine.contains(w)))
            })
            .map(|(i, _)| i)
            .collect();
        (fits.len() == 1).then(|| fits[0])
    }

    /// What a line should pay: at the contracted rate when there is one,
    /// else at the payer's recent allowed amount.
    fn expected(&self, p: usize, l: &LineIn, as_of: NaiveDate) -> Option<f64> {
        let units = if l.units > 0.0 { l.units } else { 1.0 };
        if let Ok(f) = self
            .contract
            .find(p, &l.code, &l.mods, l.dos.unwrap_or(as_of))
        {
            let v = f.rate.rate * units;
            return Some(if l.billed > 0.0 { v.min(l.billed) } else { v });
        }
        let v = match self
            .codes
            .get(&(p, l.code.clone()))
            .and_then(|s| s.per_unit)
        {
            Some(u) => u * units,
            None if l.billed > 0.0 => l.billed * self.payers[p].share?,
            None => return None,
        };
        Some(if l.billed > 0.0 { v.min(l.billed) } else { v })
    }

    pub fn rules(&self) -> usize {
        self.rules.len()
    }

    /// Denial changes still in effect, which are checked too.
    pub fn changes(&self) -> usize {
        self.drifts
            .iter()
            .filter(|d| is_active_worse(d) && is_denial_kind(d))
            .count()
    }
}

// ---------------------------------------------------------------------------
// output

#[derive(Debug, Clone, Serialize)]
pub struct Finding {
    /// rule, change, duplicate, resubmit, replaces, unknown_payer, new_code,
    /// units, missing_dos, fee, slow
    pub kind: &'static str,
    /// fix (likely denied), risk (may be denied), note (worth a look) or
    /// info (nothing to change).
    pub severity: &'static str,
    pub title: String,
    pub detail: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub action: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub carc: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drift: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub worklist: Option<String>,
    /// The same finding on different claims shares a key.
    pub key: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct LineCheck {
    pub code: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub mods: String,
    pub units: f64,
    pub billed: f64,
    pub dos: Option<NaiveDate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected: Option<f64>,
    pub at_risk: f64,
    pub findings: Vec<Finding>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClaimCheck {
    pub id: String,
    pub file: String,
    pub payer: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payer_id: Option<String>,
    pub dos: Option<NaiveDate>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub frequency: String,
    pub billed: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected: Option<f64>,
    pub at_risk: f64,
    /// fix, risk, review or clear.
    pub status: &'static str,
    /// Findings about the whole claim.
    pub findings: Vec<Finding>,
    pub lines: Vec<LineCheck>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Group {
    pub key: String,
    pub kind: &'static str,
    pub severity: &'static str,
    pub title: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub action: String,
    pub claims: usize,
    pub lines: usize,
    pub at_risk: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drift: Option<String>,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct Summary {
    pub claims: usize,
    pub lines: usize,
    pub fix: usize,
    pub risk: usize,
    pub review: usize,
    pub clear: usize,
    pub billed: f64,
    pub expected: f64,
    pub at_risk: f64,
    /// Findings by kind, worst first.
    pub groups: Vec<Group>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FileRead {
    pub name: String,
    pub format: &'static str,
    pub claims: usize,
    pub lines: usize,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LearnedFrom {
    pub source: String,
    pub files: usize,
    pub payers: usize,
    pub rules: usize,
    pub changes: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct CheckReport {
    pub as_of: NaiveDate,
    /// `today`, or `data_end` for the demo, which is dated from the end of
    /// its data so it reads the same any day.
    pub dated_from: &'static str,
    pub learned: LearnedFrom,
    pub files: Vec<FileRead>,
    pub claims: Vec<ClaimCheck>,
    pub summary: Summary,
}

// ---------------------------------------------------------------------------
// checking

fn pct(v: f64) -> String {
    let p = v * 100.0;
    if p > 0.0 && p < 1.0 {
        "under 1%".into()
    } else {
        format!("{:.0}%", p.round())
    }
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn rank(severity: &str) -> u8 {
    match severity {
        "fix" => 4,
        "risk" => 3,
        "note" => 2,
        "info" => 1,
        _ => 0,
    }
}

fn units_text(u: f64) -> String {
    if u.fract() == 0.0 {
        format!("{u:.0}")
    } else {
        format!("{u}")
    }
}

/// What to do before sending a line a payer recently began denying.
fn change_action(carc: &str, code: &str, payer: &str) -> String {
    let (g, r) = carc.split_once('-').unwrap_or(("", carc));
    let id = codes::denial_category(g, r).map_or("other", |c| c.id);
    let what = if code == "ALL" { "these claims" } else { code };
    match id {
        "auth" => format!(
            "Get prior authorization from {payer} for {what} before sending, or hold the claim until it is approved."
        ),
        "coding" => format!(
            "Check the codes and modifiers on {what} against {payer}'s current policy before sending."
        ),
        "noncovered" => format!(
            "Confirm {payer} covers {what} for this patient. If not, collect from the patient with a signed waiver."
        ),
        "necessity" | "limits" => format!(
            "Check {payer}'s frequency limits and that the notes support {what} before sending."
        ),
        "eligibility" => {
            format!("Verify the patient's coverage with {payer} for the date of service.")
        }
        "info" => format!(
            "Check every field {payer} needs before sending; it is returning claims as incomplete."
        ),
        _ => format!("Find out why {payer} is denying {what} before sending more."),
    }
}

impl Learned {
    /// Check every file of claims. `today` dates real data; the demo is
    /// dated from the end of its data.
    pub fn check(&self, files: &[(&str, &str)], today: NaiveDate) -> CheckReport {
        let (as_of, dated_from) = match (self.synthetic, self.data_end) {
            (true, Some(end)) => (end, "data_end"),
            _ => (today, "today"),
        };
        let mut out_files = Vec::new();
        let mut claims_out = Vec::new();
        for (name, text) in files {
            match claims::read(text) {
                Ok(batch) => {
                    out_files.push(FileRead {
                        name: name.to_string(),
                        format: batch.format,
                        claims: batch.claims.len(),
                        lines: batch.claims.iter().map(|c| c.lines.len()).sum(),
                        warnings: batch.warnings,
                    });
                    for c in &batch.claims {
                        claims_out.push(self.check_claim(c, name, as_of));
                    }
                }
                Err(e) => out_files.push(FileRead {
                    name: name.to_string(),
                    format: "",
                    claims: 0,
                    lines: 0,
                    warnings: vec![e],
                }),
            }
        }
        let status_rank = |s: &str| match s {
            "fix" => 0,
            "risk" => 1,
            "review" => 2,
            _ => 3,
        };
        claims_out.sort_by(|a, b| {
            status_rank(a.status)
                .cmp(&status_rank(b.status))
                .then(b.at_risk.total_cmp(&a.at_risk))
        });
        let summary = summarize(&claims_out);
        CheckReport {
            as_of,
            dated_from,
            learned: LearnedFrom {
                source: self.source.clone(),
                files: self.files,
                payers: self.payers.len(),
                rules: self.rules(),
                changes: self.changes(),
            },
            files: out_files,
            claims: claims_out,
            summary,
        }
    }

    fn check_claim(&self, c: &ClaimIn, file: &str, as_of: NaiveDate) -> ClaimCheck {
        let pi = self.resolve(c);
        let payer_name = match pi {
            Some(p) => self.payers[p].name.clone(),
            None if !c.payer_name.trim().is_empty() => display_name(&c.payer_name),
            None => c.payer_id.clone(),
        };
        let mut claim_findings: Vec<Finding> = Vec::new();
        let lines: Vec<LineCheck> = c
            .lines
            .iter()
            .map(|l| self.check_line(c, l, pi, &payer_name, as_of))
            .collect();

        match pi {
            None => claim_findings.push(Finding {
                kind: "unknown_payer",
                severity: "note",
                title: format!("No remittances from {payer_name} yet"),
                detail: format!(
                    "Nothing has been learned about {payer_name}, so this claim can't be checked against how it pays. Add its 835 remittances to what Payer Drift learns from."
                ),
                action: String::new(),
                rate: None,
                carc: None,
                rule: None,
                drift: None,
                worklist: None,
                key: format!("unknown_payer:{}", normalize_name(&payer_name)),
            }),
            Some(p) => {
                // An already-paid claim risks no payment, only a duplicate
                // denial, so it adds nothing to the dollars at risk.
                if let Some(f) = self.prior_decision(c, p, &payer_name) {
                    claim_findings.push(f);
                }
                let key = &self.payers[p].key;
                for d in self
                    .drifts
                    .iter()
                    .filter(|d| d.kind == "slowdown" && is_active_worse(d) && &d.payer_id == key)
                {
                    claim_findings.push(Finding {
                        kind: "slow",
                        severity: "info",
                        title: d.headline.clone(),
                        detail: format!(
                            "Expect payment about {:.0} days after the date of service, not {:.0}.",
                            d.after.value, d.before.value
                        ),
                        action: String::new(),
                        rate: None,
                        carc: None,
                        rule: None,
                        drift: Some(d.id.clone()),
                        worklist: None,
                        key: format!("drift:{}", d.id),
                    });
                }
            }
        }

        let worst = claim_findings
            .iter()
            .chain(lines.iter().flat_map(|l| &l.findings))
            .map(|f| rank(f.severity))
            .max()
            .unwrap_or(0);
        let status = match worst {
            4 => "fix",
            3 => "risk",
            2 => "review",
            _ => "clear",
        };
        let expected: Option<f64> = if lines.iter().any(|l| l.expected.is_some()) {
            Some(round2(lines.iter().filter_map(|l| l.expected).sum()))
        } else {
            None
        };
        ClaimCheck {
            id: c.id.clone(),
            file: file.to_string(),
            payer: payer_name,
            payer_id: pi.map(|p| self.payers[p].key.clone()),
            dos: c.dos(),
            frequency: c.frequency.clone(),
            billed: round2(c.billed()),
            expected,
            at_risk: round2(lines.iter().map(|l| l.at_risk).sum()),
            status,
            findings: claim_findings,
            lines,
        }
    }

    fn check_line(
        &self,
        c: &ClaimIn,
        l: &LineIn,
        pi: Option<usize>,
        payer_name: &str,
        as_of: NaiveDate,
    ) -> LineCheck {
        let mut findings = Vec::new();
        let expected = pi.and_then(|p| self.expected(p, l, as_of)).map(round2);
        if l.dos.is_none() {
            findings.push(Finding {
                kind: "missing_dos",
                severity: "fix",
                title: "No date of service".into(),
                detail: "Payers return lines without a date of service as incomplete (CO-16)."
                    .into(),
                action: "Add the date of service before sending.".into(),
                rate: Some(1.0),
                carc: Some("CO-16".into()),
                rule: None,
                drift: None,
                worklist: None,
                key: "missing_dos".into(),
            });
        }
        if let Some(p) = pi {
            let payer = &self.payers[p];
            let mut mods: Vec<String> = l.mods.iter().map(|m| norm_mod(m)).collect();
            mods.sort();
            mods.dedup();
            let mut with: Vec<String> = c
                .lines
                .iter()
                .filter(|o| o.code != l.code)
                .map(|o| o.code.clone())
                .collect();
            with.sort();
            with.dedup();
            let facts = Facts {
                code: l.code.clone(),
                mods,
                units: l.units,
                with,
                // Decided no sooner than this payer's quickest claims.
                lag: l
                    .dos
                    .map(|d| (as_of - d).num_days().max(0) + payer.lag_fast),
            };
            let matched: Vec<&Rule> = self
                .rules
                .iter()
                .filter(|r| r.payer_id == payer.key && r.matches(&facts))
                .collect();
            for r in &matched {
                findings.push(rule_finding(r));
            }
            for d in self.drifts.iter().filter(|d| {
                is_active_worse(d)
                    && is_denial_kind(d)
                    && d.payer_id == payer.key
                    && matches!(d.code.as_deref(), Some(x) if x == l.code || x == "ALL")
                    && !matched.iter().any(|r| Some(&r.carc) == d.carc.as_ref())
                    // A rule mined from the change says which lines it hits.
                    && !self.rules.iter().any(|r| r.drift.as_deref() == Some(d.id.as_str()))
            }) {
                findings.push(change_finding(d, &l.code, payer_name));
            }
            for d in self.drifts.iter().filter(|d| {
                d.kind == "payment_cut"
                    && is_active_worse(d)
                    && d.payer_id == payer.key
                    && d.code.as_deref() == Some(l.code.as_str())
            }) {
                findings.push(Finding {
                    kind: "fee",
                    severity: "info",
                    title: d.headline.clone(),
                    detail: format!(
                        "Expect about {} per unit, not {}.",
                        fmt_money_cents(d.after.value),
                        fmt_money_cents(d.before.value)
                    ),
                    action: String::new(),
                    rate: None,
                    carc: None,
                    rule: None,
                    drift: Some(d.id.clone()),
                    worklist: None,
                    key: format!("drift:{}", d.id),
                });
            }
            match self.codes.get(&(p, l.code.clone())) {
                None => findings.push(Finding {
                    kind: "new_code",
                    severity: "note",
                    title: format!("First {} billed to {payer_name}", l.code),
                    detail: format!(
                        "None of the remittances from {payer_name} include {} ({}), so there's no history to check it against.",
                        l.code,
                        codes::procedure_label(&l.code)
                    ),
                    action: "Check that the plan covers it and whether it needs prior authorization."
                        .into(),
                    rate: None,
                    carc: None,
                    rule: None,
                    drift: None,
                    worklist: None,
                    key: format!("new_code:{}:{}", payer.key, l.code),
                }),
                Some(st)
                    if st.paid_lines >= UNITS_HISTORY
                        && l.units > st.max_paid_units
                        && !matched
                            .iter()
                            .any(|r| r.conds.iter().any(|c| matches!(c, Cond::Units(_)))) =>
                {
                    findings.push(Finding {
                        kind: "units",
                        severity: "note",
                        title: format!("More units of {} than {payer_name} has paid", l.code),
                        detail: format!(
                            "Billed at {} units. The most {payer_name} has paid for {} on one line is {}, across {} paid lines.",
                            units_text(l.units),
                            l.code,
                            units_text(st.max_paid_units),
                            st.paid_lines
                        ),
                        action: "Check the units against the notes before sending.".into(),
                        rate: None,
                        carc: None,
                        rule: None,
                        drift: None,
                        worklist: None,
                        key: format!("units:{}:{}", payer.key, l.code),
                    });
                }
                _ => {}
            }
        }
        let rate = findings
            .iter()
            .filter(|f| matches!(f.severity, "fix" | "risk"))
            .filter_map(|f| f.rate)
            .fold(0.0, f64::max);
        findings.sort_by_key(|f| std::cmp::Reverse(rank(f.severity)));
        LineCheck {
            code: l.code.clone(),
            mods: l.mods.join(":"),
            units: l.units,
            billed: round2(l.billed),
            dos: l.dos,
            expected,
            at_risk: round2(expected.unwrap_or(0.0) * rate),
            findings,
        }
    }

    /// Whether this claim number was already decided by the payer.
    fn prior_decision(&self, c: &ClaimIn, p: usize, payer: &str) -> Option<Finding> {
        let priors = self.history.get(&(p, c.id.clone()))?;
        // The same services: a practice that reuses claim numbers across
        // visits is not resending anything.
        let same = |pl: &PriorLine| {
            c.lines.iter().any(|l| {
                l.code == pl.code && (l.dos.is_none() || pl.dos.is_none() || l.dos == pl.dos)
            })
        };
        let last = priors
            .iter()
            .filter(|pr| pr.lines.iter().any(same))
            .max_by_key(|pr| pr.remit)?;
        let lines: Vec<&PriorLine> = last.lines.iter().filter(|pl| same(pl)).collect();
        let paid: f64 = lines.iter().map(|pl| pl.paid).sum();
        let reason = lines.iter().find_map(|pl| pl.reason.clone());
        let date = fmt_date(last.remit);
        let icn = if last.payer_claim_id.is_empty() {
            String::new()
        } else {
            format!(" {}", last.payer_claim_id)
        };
        let base = |kind, severity, title: String, detail: String, action: String| Finding {
            kind,
            severity,
            title,
            detail,
            action,
            rate: None,
            carc: None,
            rule: None,
            drift: None,
            worklist: None,
            key: kind.to_string(),
        };
        if c.is_replacement() {
            let what = if paid > 0.0 {
                format!("paid {} on {date}", fmt_money(paid))
            } else {
                format!(
                    "denied on {date}{}",
                    reason
                        .as_ref()
                        .map(|r| format!(" with {r}"))
                        .unwrap_or_default()
                )
            };
            let mut f = base(
                "replaces",
                "info",
                format!("Replaces the claim {payer} {what}"),
                format!(
                    "Sent as a replacement (frequency code {}), so it won't be taken for a duplicate.",
                    c.frequency
                ),
                String::new(),
            );
            f.worklist = last.worklist.clone();
            return Some(f);
        }
        if paid > 0.0 {
            let mut f = base(
                "duplicate",
                "fix",
                format!("Already paid on {date}"),
                format!(
                    "{payer} paid {} on claim {}{} on {date}. Sent again as a new claim, it is usually denied as a duplicate (CO-18).",
                    fmt_money(paid),
                    c.id,
                    if icn.is_empty() {
                        String::new()
                    } else {
                        format!(" (payer claim number{icn})")
                    }
                ),
                format!(
                    "Don't resend it. If something changed, send a replacement claim (frequency code 7) with the payer's claim number{icn}."
                ),
            );
            f.carc = Some("CO-18".into());
            return Some(f);
        }
        let mut f = base(
            "resubmit",
            "note",
            format!(
                "Denied on {date}{}",
                reason
                    .as_ref()
                    .map(|r| format!(" with {r}"))
                    .unwrap_or_default()
            ),
            format!(
                "{payer} already decided claim {}. A second original claim for the same services can be denied as a duplicate (CO-18).",
                c.id
            ),
            format!(
                "If this is the corrected claim, send it as a replacement (frequency code 7) with the payer's claim number{icn}."
            ),
        );
        f.carc = reason;
        f.worklist = last.worklist.clone();
        Some(f)
    }
}

fn fmt_money_cents(v: f64) -> String {
    crate::detect::fmt_money_cents(v)
}

fn rule_finding(r: &Rule) -> Finding {
    let mut detail = format!(
        "{} denied {} of {} lines like this ({}), against {} of its other lines.",
        r.payer,
        fmt_int(r.denied as f64),
        fmt_int(r.matched as f64),
        pct(r.rate),
        pct(r.rest.rate)
    );
    if let Some(fx) = &r.fix {
        detail.push_str(&format!(
            " {}: {} denied ({} of {}).",
            fx.label,
            pct(fx.rate),
            fmt_int(fx.k as f64),
            fmt_int(fx.n as f64)
        ));
    }
    Finding {
        kind: "rule",
        severity: if r.rate >= 0.5 { "fix" } else { "risk" },
        title: r.headline.clone(),
        detail,
        action: r.action.clone(),
        rate: Some(r.rate),
        carc: Some(r.carc.clone()),
        rule: Some(r.id.clone()),
        drift: r.drift.clone(),
        worklist: None,
        key: format!("rule:{}", r.id),
    }
}

fn change_finding(d: &Drift, code: &str, payer: &str) -> Finding {
    let carc = d.carc.clone().unwrap_or_default();
    let what = if d.code.as_deref() == Some("ALL") {
        "its lines".to_string()
    } else {
        format!("{code} lines")
    };
    let counts = d
        .after
        .k
        .map(|k| format!(" ({} of {})", fmt_int(k), fmt_int(d.after.n)))
        .unwrap_or_default();
    Finding {
        kind: "change",
        severity: if d.after.value >= 0.5 { "fix" } else { "risk" },
        title: d.headline.clone(),
        detail: format!(
            "Since then {payer} has denied {} of {what} with {carc}{counts}, against {} before.",
            pct(d.after.value),
            pct(d.before.value)
        ),
        action: change_action(&carc, d.code.as_deref().unwrap_or(code), payer),
        rate: Some(d.after.value),
        carc: d.carc.clone(),
        rule: None,
        drift: Some(d.id.clone()),
        worklist: None,
        key: format!("drift:{}", d.id),
    }
}

fn summarize(claims: &[ClaimCheck]) -> Summary {
    let mut s = Summary {
        claims: claims.len(),
        ..Default::default()
    };
    struct Acc {
        g: Group,
        claims: HashSet<usize>,
    }
    let mut groups: Vec<Acc> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    let mut add = |ci: usize, f: &Finding, at_risk: f64, line: bool| {
        if f.severity == "info" {
            return;
        }
        let i = *index.entry(f.key.clone()).or_insert_with(|| {
            groups.push(Acc {
                g: Group {
                    key: f.key.clone(),
                    kind: f.kind,
                    severity: f.severity,
                    title: group_title(f),
                    action: f.action.clone(),
                    claims: 0,
                    lines: 0,
                    at_risk: 0.0,
                    rule: f.rule.clone(),
                    drift: f.drift.clone(),
                },
                claims: HashSet::new(),
            });
            groups.len() - 1
        });
        let a = &mut groups[i];
        a.claims.insert(ci);
        if line {
            a.g.lines += 1;
        }
        a.g.at_risk += at_risk;
        if rank(f.severity) > rank(a.g.severity) {
            a.g.severity = f.severity;
        }
    };
    for (ci, c) in claims.iter().enumerate() {
        s.lines += c.lines.len();
        s.billed += c.billed;
        s.expected += c.expected.unwrap_or(0.0);
        s.at_risk += c.at_risk;
        match c.status {
            "fix" => s.fix += 1,
            "risk" => s.risk += 1,
            "review" => s.review += 1,
            _ => s.clear += 1,
        }
        for f in &c.findings {
            add(ci, f, 0.0, false);
        }
        for l in &c.lines {
            // A line's dollars at risk go to its worst finding only.
            for (j, f) in l.findings.iter().enumerate() {
                add(ci, f, if j == 0 { l.at_risk } else { 0.0 }, true);
            }
        }
    }
    let mut out: Vec<Group> = groups
        .into_iter()
        .map(|mut a| {
            a.g.claims = a.claims.len();
            a.g.at_risk = round2(a.g.at_risk);
            a.g
        })
        .collect();
    out.sort_by(|a, b| {
        rank(b.severity)
            .cmp(&rank(a.severity))
            .then(b.at_risk.total_cmp(&a.at_risk))
            .then(b.claims.cmp(&a.claims))
    });
    s.groups = out;
    s.billed = round2(s.billed);
    s.expected = round2(s.expected);
    s.at_risk = round2(s.at_risk);
    s
}

fn group_title(f: &Finding) -> String {
    match f.kind {
        "duplicate" => "Already paid: sending again would be a duplicate".into(),
        "resubmit" => "Denied before: send the correction as a replacement".into(),
        "missing_dos" => "No date of service".into(),
        _ => f.title.clone(),
    }
}
