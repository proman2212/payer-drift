//! Claims sent matched with the remittances that answer them.
//!
//! Each claim in an 837 (or a claims CSV) is matched with the payer's
//! decisions on the same claim number: paid, denied, partly paid, or not
//! answered yet. Every payer's normal time to answer is learned from the
//! claims it has answered, so a claim still waiting long past it is flagged,
//! and a whole batch with no answer stands out from scattered ones. Lines a
//! payer left off its answer, or paid under another code, are found by
//! comparing the lines sent with the lines decided.

use crate::claims::LineIn;
use crate::contract::{self, Index};
use crate::detect::{Drift, fmt_date, fmt_int, fmt_money};
use crate::model::{Dataset, SentClaim, display_name};
use crate::stats;
use chrono::{Duration, NaiveDate};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap, HashSet};

/// Fewest answered claims a payer's time to answer is learned from.
const MIN_PAIRS: usize = 20;
/// Days to wait on a payer with nothing to learn from.
const DEFAULT_WAIT: i64 = 45;
/// An answer dated this long before a claim was sent is still its answer
/// (clocks and batch dates differ by a day or two); earlier ones are not.
const EARLY: i64 = 3;
/// A decision on the same claim number for a visit this far from the claim
/// sent is about another claim that reused the number.
const DOS_SLACK: i64 = 31;
/// Answers older than this aren't used for a payer's time to answer when
/// there are enough recent ones.
const RECENT_DAYS: i64 = 365;
/// Fewest unanswered claims for a batch to count as never answered.
const BATCH_MIN: usize = 3;
/// Fewest lines paid under another code for a pattern.
const RECODE_MIN: usize = 3;
const MAX_UNMATCHED: usize = 100;
/// Age buckets of claims still waiting, in days since they were sent.
const AGES: [(i64, i64, &str); 5] = [
    (0, 30, "0–30 days"),
    (31, 60, "31–60 days"),
    (61, 90, "61–90 days"),
    (91, 120, "91–120 days"),
    (121, i64::MAX, "Over 120 days"),
];

#[derive(Serialize, Default)]
pub struct Matching {
    /// Whether any claims sent were loaded.
    pub ready: bool,
    pub as_of: Option<NaiveDate>,
    pub first_sent: Option<NaiveDate>,
    pub last_sent: Option<NaiveDate>,
    pub files: usize,
    pub totals: Totals,
    pub payers: Vec<PayerRow>,
    pub patterns: Vec<Pattern>,
    /// Claims to look at: waiting, overdue, or answered with lines missing
    /// or paid under another code. Claims paid or denied as sent aren't
    /// listed (denials are in the worklist).
    pub claims: Vec<ClaimRow>,
    pub aging: Vec<AgeBucket>,
    pub unmatched: Unmatched,
    pub method: String,
}

#[derive(Serialize, Default)]
pub struct Totals {
    pub sent: usize,
    pub billed: f64,
    pub answered: usize,
    pub paid: usize,
    pub denied: usize,
    pub partial: usize,
    pub paid_amount: f64,
    pub waiting: usize,
    pub waiting_billed: f64,
    pub overdue: usize,
    pub overdue_billed: f64,
    /// Waiting longer than the payer used to take, since it slowed down.
    pub slow: usize,
    pub missing_claims: usize,
    pub missing_lines: usize,
    pub missing_billed: f64,
    pub recoded_claims: usize,
    pub recoded_lines: usize,
    pub recoded_short: f64,
    pub resubmitted: usize,
    pub voided: usize,
    /// Median days from sending a claim to its first answer.
    pub median_days: Option<f64>,
    /// Share of claims answered within 30 days of being sent.
    pub within_30: Option<f64>,
}

#[derive(Serialize)]
pub struct PayerRow {
    pub payer_id: String,
    pub payer: String,
    /// Whether any remittance came from this payer.
    pub known: bool,
    pub sent: usize,
    pub billed: f64,
    pub answered: usize,
    pub paid: usize,
    pub denied: usize,
    pub partial: usize,
    pub waiting: usize,
    pub waiting_billed: f64,
    pub overdue: usize,
    pub overdue_billed: f64,
    pub median_days: Option<f64>,
    pub p95_days: Option<f64>,
    /// A claim waiting longer than this many days is overdue.
    pub overdue_after: i64,
    /// `sent` (days from sending, learned from answered claims), `service`
    /// (days from the date of service, from remittances alone) or `default`.
    pub basis: &'static str,
    pub learned_from: usize,
    /// Corrected claims take longer: their own median days to an answer and
    /// overdue line, learned from this payer's (`payer`), from every payer's
    /// (`all`), or twice the line for originals (`default`).
    pub corrected_median: Option<f64>,
    pub corrected_after: i64,
    pub corrected_basis: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slowed: Option<Slowed>,
    pub last_remit: Option<NaiveDate>,
    /// Billed amount still waiting, by age bucket.
    pub aging: Vec<f64>,
}

#[derive(Serialize, Clone)]
pub struct Slowed {
    pub drift: String,
    pub onset: NaiveDate,
    /// The overdue threshold before the slowdown.
    pub before_after: i64,
}

#[derive(Serialize)]
pub struct Pattern {
    pub id: String,
    /// `lost_batch`, `no_response`, `no_remittances`, `recoded`,
    /// `missing_lines` or `slow`.
    pub kind: &'static str,
    /// `high`, `medium` or `info`.
    pub severity: &'static str,
    pub payer_id: String,
    pub payer: String,
    pub title: String,
    pub detail: String,
    pub fix: String,
    pub claims: usize,
    pub lines: usize,
    /// Dollars at stake: the charges waiting or missing, or what lines paid
    /// under another code were allowed short of the code billed.
    pub amount: f64,
    pub billed: f64,
    pub since: Option<NaiveDate>,
    pub last: Option<NaiveDate>,
    /// The earliest date of service, for the filing deadline.
    pub oldest_dos: Option<NaiveDate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drift: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub batch: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub codes: Vec<CodeCount>,
}

#[derive(Serialize, Clone)]
pub struct CodeCount {
    pub code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paid_as: Option<String>,
    pub lines: usize,
    pub amount: f64,
}

#[derive(Serialize)]
pub struct ClaimRow {
    pub key: String,
    pub id: String,
    pub payer_id: String,
    pub payer: String,
    pub dos: Option<NaiveDate>,
    /// When the claim (or its latest correction) was sent.
    pub sent_on: Option<NaiveDate>,
    /// Whether `sent_on` is the date of service, for lack of a sent date.
    #[serde(skip_serializing_if = "is_false")]
    pub dated_by_service: bool,
    pub submissions: usize,
    pub file: String,
    pub batch: String,
    pub billed: f64,
    /// `waiting`, `overdue`, `paid`, `denied` or `partial`.
    pub status: &'static str,
    /// Any of `no_response`, `slow`, `resubmitted`, `missing_lines`,
    /// `recoded`, `other_payer` and `no_remittances`.
    pub issues: Vec<&'static str>,
    /// Waiting: days since sent. Answered: days it took.
    pub days: i64,
    pub expected_by: Option<NaiveDate>,
    pub answered_on: Option<NaiveDate>,
    pub paid: f64,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub payer_claim_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answered_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pattern: Option<usize>,
    pub lines: Vec<LineRow>,
}

#[derive(Serialize, Clone)]
pub struct LineRow {
    pub code: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub mods: String,
    pub units: f64,
    pub billed: f64,
    pub dos: Option<NaiveDate>,
    /// `waiting`, `paid`, `denied`, `missing` or `recoded`.
    pub status: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paid_as: Option<String>,
    /// Whether the other code was reported by the payer (SVC06) rather than
    /// inferred from the lines decided.
    #[serde(skip_serializing_if = "is_false")]
    pub reported: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paid: Option<f64>,
    /// For a line paid under another code: what the code billed would have
    /// been allowed (the contract rate, or the payer's usual amount).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected: Option<f64>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub reason: String,
}

#[derive(Serialize)]
pub struct AgeBucket {
    pub label: &'static str,
    pub from: i64,
    pub to: Option<i64>,
    pub claims: usize,
    pub billed: f64,
}

/// Answered claims with no claim sent on file.
#[derive(Serialize, Default)]
pub struct Unmatched {
    pub claims: usize,
    pub paid: f64,
    pub by_payer: Vec<UnmatchedPayer>,
    pub rows: Vec<UnmatchedRow>,
}

#[derive(Serialize)]
pub struct UnmatchedPayer {
    pub payer_id: String,
    pub payer: String,
    pub claims: usize,
    pub paid: f64,
}

#[derive(Serialize)]
pub struct UnmatchedRow {
    pub id: String,
    pub payer_id: String,
    pub payer: String,
    pub dos: Option<NaiveDate>,
    pub remit: NaiveDate,
    pub billed: f64,
    pub paid: f64,
    pub payer_claim_id: String,
}

fn is_false(b: &bool) -> bool {
    !*b
}

fn money(v: f64) -> String {
    let c = (v * 100.0).round() as i64;
    let whole = fmt_money((c / 100) as f64);
    format!("{whole}.{:02}", (c % 100).abs())
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{} {}", fmt_int(n as f64), if n == 1 { one } else { many })
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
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

/// A payer the claims were sent to: one in the remittances, or one with no
/// remittance at all.
struct Slot {
    key: String,
    name: String,
    ds: Option<usize>,
}

/// One claim number sent to one payer, with its corrections.
struct Group<'a> {
    slot: usize,
    id: &'a str,
    subs: Vec<&'a SentClaim>,
}

fn sent_on(s: &SentClaim) -> Option<NaiveDate> {
    s.claim.submitted.or_else(|| s.claim.dos())
}

/// How long a payer takes to answer, and when a claim is overdue.
#[derive(Clone)]
struct Expect {
    /// Counted from the date of service instead of the date sent.
    from_service: bool,
    median: Option<f64>,
    p95: Option<f64>,
    after: i64,
    n: usize,
    basis: &'static str,
    slowed: Option<Slowed>,
}

/// Overdue past the time 95% of answers took, plus a quarter of it (at
/// least a week).
fn threshold(p95: f64) -> i64 {
    (p95 + (0.25 * p95).max(7.0)).ceil() as i64
}

fn spread(mut days: Vec<f64>) -> (f64, f64) {
    days.sort_by(f64::total_cmp);
    (stats::quantile(&days, 0.5), stats::quantile(&days, 0.95))
}

/// The days to answer to learn from: since an active slowdown began, then
/// the last year, then everything, whichever first has enough.
fn window(
    pairs: &[(NaiveDate, f64)],
    slow: Option<NaiveDate>,
    as_of: NaiveDate,
) -> Option<Vec<f64>> {
    let since = |from: NaiveDate| -> Vec<f64> {
        pairs.iter().filter(|p| p.0 >= from).map(|p| p.1).collect()
    };
    let mut tries = Vec::new();
    if let Some(o) = slow {
        tries.push(since(o));
    }
    tries.push(since(as_of - Duration::days(RECENT_DAYS)));
    tries.push(pairs.iter().map(|p| p.1).collect());
    tries.into_iter().find(|v| v.len() >= MIN_PAIRS)
}

fn learn(
    sent_pairs: &[(NaiveDate, f64)],
    service_pairs: &[(NaiveDate, f64)],
    slow: Option<&Drift>,
    as_of: NaiveDate,
) -> Expect {
    let onset = slow.map(|d| d.onset);
    let before = |pairs: &[(NaiveDate, f64)], o: NaiveDate| {
        let v: Vec<f64> = pairs
            .iter()
            .filter(|p| p.0 < o && p.0 >= o - Duration::days(RECENT_DAYS))
            .map(|p| p.1)
            .collect();
        (v.len() >= MIN_PAIRS).then(|| threshold(spread(v).1))
    };
    for (pairs, from_service, basis) in [
        (sent_pairs, false, "sent"),
        (service_pairs, true, "service"),
    ] {
        if let Some(v) = window(pairs, onset, as_of) {
            let n = v.len();
            let (median, p95) = spread(v);
            let after = threshold(p95);
            let slowed = slow.and_then(|d| {
                let b = before(pairs, d.onset)?;
                (b < after).then(|| Slowed {
                    drift: d.id.clone(),
                    onset: d.onset,
                    before_after: b,
                })
            });
            return Expect {
                from_service,
                median: Some(median),
                p95: Some(p95),
                after,
                n,
                basis,
                slowed,
            };
        }
    }
    Expect {
        from_service: false,
        median: None,
        p95: None,
        after: DEFAULT_WAIT,
        n: 0,
        basis: "default",
        slowed: None,
    }
}

/// What a group's decisions said, line by line.
struct Outcome {
    other_payer: Option<usize>,
    /// The latest submission has a decision on or after it.
    answered: bool,
    answered_on: Option<NaiveDate>,
    /// Days from the first submission to its first answer, when it was sent
    /// on a known date as an original.
    first_answer: Option<(NaiveDate, f64)>,
    /// The same for the latest submission when it corrects an earlier one.
    correction_answer: Option<(NaiveDate, f64)>,
    lines: Vec<LineRow>,
    paid: f64,
    payer_claim_id: String,
}

/// The amount a code would have been allowed: the contract rate, else the
/// payer's median allowed per unit.
struct Reference<'a> {
    contract: Index,
    usual: HashMap<(usize, &'a str), f64>,
}

impl Reference<'_> {
    fn amount(&self, p: usize, l: &LineIn, dos: Option<NaiveDate>) -> Option<f64> {
        let per_unit = dos
            .and_then(|d| self.contract.find(p, &l.code, &l.mods, d).ok())
            .map(|f| f.rate.rate)
            .or_else(|| self.usual.get(&(p, l.code.as_str())).copied())?;
        Some(round2((per_unit * l.units).min(if l.billed > 0.0 {
            l.billed
        } else {
            f64::MAX
        })))
    }
}

pub fn build(ds: &Dataset, drifts: &[Drift]) -> Matching {
    if ds.sent.is_empty() {
        return Matching::default();
    }
    let as_of = ds
        .last_date()
        .or_else(|| ds.sent.iter().filter_map(sent_on).max())
        .unwrap_or_default();
    let keys: Vec<(String, String)> = ds
        .payers
        .iter()
        .map(|p| (p.key.clone(), p.name.clone()))
        .collect();

    // Payers the claims were sent to.
    let mut slots: Vec<Slot> = Vec::new();
    let mut slot_of: HashMap<String, usize> = HashMap::new();
    let mut groups: Vec<Group> = Vec::new();
    let mut group_of: HashMap<(usize, &str), usize> = HashMap::new();
    for s in &ds.sent {
        let c = &s.claim;
        let slot = match contract::match_payer(&keys, &c.payer_id, &c.payer_name) {
            Some(p) => {
                let k = format!("ds:{p}");
                *slot_of.entry(k).or_insert_with(|| {
                    slots.push(Slot {
                        key: ds.payers[p].key.clone(),
                        name: ds.payers[p].name.clone(),
                        ds: Some(p),
                    });
                    slots.len() - 1
                })
            }
            None => {
                let key = if c.payer_id.trim().is_empty() {
                    contract::normalize_name(&c.payer_name)
                } else {
                    c.payer_id.trim().to_uppercase()
                };
                *slot_of.entry(format!("new:{key}")).or_insert_with(|| {
                    slots.push(Slot {
                        key: key.clone(),
                        name: display_name(&c.payer_name),
                        ds: None,
                    });
                    slots.len() - 1
                })
            }
        };
        let gi = *group_of.entry((slot, c.id.as_str())).or_insert_with(|| {
            groups.push(Group {
                slot,
                id: &c.id,
                subs: Vec::new(),
            });
            groups.len() - 1
        });
        groups[gi].subs.push(s);
    }
    for g in &mut groups {
        // Stable: same-day corrections keep the order they were read in.
        g.subs.sort_by_key(|s| sent_on(s));
    }

    // Decisions by claim number, in remittance order.
    let ranges = ds.claim_ranges();
    let mut by_pcn: HashMap<&str, Vec<usize>> = HashMap::new();
    for (i, c) in ds.claims.iter().enumerate() {
        by_pcn.entry(c.pcn.as_str()).or_default().push(i);
    }
    for v in by_pcn.values_mut() {
        v.sort_by_key(|&i| (ds.claims[i].remit, i));
    }

    // What each code is usually allowed per unit, for lines paid under
    // another code.
    let mut per_unit: HashMap<(usize, &str), Vec<f64>> = HashMap::new();
    for l in &ds.lines {
        if !l.denied && !l.secondary && l.allowed > 0.0 && l.billed_code.is_none() {
            per_unit
                .entry((l.payer as usize, ds.codes.name(l.code)))
                .or_default()
                .push(l.allowed / l.units.max(1.0));
        }
    }
    let reference = Reference {
        contract: Index::new(&ds.contract, &keys),
        usual: per_unit
            .into_iter()
            .filter(|(_, v)| v.len() >= 5)
            .map(|(k, v)| (k, stats::median(&v)))
            .collect(),
    };

    let outcomes: Vec<Outcome> = groups
        .iter()
        .map(|g| outcome(ds, &ranges, &by_pcn, &slots, &reference, g))
        .collect();

    // Each payer's time to answer.
    let readj = ds.readjudicated();
    let mut sent_pairs: Vec<Vec<(NaiveDate, f64)>> = vec![Vec::new(); slots.len()];
    for (g, o) in groups.iter().zip(&outcomes) {
        if let Some(p) = o.first_answer {
            sent_pairs[g.slot].push(p);
        }
    }
    let mut service_pairs: Vec<Vec<(NaiveDate, f64)>> = vec![Vec::new(); ds.payers.len()];
    for (i, c) in ds.claims.iter().enumerate() {
        if let (false, Some(lag)) = (readj[i], c.lag_days()) {
            service_pairs[c.payer as usize].push((c.remit, lag as f64));
        }
    }
    let expects: Vec<Expect> = slots
        .iter()
        .enumerate()
        .map(|(si, s)| match s.ds {
            Some(p) => {
                let slow = drifts
                    .iter()
                    .find(|d| d.kind == "slowdown" && d.status == "active" && d.payer_id == s.key);
                learn(&sent_pairs[si], &service_pairs[p], slow, as_of)
            }
            None => learn(&[], &[], None, as_of),
        })
        .collect();
    // Corrected claims: from the payer's own, else every payer's, never
    // sooner than originals.
    let mut corr_pairs: Vec<Vec<(NaiveDate, f64)>> = vec![Vec::new(); slots.len()];
    for (g, o) in groups.iter().zip(&outcomes) {
        if let Some(p) = o.correction_answer {
            corr_pairs[g.slot].push(p);
        }
    }
    let pooled: Vec<(NaiveDate, f64)> = corr_pairs.iter().flatten().copied().collect();
    let pooled = window(&pooled, None, as_of).map(spread);
    let corrected: Vec<(Option<f64>, i64, &'static str)> = expects
        .iter()
        .enumerate()
        .map(|(si, e)| {
            let (learned, basis) = match window(&corr_pairs[si], None, as_of).map(spread) {
                Some(m) => (Some(m), "payer"),
                None => (pooled, "all"),
            };
            match learned {
                Some((median, p95)) => (Some(median), threshold(p95).max(e.after), basis),
                None => (None, 2 * e.after, "default"),
            }
        })
        .collect();

    // Classify every claim.
    let mut rows: Vec<ClaimRow> = Vec::new();
    let mut totals = Totals {
        sent: groups.len(),
        ..Default::default()
    };
    let mut prow: Vec<PayerRow> = slots
        .iter()
        .enumerate()
        .map(|(si, s)| {
            let e = &expects[si];
            PayerRow {
                payer_id: s.key.clone(),
                payer: s.name.clone(),
                known: s.ds.is_some(),
                sent: 0,
                billed: 0.0,
                answered: 0,
                paid: 0,
                denied: 0,
                partial: 0,
                waiting: 0,
                waiting_billed: 0.0,
                overdue: 0,
                overdue_billed: 0.0,
                median_days: e.median.map(|v| (v * 10.0).round() / 10.0),
                p95_days: e.p95.map(|v| v.round()),
                overdue_after: e.after,
                basis: e.basis,
                learned_from: e.n,
                corrected_median: corrected[si].0.map(|v| (v * 10.0).round() / 10.0),
                corrected_after: corrected[si].1,
                corrected_basis: corrected[si].2,
                slowed: e.slowed.clone(),
                last_remit: s
                    .ds
                    .and_then(|p| ds.payers[p].remit_dates.iter().max().copied()),
                aging: vec![0.0; AGES.len()],
            }
        })
        .collect();
    let mut aging: Vec<AgeBucket> = AGES
        .iter()
        .map(|&(from, to, label)| AgeBucket {
            label,
            from,
            to: (to != i64::MAX).then_some(to),
            claims: 0,
            billed: 0.0,
        })
        .collect();
    let mut first_answers: Vec<f64> = Vec::new();
    // (payer, file, batch) → (claims, answered); and the latest claim each
    // payer answered, by date sent.
    let mut batches: HashMap<(usize, String, String), (usize, usize)> = HashMap::new();
    let mut latest_answered: Vec<Option<NaiveDate>> = vec![None; slots.len()];
    for (g, o) in groups.iter().zip(outcomes) {
        let slot = &slots[g.slot];
        let latest = *g.subs.last().expect("a group has a claim");
        if latest.claim.frequency == "8" {
            totals.voided += 1;
            totals.sent -= 1;
            continue;
        }
        let e = &expects[g.slot];
        let first = g.subs[0];
        let billed = round2(latest.claim.billed());
        let dos = first.claim.dos();
        let file = ds.files[latest.file as usize].name.clone();
        let b = batches
            .entry((g.slot, file.clone(), latest.batch.clone()))
            .or_default();
        b.0 += 1;
        if o.answered {
            b.1 += 1;
            latest_answered[g.slot] = latest_answered[g.slot].max(sent_on(latest));
        }
        let pr = &mut prow[g.slot];
        pr.sent += 1;
        pr.billed += billed;
        totals.billed += billed;
        if let Some((_, d)) = o.first_answer {
            first_answers.push(d);
        }
        let mut issues: Vec<&'static str> = Vec::new();
        if g.subs.len() > 1 {
            totals.resubmitted += 1;
        }
        let status: &'static str;
        let mut days;
        let mut expected_by = None;
        if o.answered {
            totals.answered += 1;
            pr.answered += 1;
            let n_missing = o.lines.iter().filter(|l| l.status == "missing").count();
            let n_denied = o.lines.iter().filter(|l| l.status == "denied").count();
            let n_paid = o
                .lines
                .iter()
                .filter(|l| matches!(l.status, "paid" | "recoded"))
                .count();
            status = if n_missing == 0 && n_denied == 0 {
                "paid"
            } else if n_missing == 0 && n_paid == 0 {
                "denied"
            } else {
                "partial"
            };
            match status {
                "paid" => {
                    totals.paid += 1;
                    pr.paid += 1;
                }
                "denied" => {
                    totals.denied += 1;
                    pr.denied += 1;
                }
                _ => {
                    totals.partial += 1;
                    pr.partial += 1;
                }
            }
            totals.paid_amount += o.paid;
            if n_missing > 0 {
                issues.push("missing_lines");
                totals.missing_claims += 1;
                totals.missing_lines += n_missing;
                totals.missing_billed += o
                    .lines
                    .iter()
                    .filter(|l| l.status == "missing")
                    .map(|l| l.billed)
                    .sum::<f64>();
            }
            let recoded: Vec<&LineRow> = o.lines.iter().filter(|l| l.paid_as.is_some()).collect();
            if !recoded.is_empty() {
                issues.push("recoded");
                totals.recoded_claims += 1;
                totals.recoded_lines += recoded.len();
                totals.recoded_short += recoded
                    .iter()
                    .filter_map(|l| Some((l.expected? - l.allowed?).max(0.0)))
                    .sum::<f64>();
            }
            let sent = sent_on(latest).unwrap_or(as_of);
            days = o.answered_on.map_or(0, |a| (a - sent).num_days().max(0));
        } else {
            let from = if e.from_service {
                dos.or_else(|| sent_on(latest))
            } else {
                sent_on(latest)
            }
            .unwrap_or(as_of);
            days = (as_of - from).num_days().max(0);
            let correction = g.subs.len() > 1 || latest.claim.is_replacement();
            let after = if correction && !e.from_service {
                corrected[g.slot].1
            } else {
                e.after
            };
            expected_by = Some(from + Duration::days(after));
            let overdue = days > after;
            status = if overdue { "overdue" } else { "waiting" };
            if g.subs.len() > 1 {
                issues.push("resubmitted");
            }
            if slot.ds.is_none() {
                issues.push("no_remittances");
            }
            if overdue {
                issues.push("no_response");
                totals.overdue += 1;
                totals.overdue_billed += billed;
                pr.overdue += 1;
                pr.overdue_billed += billed;
            } else {
                totals.waiting += 1;
                totals.waiting_billed += billed;
                pr.waiting += 1;
                pr.waiting_billed += billed;
                if !correction && e.slowed.as_ref().is_some_and(|s| days > s.before_after) {
                    issues.push("slow");
                    totals.slow += 1;
                }
            }
            // Age since sent, whatever the payer's clock counts from.
            let age = sent_on(latest).map_or(days, |s| (as_of - s).num_days().max(0));
            days = if e.from_service { days } else { age };
            if let Some(b) = AGES.iter().position(|a| age >= a.0 && age <= a.1) {
                aging[b].claims += 1;
                aging[b].billed += billed;
                pr.aging[b] += billed;
            }
        }
        if o.other_payer.is_some() {
            issues.push("other_payer");
        }
        if issues.is_empty() && matches!(status, "paid" | "denied" | "partial") {
            continue;
        }
        rows.push(ClaimRow {
            key: format!("{}|{}", slot.key, g.id),
            id: g.id.to_string(),
            payer_id: slot.key.clone(),
            payer: slot.name.clone(),
            dos,
            sent_on: sent_on(latest),
            dated_by_service: latest.claim.submitted.is_none(),
            submissions: g.subs.len(),
            file,
            batch: latest.batch.clone(),
            billed,
            status,
            issues,
            days,
            expected_by,
            answered_on: o.answered_on.filter(|_| o.answered),
            paid: round2(o.paid),
            payer_claim_id: o.payer_claim_id,
            answered_by: o.other_payer.map(|p| ds.payers[p].name.clone()),
            pattern: None,
            lines: o.lines,
        });
    }
    totals.billed = round2(totals.billed);
    totals.paid_amount = round2(totals.paid_amount);
    totals.waiting_billed = round2(totals.waiting_billed);
    totals.overdue_billed = round2(totals.overdue_billed);
    totals.missing_billed = round2(totals.missing_billed);
    totals.recoded_short = round2(totals.recoded_short);
    if !first_answers.is_empty() {
        let n = first_answers.len() as f64;
        totals.within_30 = Some(first_answers.iter().filter(|&&d| d <= 30.0).count() as f64 / n);
        totals.median_days = Some(stats::median(&first_answers));
    }
    for a in &mut aging {
        a.billed = round2(a.billed);
    }
    for p in &mut prow {
        p.billed = round2(p.billed);
        p.waiting_billed = round2(p.waiting_billed);
        p.overdue_billed = round2(p.overdue_billed);
        for v in &mut p.aging {
            *v = round2(*v);
        }
    }

    let patterns = find_patterns(&mut rows, &slots, &expects, &batches, &latest_answered);

    // Claims to look at first: overdue, then answered with a problem, then
    // waiting, most at stake first.
    rows.sort_by(|a, b| {
        let rank = |r: &ClaimRow| match r.status {
            "overdue" => 0,
            "waiting" => 2,
            _ => 1,
        };
        rank(a)
            .cmp(&rank(b))
            .then(b.days.cmp(&a.days).then(b.billed.total_cmp(&a.billed)))
            .then(a.id.cmp(&b.id))
    });
    let unmatched = unmatched(ds, &groups, &slots, &readj);

    let mut payers = prow;
    payers.retain(|p| p.sent > 0);
    payers.sort_by(|a, b| {
        b.overdue_billed
            .total_cmp(&a.overdue_billed)
            .then(b.billed.total_cmp(&a.billed))
    });

    let dates: Vec<NaiveDate> = ds.sent.iter().filter_map(sent_on).collect();
    Matching {
        ready: true,
        as_of: Some(as_of),
        first_sent: dates.iter().min().copied(),
        last_sent: dates.iter().max().copied(),
        files: ds.files.iter().filter(|f| f.kind == "sent").count(),
        totals,
        payers,
        patterns,
        claims: rows,
        aging,
        unmatched,
        method: METHOD.into(),
    }
}

const METHOD: &str = "Each claim sent is matched with the decisions of the same payer on the same claim number, for a date of service within a month of it. Corrected claims (frequency 7) join the claim they replace, and the latest one sent is the one waiting for an answer. Voided claims (frequency 8) are left out.\n\nLines are matched by procedure code and date of service, or by the code billed that a payer reports (SVC06) when it paid a line under another; a line left unmatched beside a decided line of the same day that wasn't sent is taken as paid under that code. A line of an answered claim with no decision on any remittance was left off.\n\nEach payer's time to answer is learned from the claims it has answered in the last year (since a detected slowdown, when there is one): a claim still waiting longer than 95% of answers took, plus a quarter of that (at least a week), is overdue. Corrected claims get their own time, learned the same way from the payer's corrections, else from every payer's, else twice the time for originals, and never shorter than that. A payer with too few answered claims is learned from days to payment in its remittances, counted from the date of service, and a payer with no remittances gets 45 days.";

fn outcome(
    ds: &Dataset,
    ranges: &[(usize, usize)],
    by_pcn: &HashMap<&str, Vec<usize>>,
    slots: &[Slot],
    reference: &Reference,
    g: &Group,
) -> Outcome {
    let first = g.subs[0];
    let latest = *g.subs.last().expect("a group has a claim");
    let first_on = sent_on(first);
    let latest_on = sent_on(latest);
    let dos = first.claim.dos();
    // A correction whose original isn't on file replaces a claim the payer
    // may already have decided, so earlier decisions count too.
    let replaces_unknown = first.claim.is_replacement();
    let near = |ci: usize| {
        let c = &ds.claims[ci];
        let after =
            replaces_unknown || first_on.is_none_or(|f| c.remit >= f - Duration::days(EARLY));
        let same_visit = match (dos, c.dos) {
            (Some(a), Some(b)) => (a - b).num_days().abs() <= DOS_SLACK,
            _ => true,
        };
        after && same_visit
    };
    let candidates: Vec<usize> = by_pcn
        .get(g.id)
        .map(|v| v.iter().copied().filter(|&ci| near(ci)).collect())
        .unwrap_or_default();
    let own = slots[g.slot].ds;
    let mut decisions: Vec<usize> = candidates
        .iter()
        .copied()
        .filter(|&ci| Some(ds.claims[ci].payer as usize) == own)
        .collect();
    let mut other_payer = None;
    if decisions.is_empty() && !candidates.is_empty() {
        other_payer = Some(ds.claims[candidates[0]].payer as usize);
        decisions = candidates;
    }

    let first_answer = decisions
        .first()
        .filter(|_| first.claim.submitted.is_some() && !first.claim.is_replacement())
        .filter(|_| other_payer.is_none())
        .map(|&ci| {
            let r = ds.claims[ci].remit;
            (r, (r - first_on.unwrap_or(r)).num_days().max(0) as f64)
        });
    let is_correction = g.subs.len() > 1 || latest.claim.is_replacement();
    let correction_answer = latest_on
        .filter(|_| is_correction && other_payer.is_none())
        .and_then(|l| {
            let r = decisions
                .iter()
                .map(|&ci| ds.claims[ci].remit)
                .find(|&r| r >= l - Duration::days(EARLY))?;
            Some((r, (r - l).num_days().max(0) as f64))
        });
    let last_remit = decisions.last().map(|&ci| ds.claims[ci].remit);
    let answered = match (last_remit, latest_on) {
        (Some(r), Some(l)) => r >= l - Duration::days(EARLY),
        (Some(_), None) => true,
        (None, _) => false,
    };

    // Lines of the latest claim sent, against every decision since the first.
    let sent = &latest.claim.lines;
    let claim_dos = latest.claim.dos();
    // (decision, line index, reported recode)
    let mut state: Vec<Option<(usize, usize, bool)>> = vec![None; sent.len()];
    let mut extra: Vec<(usize, usize)> = Vec::new();
    for (di, &ci) in decisions.iter().enumerate() {
        let (s0, s1) = ranges[ci];
        let mut taken = vec![false; sent.len()];
        for li in s0..s1 {
            let l = &ds.lines[li];
            let code = ds.codes.name(l.code);
            if code == "(CLAIM)" {
                for (k, t) in taken.iter_mut().enumerate() {
                    if !*t {
                        *t = true;
                        state[k] = Some((di, li, false));
                    }
                }
                continue;
            }
            let same_day = |s: &LineIn| match (s.dos.or(claim_dos), l.dos) {
                (Some(a), Some(b)) => a == b,
                _ => true,
            };
            let find = |c: &str, taken: &[bool]| {
                (0..sent.len()).find(|&k| !taken[k] && sent[k].code == c && same_day(&sent[k]))
            };
            let hit = match l.billed_code.map(|b| ds.codes.name(b)) {
                Some(b) => find(b, &taken)
                    .map(|k| (k, true))
                    .or_else(|| find(code, &taken).map(|k| (k, false))),
                None => find(code, &taken).map(|k| (k, false)),
            };
            match hit {
                Some((k, rec)) => {
                    taken[k] = true;
                    state[k] = Some((di, li, rec));
                }
                None => extra.push((di, li)),
            }
        }
    }
    // A line sent that no decision mentions, beside a decided line of the same
    // day that wasn't sent: paid under that code.
    let mut inferred = vec![false; sent.len()];
    for k in 0..sent.len() {
        if state[k].is_some() {
            continue;
        }
        let day = sent[k].dos.or(claim_dos);
        if let Some(pos) = extra.iter().position(|&(_, li)| {
            let l = &ds.lines[li];
            day.is_none() || l.dos.is_none() || l.dos == day
        }) {
            let (di, li) = extra.remove(pos);
            state[k] = Some((di, li, false));
            inferred[k] = true;
        }
    }

    let waiting_for_latest = !answered;
    let mut paid = 0.0;
    let mut answered_on = None;
    let lines = sent
        .iter()
        .enumerate()
        .map(|(k, s)| {
            let base = LineRow {
                code: s.code.clone(),
                mods: s.mods.join(":"),
                units: s.units,
                billed: round2(s.billed),
                dos: s.dos.or(claim_dos),
                status: if decisions.is_empty() || waiting_for_latest {
                    "waiting"
                } else {
                    "missing"
                },
                paid_as: None,
                reported: false,
                allowed: None,
                paid: None,
                expected: None,
                reason: String::new(),
            };
            let Some((di, li, reported)) = state[k] else {
                return base;
            };
            let l = &ds.lines[li];
            let remit = ds.claims[decisions[di]].remit;
            answered_on = answered_on.max(Some(remit));
            paid += l.paid;
            let code = ds.codes.name(l.code);
            let recoded = (reported || inferred[k]) && code != s.code && code != "(CLAIM)";
            let reason = l
                .adj
                .iter()
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(k, _)| ds.carcs.name(*k).to_string())
                .filter(|_| l.denied)
                .unwrap_or_default();
            LineRow {
                status: if l.denied {
                    "denied"
                } else if recoded {
                    "recoded"
                } else if waiting_for_latest && di + 1 < decisions.len() {
                    "waiting"
                } else {
                    "paid"
                },
                paid_as: recoded.then(|| code.to_string()),
                reported: recoded && reported,
                allowed: Some(round2(l.allowed)),
                paid: Some(round2(l.paid)),
                expected: if recoded {
                    own.and_then(|p| reference.amount(p, s, s.dos.or(claim_dos)))
                } else {
                    None
                },
                reason,
                ..base
            }
        })
        .collect();
    let payer_claim_id = decisions
        .last()
        .map(|&ci| ds.claims[ci].payer_claim_id.clone())
        .unwrap_or_default();
    Outcome {
        other_payer,
        answered,
        answered_on,
        first_answer,
        correction_answer,
        lines,
        paid,
        payer_claim_id,
    }
}

fn find_patterns(
    rows: &mut [ClaimRow],
    slots: &[Slot],
    expects: &[Expect],
    batches: &HashMap<(usize, String, String), (usize, usize)>,
    latest_answered: &[Option<NaiveDate>],
) -> Vec<Pattern> {
    let slot_ix: HashMap<&str, usize> = slots
        .iter()
        .enumerate()
        .map(|(i, s)| (s.key.as_str(), i))
        .collect();
    let mut out: Vec<Pattern> = Vec::new();
    let mut claimed: HashSet<usize> = HashSet::new();
    let range = |rs: &[&ClaimRow]| -> (Option<NaiveDate>, Option<NaiveDate>, Option<NaiveDate>) {
        (
            rs.iter().filter_map(|r| r.sent_on).min(),
            rs.iter().filter_map(|r| r.sent_on).max(),
            rs.iter().filter_map(|r| r.dos).min(),
        )
    };
    let days_text = |e: &Expect| -> String {
        let p95 = e.p95.unwrap_or(e.after as f64).round();
        if e.from_service {
            format!(
                "pays 95% of claims within {} of the date of service",
                plural(p95 as usize, "day", "days")
            )
        } else {
            format!(
                "answers 95% of claims within {} of being sent",
                plural(p95 as usize, "day", "days")
            )
        }
    };

    // Batches the payer never answered, while it answered later ones.
    let mut overdue_by_batch: BTreeMap<(usize, String, String), Vec<usize>> = BTreeMap::new();
    for (i, r) in rows.iter().enumerate() {
        if r.status == "overdue"
            && let Some(&si) = slot_ix.get(r.payer_id.as_str())
            && slots[si].ds.is_some()
        {
            overdue_by_batch
                .entry((si, r.file.clone(), r.batch.clone()))
                .or_default()
                .push(i);
        }
    }
    for ((si, file, batch), ix) in &overdue_by_batch {
        let (total, answered) = batches
            .get(&(*si, file.clone(), batch.clone()))
            .copied()
            .unwrap_or_default();
        let rs: Vec<&ClaimRow> = ix.iter().map(|&i| &rows[i]).collect();
        let (since, last, oldest) = range(&rs);
        let later_answered = latest_answered[*si].is_some_and(|a| since.is_some_and(|s| a > s));
        if ix.len() < BATCH_MIN || answered > 0 || ix.len() < total || !later_answered {
            continue;
        }
        let e = &expects[*si];
        let p = &slots[*si];
        let billed: f64 = rs.iter().map(|r| r.billed).sum();
        let day = since.map(fmt_date).unwrap_or_else(|| "the same day".into());
        let waited = rs.iter().map(|r| r.days).min().unwrap_or(0);
        out.push(Pattern {
            id: format!("lost-{}-{}", slug(&p.key), slug(batch)),
            kind: "lost_batch",
            severity: "high",
            payer_id: p.key.clone(),
            payer: p.name.clone(),
            title: format!(
                "{} never answered the {} sent on {day}",
                p.name,
                plural(ix.len(), "claim", "claims")
            ),
            detail: format!(
                "None of the {} in batch {batch} ({file}) has a remittance after {}, while {} has answered claims sent since. It {}.",
                plural(ix.len(), "claim", "claims"),
                plural(waited as usize, "day", "days"),
                p.name,
                days_text(e)
            ),
            fix: format!(
                "Check the clearinghouse acknowledgments (999 and 277CA) for this batch. If {} never received it, resend the claims as originals with the acceptance report as proof of timely filing; if it did, call with the claim numbers.",
                p.name
            ),
            claims: ix.len(),
            lines: rs.iter().map(|r| r.lines.len()).sum(),
            amount: round2(billed),
            billed: round2(billed),
            since,
            last,
            oldest_dos: oldest,
            drift: None,
            file: Some(file.clone()),
            batch: Some(batch.clone()),
            codes: Vec::new(),
        });
        let pi = out.len() - 1;
        for &i in ix {
            claimed.insert(i);
            rows[i].pattern = Some(pi);
        }
    }

    // Other claims a payer hasn't answered, recodes and missing lines are
    // ranked together after the lost batches.
    let mut rest: Vec<(Pattern, Vec<usize>)> = Vec::new();
    let mut by_slot: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (i, r) in rows.iter().enumerate() {
        if r.status == "overdue"
            && !claimed.contains(&i)
            && let Some(&si) = slot_ix.get(r.payer_id.as_str())
        {
            by_slot.entry(si).or_default().push(i);
        }
    }
    for (si, ix) in by_slot {
        let p = &slots[si];
        let e = &expects[si];
        let rs: Vec<&ClaimRow> = ix.iter().map(|&i| &rows[i]).collect();
        let (since, last, oldest) = range(&rs);
        let billed: f64 = rs.iter().map(|r| r.billed).sum();
        let (lo, hi) = (
            rs.iter().map(|r| r.days).min().unwrap_or(0),
            rs.iter().map(|r| r.days).max().unwrap_or(0),
        );
        let ago = if lo == hi {
            format!("{} ago", plural(lo as usize, "day", "days"))
        } else {
            format!("{lo} to {hi} days ago")
        };
        let known = p.ds.is_some();
        let pat = if known {
            Pattern {
                id: format!("overdue-{}", slug(&p.key)),
                kind: "no_response",
                severity: if ix.len() >= 5 || billed >= 2000.0 {
                    "high"
                } else {
                    "medium"
                },
                payer_id: p.key.clone(),
                payer: p.name.clone(),
                title: format!(
                    "{} hasn't answered {}",
                    p.name,
                    plural(ix.len(), "claim", "claims")
                ),
                detail: format!(
                    "{} sent {ago}, and {} {}. {}",
                    if ix.len() == 1 { "It was" } else { "They were" },
                    p.name,
                    days_text(e),
                    if e.slowed.is_some() {
                        "That allows for its recent slowdown."
                    } else {
                        ""
                    }
                )
                .trim_end()
                .to_string(),
                fix: format!(
                    "Check each claim's status with {} (a 276 status request or its portal). Resend the ones it has no record of before the filing limit, with the clearinghouse acceptance report as proof they were sent on time.",
                    p.name
                ),
                claims: ix.len(),
                lines: rs.iter().map(|r| r.lines.len()).sum(),
                amount: round2(billed),
                billed: round2(billed),
                since,
                last,
                oldest_dos: oldest,
                drift: None,
                file: None,
                batch: None,
                codes: Vec::new(),
            }
        } else {
            Pattern {
                id: format!("no-remittances-{}", slug(&p.key)),
                kind: "no_remittances",
                severity: "high",
                payer_id: p.key.clone(),
                payer: p.name.clone(),
                title: format!(
                    "No remittance from {} for {}",
                    p.name,
                    plural(ix.len(), "claim", "claims")
                ),
                detail: format!(
                    "There isn't a single remittance from {} here, and its claims were sent {ago}.",
                    p.name
                ),
                fix: format!(
                    "Check that {}'s ERAs are enrolled with your clearinghouse and loaded here. If they are, check the claims' status with {} and resend any it has no record of.",
                    p.name, p.name
                ),
                claims: ix.len(),
                lines: rs.iter().map(|r| r.lines.len()).sum(),
                amount: round2(billed),
                billed: round2(billed),
                since,
                last,
                oldest_dos: oldest,
                drift: None,
                file: None,
                batch: None,
                codes: Vec::new(),
            }
        };
        rest.push((pat, ix));
    }

    // Lines paid under another code.
    let mut recodes: BTreeMap<(usize, String, String), Vec<(usize, usize)>> = BTreeMap::new();
    for (i, r) in rows.iter().enumerate() {
        let Some(&si) = slot_ix.get(r.payer_id.as_str()) else {
            continue;
        };
        for (k, l) in r.lines.iter().enumerate() {
            if let Some(to) = &l.paid_as {
                recodes
                    .entry((si, l.code.clone(), to.clone()))
                    .or_default()
                    .push((i, k));
            }
        }
    }
    let mut recode_pats: Vec<Pattern> = Vec::new();
    let mut recode_rows: Vec<Vec<usize>> = Vec::new();
    for ((si, from, to), ix) in recodes {
        if ix.len() < RECODE_MIN {
            continue;
        }
        let p = &slots[si];
        let ls: Vec<&LineRow> = ix.iter().map(|&(i, k)| &rows[i].lines[k]).collect();
        let claims: Vec<usize> = {
            let mut v: Vec<usize> = ix.iter().map(|x| x.0).collect();
            v.dedup();
            v
        };
        let rs: Vec<&ClaimRow> = claims.iter().map(|&i| &rows[i]).collect();
        let short: f64 = ls
            .iter()
            .filter_map(|l| Some((l.expected? - l.allowed?).max(0.0)))
            .sum();
        let allowed: f64 = ls.iter().filter_map(|l| l.allowed).sum();
        let expected: f64 = ls.iter().filter_map(|l| l.expected).sum();
        let answered: Vec<NaiveDate> = rs.iter().filter_map(|r| r.answered_on).collect();
        let reported = ls.iter().filter(|l| l.reported).count();
        let (_, _, oldest) = range(&rs);
        recode_pats.push(Pattern {
            id: format!("recoded-{}-{}-{}", slug(&p.key), slug(&from), slug(&to)),
            kind: "recoded",
            severity: if short >= 500.0 || ix.len() >= 10 {
                "high"
            } else {
                "medium"
            },
            payer_id: p.key.clone(),
            payer: p.name.clone(),
            title: format!(
                "{} paid {from} as {to} on {}",
                p.name,
                plural(ix.len(), "line", "lines")
            ),
            detail: format!(
                "The claims sent billed {from}; {} decided {} as {to}{}. {}",
                p.name,
                if ix.len() == 1 { "it" } else { "them" },
                if reported == ix.len() {
                    ", and says so on the remittance (SVC06)".to_string()
                } else if reported == 0 {
                    String::new()
                } else {
                    format!(
                        " ({} on the remittance, the others found by comparing the lines)",
                        fmt_int(reported as f64)
                    )
                },
                if expected > 0.0 {
                    format!(
                        "They were allowed {} where {from} would have been allowed {}: {} less.",
                        money(allowed),
                        money(expected),
                        money(short)
                    )
                } else {
                    format!("They were allowed {} in all.", money(allowed))
                }
            ),
            fix: format!(
                "Check that the notes support {from}. If they do, appeal with them; if {} recodes every such claim, ask your provider representative which policy it applies and whether your contract allows it.",
                p.name
            ),
            claims: claims.len(),
            lines: ix.len(),
            amount: round2(short),
            billed: round2(ls.iter().map(|l| l.billed).sum()),
            since: answered.iter().min().copied(),
            last: answered.iter().max().copied(),
            oldest_dos: oldest,
            drift: None,
            file: None,
            batch: None,
            codes: vec![CodeCount {
                code: from.clone(),
                paid_as: Some(to.clone()),
                lines: ix.len(),
                amount: round2(short),
            }],
        });
        recode_rows.push(claims);
    }

    // Lines a payer left off its answer.
    let mut missing: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (i, r) in rows.iter().enumerate() {
        if r.issues.contains(&"missing_lines")
            && let Some(&si) = slot_ix.get(r.payer_id.as_str())
        {
            missing.entry(si).or_default().push(i);
        }
    }
    let mut missing_pats: Vec<(Pattern, Vec<usize>)> = Vec::new();
    for (si, ix) in missing {
        let p = &slots[si];
        let rs: Vec<&ClaimRow> = ix.iter().map(|&i| &rows[i]).collect();
        let ls: Vec<&LineRow> = rs
            .iter()
            .flat_map(|r| r.lines.iter().filter(|l| l.status == "missing"))
            .collect();
        let billed: f64 = ls.iter().map(|l| l.billed).sum();
        let mut by_code: BTreeMap<&str, (usize, f64)> = BTreeMap::new();
        for l in &ls {
            let e = by_code.entry(l.code.as_str()).or_default();
            e.0 += 1;
            e.1 += l.billed;
        }
        let mut codes: Vec<CodeCount> = by_code
            .into_iter()
            .map(|(c, (n, b))| CodeCount {
                code: c.to_string(),
                paid_as: None,
                lines: n,
                amount: round2(b),
            })
            .collect();
        codes.sort_by(|a, b| b.lines.cmp(&a.lines).then(b.amount.total_cmp(&a.amount)));
        let answered: Vec<NaiveDate> = rs.iter().filter_map(|r| r.answered_on).collect();
        let (_, _, oldest) = range(&rs);
        let top = codes
            .first()
            .map(|c| {
                if codes.len() == 1 {
                    format!(" All of them are {}.", c.code)
                } else {
                    format!(
                        " Most often {} ({} of {}).",
                        c.code,
                        fmt_int(c.lines as f64),
                        fmt_int(ls.len() as f64)
                    )
                }
            })
            .unwrap_or_default();
        missing_pats.push((
            Pattern {
                id: format!("missing-{}", slug(&p.key)),
                kind: "missing_lines",
                severity: if ix.len() >= 10 || billed >= 1000.0 {
                    "high"
                } else {
                    "medium"
                },
                payer_id: p.key.clone(),
                payer: p.name.clone(),
                title: if ix.len() == 1 {
                    format!("{} answered a claim without all its lines", p.name)
                } else {
                    format!(
                        "{} answered {} without all their lines",
                        p.name,
                        plural(ix.len(), "claim", "claims")
                    )
                },
                detail: if ls.len() == 1 {
                    format!(
                        "One {} line ({}) has no decision on any remittance, paid or denied, though the rest of the claim was decided.",
                        ls[0].code,
                        money(billed)
                    )
                } else {
                    format!(
                        "{} ({}) on these claims have no decision on any remittance, paid or denied, though the rest of each claim was decided.{top}",
                        plural(ls.len(), "line", "lines"),
                        money(billed)
                    )
                },
                fix: format!(
                    "Ask {} to process the missing lines: a claim status request or a call with the claim numbers. Send a corrected claim only if it has no record of them.",
                    p.name
                ),
                claims: ix.len(),
                lines: ls.len(),
                amount: round2(billed),
                billed: round2(billed),
                since: answered.iter().min().copied(),
                last: answered.iter().max().copied(),
                oldest_dos: oldest,
                drift: None,
                file: None,
                batch: None,
                codes,
            },
            ix,
        ));
    }

    // Waiting longer than the payer used to take, since it slowed down.
    let mut slow: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (i, r) in rows.iter().enumerate() {
        if r.issues.contains(&"slow")
            && let Some(&si) = slot_ix.get(r.payer_id.as_str())
        {
            slow.entry(si).or_default().push(i);
        }
    }
    let mut slow_pats: Vec<(Pattern, Vec<usize>)> = Vec::new();
    for (si, ix) in slow {
        let p = &slots[si];
        let e = &expects[si];
        let Some(s) = &e.slowed else { continue };
        let rs: Vec<&ClaimRow> = ix.iter().map(|&i| &rows[i]).collect();
        let (since, last, oldest) = range(&rs);
        let billed: f64 = rs.iter().map(|r| r.billed).sum();
        slow_pats.push((
            Pattern {
                id: format!("slow-{}", slug(&p.key)),
                kind: "slow",
                severity: "info",
                payer_id: p.key.clone(),
                payer: p.name.clone(),
                title: format!(
                    "{} waiting longer than {} used to take",
                    plural(ix.len(), "claim", "claims"),
                    p.name
                ),
                detail: format!(
                    "{} has paid more slowly since {}. These claims are past the {} it used to take, but within the {} it takes now, so they aren't overdue yet.",
                    p.name,
                    fmt_date(s.onset),
                    plural(s.before_after as usize, "day", "days"),
                    plural(e.after as usize, "day", "days")
                ),
                fix: format!(
                    "Nothing to resend yet. Expect {} to pay these later than it used to, and plan cash for it; they turn overdue after {}.",
                    p.name,
                    plural(e.after as usize, "day", "days")
                ),
                claims: ix.len(),
                lines: rs.iter().map(|r| r.lines.len()).sum(),
                amount: round2(billed),
                billed: round2(billed),
                since,
                last,
                oldest_dos: oldest,
                drift: Some(s.drift.clone()),
                file: None,
                batch: None,
                codes: Vec::new(),
            },
            ix,
        ));
    }

    // Most serious and most at stake first; slowdowns last.
    rest.extend(recode_pats.into_iter().zip(recode_rows));
    rest.extend(missing_pats);
    let rank = |p: &Pattern| match p.severity {
        "high" => 0,
        "medium" => 1,
        _ => 2,
    };
    rest.sort_by(|a, b| {
        rank(&a.0)
            .cmp(&rank(&b.0))
            .then(b.0.amount.total_cmp(&a.0.amount))
    });
    rest.extend(slow_pats);
    for (p, ix) in rest {
        out.push(p);
        let pi = out.len() - 1;
        for i in ix {
            rows[i].pattern.get_or_insert(pi);
        }
    }
    out
}

fn unmatched(ds: &Dataset, groups: &[Group], slots: &[Slot], readj: &[bool]) -> Unmatched {
    let sent_ids: HashSet<&str> = groups.iter().map(|g| g.id).collect();
    // For each payer claims were sent to, the dates of service they cover.
    let mut window: HashMap<usize, (NaiveDate, NaiveDate)> = HashMap::new();
    for g in groups {
        let (Some(p), Some(d)) = (slots[g.slot].ds, g.subs[0].claim.dos()) else {
            continue;
        };
        let w = window.entry(p).or_insert((d, d));
        w.0 = w.0.min(d);
        w.1 = w.1.max(d);
    }
    let mut out = Unmatched::default();
    let mut by_payer: BTreeMap<usize, (usize, f64)> = BTreeMap::new();
    let mut rows = Vec::new();
    for (i, c) in ds.claims.iter().enumerate() {
        if readj[i] || sent_ids.contains(c.pcn.as_str()) {
            continue;
        }
        let (Some(&(lo, hi)), Some(d)) = (window.get(&(c.payer as usize)), c.dos) else {
            continue;
        };
        if d < lo || d > hi {
            continue;
        }
        out.claims += 1;
        out.paid += c.paid;
        let e = by_payer.entry(c.payer as usize).or_default();
        e.0 += 1;
        e.1 += c.paid;
        rows.push(UnmatchedRow {
            id: c.pcn.clone(),
            payer_id: ds.payers[c.payer as usize].key.clone(),
            payer: ds.payers[c.payer as usize].name.clone(),
            dos: c.dos,
            remit: c.remit,
            billed: round2(c.charge),
            paid: round2(c.paid),
            payer_claim_id: c.payer_claim_id.clone(),
        });
    }
    rows.sort_by(|a, b| b.remit.cmp(&a.remit).then(a.id.cmp(&b.id)));
    rows.truncate(MAX_UNMATCHED);
    out.rows = rows;
    out.paid = round2(out.paid);
    out.by_payer = by_payer
        .into_iter()
        .map(|(p, (n, paid))| UnmatchedPayer {
            payer_id: ds.payers[p].key.clone(),
            payer: ds.payers[p].name.clone(),
            claims: n,
            paid: round2(paid),
        })
        .collect();
    out.by_payer.sort_by_key(|p| std::cmp::Reverse(p.claims));
    out
}

/// Lines for the CSV export: every listed claim's lines.
pub fn claims_csv(m: &Matching) -> String {
    let mut out = String::from(
        "payer,payer_id,claim,payer_claim_id,date_of_service,sent_on,status,days,expected_by,line_status,procedure_code,modifiers,units,billed,paid_as,allowed,paid,issue\n",
    );
    let field = |s: &str| {
        if s.contains([',', '"', '\n']) {
            format!("\"{}\"", s.replace('"', "\"\""))
        } else {
            s.to_string()
        }
    };
    let date = |d: Option<NaiveDate>| d.map(|d| d.to_string()).unwrap_or_default();
    let num = |v: Option<f64>| v.map(|v| format!("{v:.2}")).unwrap_or_default();
    for c in &m.claims {
        for l in &c.lines {
            let row = [
                field(&c.payer),
                field(&c.payer_id),
                field(&c.id),
                field(&c.payer_claim_id),
                date(c.dos),
                date(c.sent_on),
                c.status.to_string(),
                c.days.to_string(),
                date(c.expected_by),
                l.status.to_string(),
                field(&l.code),
                field(&l.mods),
                format!("{}", l.units),
                format!("{:.2}", l.billed),
                field(l.paid_as.as_deref().unwrap_or("")),
                num(l.allowed),
                num(l.paid),
                c.issues.join(" "),
            ];
            out.push_str(&row.join(","));
            out.push('\n');
        }
    }
    out
}
