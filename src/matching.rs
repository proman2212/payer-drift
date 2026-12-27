//! Claims sent matched with the remittances that answer them.
//!
//! Each claim in an 837 (or a claims CSV) is matched with the payer's
//! decisions on the same claim number: paid, denied, partly paid, or not
//! answered yet. Every payer's normal time to answer is learned from the
//! claims it has answered, so a claim still waiting long past it is flagged,
//! and a whole batch with no answer stands out from scattered ones. Lines a
//! payer left off its answer, or paid under another code, are found by
//! comparing the lines sent with the lines decided.
//!
//! With the clearinghouse's 999s and the 277CAs of the clearinghouse and the
//! payers, each claim also shows where it stopped: a batch rejected before
//! it reached any payer, a claim a payer rejected and nobody sent again, a
//! claim the payer accepted and then never decided.

use crate::ack::{BatchAck, ClaimAck, Stage};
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
/// A 277 or 999 dated this long after a claim was sent can still be about it.
const ACK_WINDOW: i64 = 120;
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
    /// What the 999s and 277CAs said, when any were added.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acks: Option<AckTotals>,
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
    pub rejected: usize,
    pub rejected_billed: f64,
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

/// The acknowledgments of the claims sent.
#[derive(Serialize, Default, Clone)]
pub struct AckTotals {
    pub files: usize,
    /// The dates the acknowledgments cover.
    pub first: Option<NaiveDate>,
    pub last: Option<NaiveDate>,
    /// Claims with an acknowledgment of their first submission.
    pub claims: usize,
    /// Of those, accepted the first time they were sent.
    pub accepted_first: usize,
    /// Claims rejected and not sent again since.
    pub rejected: usize,
    pub rejected_billed: f64,
    /// Of those, rejected with their whole batch by a 999.
    pub batch_rejected: usize,
    /// Claims rejected once, then sent again and accepted.
    pub resent: usize,
    /// Claims waiting that a payer has accepted for processing.
    pub payer_accepted_waiting: usize,
    /// Claims waiting with no acknowledgment at all, though the
    /// acknowledgments cover the day they were sent.
    pub unacknowledged: usize,
    /// Median days from sending a claim to the payer accepting it.
    pub median_payer_days: Option<f64>,
}

/// The latest acknowledgment of a claim's submission.
#[derive(Serialize, Clone, Default)]
pub struct AckBrief {
    /// `batch_accepted` or `batch_rejected` (a 999), or `received`,
    /// `accepted`, `rejected`, `not_found` or `error` (a 277).
    pub stage: &'static str,
    /// Who said so: the clearinghouse or the payer.
    pub by: String,
    #[serde(skip_serializing_if = "is_false")]
    pub by_payer: bool,
    pub on: Option<NaiveDate>,
    pub text: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub codes: Vec<String>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub payer_claim_id: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub trace: String,
}

/// One step of a claim's way from being sent to being decided.
#[derive(Serialize, Clone)]
pub struct Step {
    pub on: Option<NaiveDate>,
    /// `sent`, `resent`, `corrected`, `batch_accepted`, `batch_rejected`,
    /// `received`, `accepted`, `rejected`, `not_found`, `error`, `paid`,
    /// `denied`, `partial` or `reversed`.
    pub kind: &'static str,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub by: String,
    pub text: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub codes: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub errors: Vec<String>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub reference: String,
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
    /// `waiting`, `overdue`, `rejected`, `paid`, `denied` or `partial`.
    pub status: &'static str,
    /// Any of `no_response`, `slow`, `resubmitted`, `missing_lines`,
    /// `recoded`, `other_payer`, `no_remittances`, `rejected` and `no_ack`.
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
    /// The latest acknowledgment: of the rejected submission for a claim
    /// rejected, else of the one waiting or answered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ack: Option<AckBrief>,
    /// Sent, acknowledged, rejected, sent again, decided: oldest first.
    pub history: Vec<Step>,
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
    /// The submissions matched with decisions: every one not rejected (or
    /// every one, when all were rejected), oldest first.
    subs: Vec<&'a SentClaim>,
    /// Every submission, oldest first, with its index in `Dataset::sent`.
    all: Vec<(usize, &'a SentClaim)>,
}

fn sent_on(s: &SentClaim) -> Option<NaiveDate> {
    s.claim.submitted.or_else(|| s.claim.dos())
}

/// What came back for one claim sent: the 999 for its transaction set and
/// its 277 statuses, oldest first (a payer's after a clearinghouse's of the
/// same day).
#[derive(Default, Clone)]
struct SubAck<'a> {
    batch: Option<&'a BatchAck>,
    claims: Vec<&'a ClaimAck>,
}

/// The latest word on a claim sent.
enum Word<'a> {
    Batch(&'a BatchAck),
    Claim(&'a ClaimAck),
}

impl<'a> SubAck<'a> {
    fn any(&self) -> bool {
        self.batch.is_some() || !self.claims.is_empty()
    }

    /// The last 277 status, unless a 999 came after it.
    fn word(&self) -> Option<Word<'a>> {
        match (self.batch, self.claims.last()) {
            (Some(b), Some(c)) if b.date > c.date => Some(Word::Batch(b)),
            (_, Some(c)) => Some(Word::Claim(c)),
            (Some(b), None) => Some(Word::Batch(b)),
            (None, None) => None,
        }
    }

    /// Rejected (or not found) and never accepted after.
    fn refused(&self) -> bool {
        match self.word() {
            Some(Word::Batch(b)) => b.rejected(),
            Some(Word::Claim(c)) => c.refused(),
            None => false,
        }
    }

    fn payer_accepted(&self) -> Option<&'a ClaimAck> {
        self.claims
            .iter()
            .find(|c| c.by_payer && c.stage() == Some(Stage::Accepted))
            .copied()
    }
}

fn near_sent(sent: Option<NaiveDate>, ack: Option<NaiveDate>) -> bool {
    match (sent, ack) {
        (Some(s), Some(a)) => a >= s - Duration::days(1) && a <= s + Duration::days(ACK_WINDOW),
        _ => true,
    }
}

/// Each acknowledgment, linked to the claim sent it answers: a 999 by the
/// 837's group and set control numbers, a 277 by claim number, then the
/// batch it names, the payer, the charge and the latest sent before it.
fn link_acks<'a>(ds: &'a Dataset, sub_slot: &[usize], slots: &[Slot]) -> Vec<SubAck<'a>> {
    let mut out = vec![SubAck::default(); ds.sent.len()];
    if ds.acks.is_empty() && ds.batch_acks.is_empty() {
        return out;
    }
    let mut by_group: HashMap<&str, Vec<usize>> = HashMap::new();
    let mut by_id: HashMap<&str, Vec<usize>> = HashMap::new();
    for (i, s) in ds.sent.iter().enumerate() {
        if !s.claim.group.is_empty() {
            by_group.entry(s.claim.group.as_str()).or_default().push(i);
        }
        by_id.entry(s.claim.id.as_str()).or_default().push(i);
    }
    for b in &ds.batch_acks {
        for &i in by_group.get(b.group.as_str()).into_iter().flatten() {
            let s = &ds.sent[i];
            if b.set.as_deref().is_some_and(|set| set != s.claim.set)
                || !near_sent(sent_on(s), b.date)
            {
                continue;
            }
            let cur = &mut out[i].batch;
            if cur.is_none_or(|c| c.date <= b.date) {
                *cur = Some(b);
            }
        }
    }
    let keys: Vec<(String, String)> = ds
        .payers
        .iter()
        .map(|p| (p.key.clone(), p.name.clone()))
        .collect();
    let mut payer_slot: HashMap<(&str, &str), Option<usize>> = HashMap::new();
    for a in &ds.acks {
        let Some(ix) = by_id.get(a.claim_id.as_str()) else {
            continue;
        };
        let ps = if a.by_payer {
            *payer_slot
                .entry((a.source_id.as_str(), a.source.as_str()))
                .or_insert_with(|| {
                    contract::match_payer(&keys, &a.source_id, &a.source)
                        .and_then(|p| slots.iter().position(|s| s.ds == Some(p)))
                })
        } else {
            None
        };
        let best = ix
            .iter()
            .copied()
            .filter(|&i| near_sent(sent_on(&ds.sent[i]), a.date))
            .max_by_key(|&i| {
                let s = &ds.sent[i];
                (
                    !a.batch.is_empty() && a.batch == s.batch,
                    ps.is_none_or(|p| p == sub_slot[i]),
                    a.charge
                        .is_some_and(|c| (c - s.claim.billed()).abs() < 0.005),
                    sent_on(s),
                )
            });
        if let Some(i) = best {
            out[i].claims.push(a);
        }
    }
    for s in &mut out {
        s.claims.sort_by_key(|c| (c.date, c.by_payer));
    }
    out
}

/// Clearinghouse names by the IDs they send 999s under, from their 277CAs.
fn clearinghouses(ds: &Dataset) -> HashMap<&str, &str> {
    let mut out = HashMap::new();
    for a in ds.acks.iter().filter(|a| !a.by_payer) {
        if !a.source_id.is_empty() && !a.source.is_empty() {
            out.entry(a.source_id.as_str()).or_insert(a.source.as_str());
        }
    }
    out
}

fn house_name(b: &BatchAck, houses: &HashMap<&str, &str>) -> String {
    houses
        .get(b.sender.as_str())
        .map(|n| n.to_string())
        .unwrap_or_else(|| "Clearinghouse".into())
}

fn stage_name(st: Option<Stage>) -> &'static str {
    match st {
        Some(Stage::Received) => "received",
        Some(Stage::Accepted) => "accepted",
        Some(Stage::Rejected) => "rejected",
        Some(Stage::NotFound) => "not_found",
        Some(Stage::Error) => "error",
        None => "status",
    }
}

fn batch_text(b: &BatchAck) -> String {
    let what = crate::ack::ack_code_text(&b.code);
    let errors: Vec<String> = b.errors.iter().map(|e| e.text.clone()).collect();
    if b.rejected() && !errors.is_empty() {
        format!("999 {}: {}", what.to_lowercase(), errors_text(&errors))
    } else {
        format!("999 {}", what.to_lowercase())
    }
}

/// A 999's errors in a phrase. Errors in one segment read as one: "NM1
/// segment 7 in loop 2010AA (billing provider): NM108 and NM109 required
/// data elements missing".
fn errors_text(errors: &[String]) -> String {
    let split = |e: &str| {
        e.rsplit_once(": ")
            .map(|(a, b)| (a.to_string(), b.to_string()))
    };
    let tail = |p: &str| {
        p.split_once(' ')
            .map(|x| x.1.to_string())
            .unwrap_or_default()
    };
    match errors {
        [] => String::new(),
        [one] => one.clone(),
        _ if errors.len() <= 3 => {
            let parts: Option<Vec<(String, String)>> = errors.iter().map(|e| split(e)).collect();
            match parts {
                Some(parts)
                    if parts
                        .iter()
                        .all(|(place, p)| *place == parts[0].0 && tail(p) == tail(&parts[0].1)) =>
                {
                    let els: Vec<&str> = parts
                        .iter()
                        .map(|(_, p)| p.split(' ').next().unwrap_or(""))
                        .collect();
                    format!(
                        "{}: {} {}",
                        parts[0].0,
                        els.join(" and "),
                        tail(&parts[0].1).replace("data element ", "data elements ")
                    )
                }
                _ => errors.join("; "),
            }
        }
        [one, rest @ ..] => format!("{one}, and {} more", plural(rest.len(), "error", "errors")),
    }
}

fn claim_text(c: &ClaimAck) -> String {
    let mut parts: Vec<String> = Vec::new();
    for st in &c.statuses {
        let t = st.text();
        if !parts.contains(&t) {
            parts.push(t);
        }
    }
    let mut out = parts.join("; ");
    let lines: Vec<String> = c
        .lines
        .iter()
        .filter(|l| {
            l.statuses.iter().any(|s| {
                matches!(
                    stage_of(&s.category),
                    Some(Stage::Rejected | Stage::NotFound)
                )
            })
        })
        .map(|l| format!("{} ({})", l.code, l.statuses[0].text().to_lowercase()))
        .collect();
    if !lines.is_empty() {
        out.push_str(&format!(". Lines: {}", lines.join(", ")));
    }
    out
}

use crate::ack::stage_of;

fn brief(sa: &SubAck, houses: &HashMap<&str, &str>) -> Option<AckBrief> {
    Some(match sa.word()? {
        Word::Batch(b) => AckBrief {
            stage: if b.rejected() {
                "batch_rejected"
            } else {
                "batch_accepted"
            },
            by: house_name(b, houses),
            by_payer: false,
            on: b.date,
            text: batch_text(b),
            codes: Vec::new(),
            payer_claim_id: String::new(),
            trace: String::new(),
        },
        Word::Claim(c) => AckBrief {
            stage: stage_name(c.stage()),
            by: c.source.clone(),
            by_payer: c.by_payer,
            on: c.date,
            text: claim_text(c),
            codes: c.statuses.iter().map(|s| s.key()).collect(),
            payer_claim_id: c.payer_claim_id.clone(),
            trace: c.trace.clone(),
        },
    })
}

/// The steps of one submission: sent, then what came back for it.
fn sub_steps(
    s: &SentClaim,
    kind: &'static str,
    file: &str,
    sa: &SubAck,
    houses: &HashMap<&str, &str>,
    out: &mut Vec<Step>,
) {
    out.push(Step {
        on: sent_on(s),
        kind,
        by: String::new(),
        text: format!(
            "{} in batch {} ({file})",
            money(s.claim.billed()),
            if s.batch.is_empty() { "?" } else { &s.batch }
        ),
        codes: Vec::new(),
        errors: Vec::new(),
        reference: s.batch.clone(),
    });
    if let Some(b) = sa.batch {
        out.push(Step {
            on: b.date,
            kind: if b.rejected() {
                "batch_rejected"
            } else {
                "batch_accepted"
            },
            by: house_name(b, houses),
            text: format!("999 {}", crate::ack::ack_code_text(&b.code).to_lowercase()),
            codes: Vec::new(),
            errors: b.errors.iter().map(|e| e.text.clone()).collect(),
            reference: format!("{}/{}", b.group, b.set.as_deref().unwrap_or("")),
        });
    }
    for c in &sa.claims {
        out.push(Step {
            on: c.date,
            kind: stage_name(c.stage()),
            by: c.source.clone(),
            text: claim_text(c),
            codes: c.statuses.iter().map(|s| s.key()).collect(),
            errors: Vec::new(),
            reference: if c.payer_claim_id.is_empty() {
                c.trace.clone()
            } else {
                c.payer_claim_id.clone()
            },
        });
    }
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
    /// Every remittance claim that decided it, oldest first.
    decisions: Vec<usize>,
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
    let mut sub_slot = vec![0usize; ds.sent.len()];
    for (ix, s) in ds.sent.iter().enumerate() {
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
        sub_slot[ix] = slot;
        let gi = *group_of.entry((slot, c.id.as_str())).or_insert_with(|| {
            groups.push(Group {
                slot,
                id: &c.id,
                subs: Vec::new(),
                all: Vec::new(),
            });
            groups.len() - 1
        });
        groups[gi].all.push((ix, s));
    }
    // What the clearinghouse and payers said about each claim sent. A
    // submission rejected (and not accepted since) never reached the payer:
    // it isn't matched with decisions, and a claim sent again after it is
    // the one waiting, not a correction.
    let sub_acks = link_acks(ds, &sub_slot, &slots);
    let houses = clearinghouses(ds);
    for g in &mut groups {
        // Stable: same-day corrections keep the order they were read in.
        g.all.sort_by_key(|(_, s)| sent_on(s));
        let kept: Vec<&SentClaim> = g
            .all
            .iter()
            .filter(|(i, _)| !sub_acks[*i].refused())
            .map(|(_, s)| *s)
            .collect();
        g.subs = if kept.is_empty() {
            g.all.iter().map(|(_, s)| *s).collect()
        } else {
            kept
        };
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
                rejected: 0,
                rejected_billed: 0.0,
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
    let ack_dates: Vec<NaiveDate> = ds
        .acks
        .iter()
        .filter_map(|a| a.date)
        .chain(ds.batch_acks.iter().filter_map(|b| b.date))
        .collect();
    let mut at = AckTotals {
        files: ds.files.iter().filter(|f| f.kind == "ack").count(),
        first: ack_dates.iter().min().copied(),
        last: ack_dates.iter().max().copied(),
        ..Default::default()
    };
    // Claims sent on these days should have been acknowledged by now.
    let (ack_first, ack_last) = (at.first, at.last);
    let covered = |d: Option<NaiveDate>| match (d, ack_first, ack_last) {
        (Some(d), Some(f), Some(l)) => d >= f - Duration::days(1) && d <= l - Duration::days(2),
        _ => false,
    };
    let mut payer_ack_days: Vec<f64> = Vec::new();
    // (who rejected, status) → (claims resent after it, first rejected).
    let mut resent_by: HashMap<(String, String), (usize, Option<NaiveDate>)> = HashMap::new();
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
        let ix_of = |c: &SentClaim| {
            g.all
                .iter()
                .find(|(_, s)| std::ptr::eq(*s, c))
                .map(|(i, _)| *i)
                .expect("a submission of the group")
        };
        let latest_ack = &sub_acks[ix_of(latest)];
        let (last_ix, last_all) = *g.all.last().expect("a group has a claim");
        // The latest submission was rejected, and nothing was decided after.
        let rejected_now = sub_acks[last_ix].refused()
            && !(o.answered
                && o.answered_on.is_some_and(|a| {
                    sent_on(last_all).is_none_or(|s| a >= s - Duration::days(EARLY))
                }));
        // Acknowledgments: accepted the first time, or rejected and resent.
        if sub_acks[g.all[0].0].any() {
            at.claims += 1;
            if !sub_acks[g.all[0].0].refused() {
                at.accepted_first += 1;
            }
        }
        let first_ref = g.all.iter().position(|(i, _)| sub_acks[*i].refused());
        let last_ok = g.all.iter().rposition(|(i, _)| !sub_acks[*i].refused());
        if let (Some(a), Some(b)) = (first_ref, last_ok)
            && b > a
        {
            at.resent += 1;
            if let Some(br) = brief(&sub_acks[g.all[a].0], &houses) {
                let key = br.codes.first().cloned().unwrap_or(br.stage.to_string());
                let e = resent_by.entry((br.by.clone(), key)).or_default();
                e.0 += 1;
                e.1 = match e.1 {
                    Some(d) => Some(d.min(br.on.unwrap_or(d))),
                    None => br.on,
                };
            }
        }
        if let Some(pa) = latest_ack.payer_accepted()
            && let (Some(a), Some(s)) = (pa.date, sent_on(latest))
        {
            payer_ack_days.push((a - s).num_days().max(0) as f64);
        }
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
            if rejected_now {
                // A correction sent after the answer was rejected.
                issues.push("rejected");
            }
        } else if rejected_now {
            status = "rejected";
            issues.push("rejected");
            let br = brief(&sub_acks[last_ix], &houses);
            let on = br.as_ref().and_then(|b| b.on).or(sent_on(last_all));
            days = on.map_or(0, |d| (as_of - d).num_days().max(0));
            at.rejected += 1;
            at.rejected_billed += billed;
            if br.is_some_and(|b| b.stage == "batch_rejected") {
                at.batch_rejected += 1;
            }
            pr.rejected += 1;
            pr.rejected_billed += billed;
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
            if latest_ack.payer_accepted().is_some() {
                at.payer_accepted_waiting += 1;
            } else if !latest_ack.any() && covered(sent_on(latest)) {
                issues.push("no_ack");
                at.unacknowledged += 1;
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
        // A rejected claim is shown as the submission rejected.
        let shown = if rejected_now { last_all } else { latest };
        let mut history: Vec<Step> = Vec::new();
        for (k, (i, s)) in g.all.iter().enumerate() {
            let kind = if k == 0 {
                "sent"
            } else if s.claim.frequency == "8" {
                "voided"
            } else if s.claim.is_replacement() {
                "corrected"
            } else {
                "resent"
            };
            let fname = &ds.files[s.file as usize].name;
            sub_steps(s, kind, fname, &sub_acks[*i], &houses, &mut history);
        }
        // Every remittance that decided it: an answer to the original
        // before a correction, and the answer to the correction.
        for &ci in &o.decisions {
            let c = &ds.claims[ci];
            let (s0, s1) = ranges[ci];
            let denied: Vec<&crate::model::Line> =
                ds.lines[s0..s1].iter().filter(|l| l.denied).collect();
            let mut reasons: Vec<String> = Vec::new();
            for l in &denied {
                if let Some((k, _)) = l.adj.iter().max_by(|a, b| a.1.total_cmp(&b.1)) {
                    let r = ds.carcs.name(*k).to_string();
                    if !reasons.contains(&r) {
                        reasons.push(r);
                    }
                }
            }
            let (kind, text) = if c.status == 22 {
                ("reversed", format!("Payment reversed: {}", money(c.paid)))
            } else if c.paid <= 0.0 {
                ("denied", "Denied on the remittance".to_string())
            } else if !denied.is_empty() {
                (
                    "partial",
                    format!(
                        "Paid {}, {} denied, on the remittance",
                        money(c.paid),
                        plural(denied.len(), "line", "lines")
                    ),
                )
            } else {
                ("paid", format!("Paid {} on the remittance", money(c.paid)))
            };
            history.push(Step {
                on: Some(c.remit),
                kind,
                by: ds.payers[c.payer as usize].name.clone(),
                text,
                codes: reasons,
                errors: Vec::new(),
                reference: c.payer_claim_id.clone(),
            });
        }
        history.sort_by_key(|st| st.on);
        rows.push(ClaimRow {
            key: format!("{}|{}", slot.key, g.id),
            id: g.id.to_string(),
            payer_id: slot.key.clone(),
            payer: slot.name.clone(),
            dos,
            sent_on: sent_on(shown),
            dated_by_service: shown.claim.submitted.is_none(),
            submissions: g.all.len(),
            file: ds.files[shown.file as usize].name.clone(),
            batch: shown.batch.clone(),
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
            ack: brief(&sub_acks[ix_of(shown)], &houses),
            history,
            lines: o.lines,
        });
    }
    at.rejected_billed = round2(at.rejected_billed);
    if !payer_ack_days.is_empty() {
        at.median_payer_days = Some(stats::median(&payer_ack_days));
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
        p.rejected_billed = round2(p.rejected_billed);
        p.waiting_billed = round2(p.waiting_billed);
        p.overdue_billed = round2(p.overdue_billed);
        for v in &mut p.aging {
            *v = round2(*v);
        }
    }

    let acks_loaded = at.files > 0 || !ds.acks.is_empty() || !ds.batch_acks.is_empty();
    let patterns = find_patterns(
        &mut rows,
        &slots,
        &expects,
        &batches,
        &latest_answered,
        acks_loaded,
        &resent_by,
    );

    // Claims to look at first: rejected and overdue, then answered with a
    // problem, then waiting, most at stake first.
    rows.sort_by(|a, b| {
        let rank = |r: &ClaimRow| match r.status {
            "rejected" | "overdue" => 0,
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
        acks: acks_loaded.then_some(at),
        method: if acks_loaded {
            format!("{METHOD}\n\n{METHOD_ACKS}")
        } else {
            METHOD.into()
        },
    }
}

const METHOD_ACKS: &str = "Acknowledgments are matched with the claims sent: a 999 by the 837's group and transaction set control numbers (GS06 and ST02), a 277CA by claim number, then by the batch it names (the 837's BHT03), the payer and the charge. A claim whose latest acknowledgment rejects it (a 999 rejecting its batch, or a 277CA in category A3, A4, A6, A7 or A8) never entered the payer's system: it isn't waiting for an answer, and a claim sent again after it is the one waiting, timed from when it was sent. A rejected claim not sent again is listed with the reason, and one waiting with no acknowledgment at all, though acknowledgments cover the day it was sent, is flagged.";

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
        decisions,
    }
}

/// `A7:164:IL` → (`A7`, `164`, `IL`).
fn status_parts(key: &str) -> (&str, &str, &str) {
    let mut it = key.split(':');
    (
        it.next().unwrap_or(""),
        it.next().unwrap_or(""),
        it.next().unwrap_or(""),
    )
}

fn with_article(s: &str) -> String {
    let vowel = s.chars().next().is_some_and(|c| "aeiouAEIOU".contains(c));
    // "an NPI", "a member ID".
    let an = vowel || s.starts_with("NPI");
    format!("{} {s}", if an { "an" } else { "a" })
}

/// Why claims were rejected, to follow "rejected N claims for".
pub(crate) fn reason_phrase(key: &str) -> String {
    let (cat, code, ent) = status_parts(key);
    let thing = match code {
        "164" => "member ID",
        "29" | "30" | "32" | "33" => "subscriber ID",
        "562" => "NPI",
        "128" => "tax ID",
        "145" => "taxonomy code",
        "187" => "dates of service",
        "158" => "date of birth",
        "454" => "procedure code",
        "116" => return "being sent to the wrong payer".into(),
        "54" => return "being duplicates".into(),
        "400" => return "being out of balance".into(),
        c => crate::ack::status_text(c).unwrap_or("information"),
    };
    let whose = match crate::ack::entity_text(ent) {
        Some(e) if !thing.starts_with("subscriber") => format!("{e} {thing}"),
        _ => thing.to_string(),
    };
    match cat {
        "A6" => format!("{} missing", with_article(&whose)),
        "A7" => with_article(&format!("invalid {whose}")),
        "A8" => format!("{} that conflicts with other fields", with_article(&whose)),
        "A4" => "no record of the claim".into(),
        _ => whose,
    }
}

/// What to correct on one claim rejected with a 277CA status key, before it
/// is sent again.
pub(crate) fn fix_one(key: &str, by: &str) -> String {
    let (_, code, _) = status_parts(key);
    match code {
        "164" | "29" | "30" | "31" | "32" | "33" => format!(
            "Check the patient's current insurance card, or run an eligibility check (270/271) with {by}, and correct the member ID and name to match what {by} has."
        ),
        "562" | "145" | "128" => format!(
            "Check the provider's NPI, taxonomy and tax ID against their enrollment with {by}."
        ),
        "187" => "Check the dates of service and correct them.".into(),
        "116" => {
            "Check the patient's coverage and send the claim to the payer that covers it.".into()
        }
        _ => format!("Correct what {by}'s 277CA names on the claim."),
    }
}

/// What to do about a rejection, ending with how to send the claims again.
fn reason_fix(key: &str, by: &str, stage: &str) -> String {
    let (_, code, _) = status_parts(key);
    let base = match code {
        "164" | "29" | "30" | "31" | "32" | "33" => format!(
            "Check each patient's current insurance card, or run an eligibility check (270/271) with {by}, and correct the member ID and name to match what {by} has."
        ),
        "562" | "145" | "128" => format!(
            "Check the provider's NPI, taxonomy and tax ID against their enrollment with {by}, and correct them in your billing system."
        ),
        "187" => "Check the dates of service on each claim and correct them.".into(),
        "116" => {
            "Check each patient's coverage and send the claim to the payer that covers it.".into()
        }
        "54" => {
            return format!(
                "Don't send these again: {by} already has them. Check the status of the claims they duplicate instead."
            );
        }
        _ if stage == "not_found" => {
            format!("{by} says it has no record of these claims, so they were never received.")
        }
        _ => format!("Correct what {by}'s 277CA names on each claim."),
    };
    format!(
        "{base} Then send each as a new claim (frequency 1): a rejected claim was never accepted, so it isn't a correction. The filing limit keeps running until {by} accepts it."
    )
}

fn find_patterns(
    rows: &mut [ClaimRow],
    slots: &[Slot],
    expects: &[Expect],
    batches: &HashMap<(usize, String, String), (usize, usize)>,
    latest_answered: &[Option<NaiveDate>],
    acks_loaded: bool,
    resent_by: &HashMap<(String, String), (usize, Option<NaiveDate>)>,
) -> Vec<Pattern> {
    let slot_ix: HashMap<&str, usize> = slots
        .iter()
        .enumerate()
        .map(|(i, s)| (s.key.as_str(), i))
        .collect();
    let mut out: Vec<Pattern> = Vec::new();
    let mut out_rest_rejected: Vec<(Pattern, Vec<usize>)> = Vec::new();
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

    // Batches a 999 rejected: none of their claims reached a payer.
    let mut rejected_batches: BTreeMap<(String, String), Vec<usize>> = BTreeMap::new();
    for (i, r) in rows.iter().enumerate() {
        if r.status == "rejected" && r.ack.as_ref().is_some_and(|a| a.stage == "batch_rejected") {
            rejected_batches
                .entry((r.file.clone(), r.batch.clone()))
                .or_default()
                .push(i);
        }
    }
    for ((file, batch), ix) in &rejected_batches {
        let rs: Vec<&ClaimRow> = ix.iter().map(|&i| &rows[i]).collect();
        let (since, last, oldest) = range(&rs);
        let billed: f64 = rs.iter().map(|r| r.billed).sum();
        let ack = rs[0].ack.clone().unwrap_or_default();
        let errors: Vec<String> = rs[0]
            .history
            .iter()
            .rev()
            .find(|st| st.kind == "batch_rejected")
            .map(|st| st.errors.clone())
            .unwrap_or_default();
        let mut payers: Vec<&str> = rs.iter().map(|r| r.payer.as_str()).collect();
        payers.sort();
        payers.dedup();
        let day = since.map(fmt_date).unwrap_or_else(|| "the same day".into());
        let why = if errors.is_empty() {
            String::new()
        } else {
            format!(": {}", errors_text(&errors))
        };
        let hint = if errors.iter().any(|e| e.contains("2010AA")) {
            "the billing provider's details"
        } else if errors.iter().any(|e| e.contains("2010BA")) {
            "the subscriber's details"
        } else if errors
            .iter()
            .any(|e| e.contains("2300") || e.contains("2400"))
        {
            "the claim or line it names"
        } else {
            "the segment it names"
        };
        out.push(Pattern {
            id: format!("batch-rejected-{}-{}", slug(file), slug(batch)),
            kind: "batch_rejected",
            severity: "high",
            payer_id: String::new(),
            payer: ack.by.clone(),
            title: format!(
                "{} rejected the {} sent on {day}",
                ack.by,
                plural(ix.len(), "claim", "claims")
            ),
            detail: format!(
                "Its 999 rejected batch {batch} ({file}) as a whole{why}. None of these claims reached {}, so none is on file with a payer.",
                match payers.as_slice() {
                    [one] => one.to_string(),
                    _ => format!("any of the {} payers", payers.len()),
                }
            ),
            fix: format!(
                "Correct {hint} in your billing system and send the batch again. The claims were never received, so send them as new claims (frequency 1), not corrections; their filing limits keep running until a payer accepts them."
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
        // Where the acknowledgments say the batch stopped.
        let acks: Vec<&AckBrief> = rs.iter().filter_map(|r| r.ack.as_ref()).collect();
        let payer_ok: Vec<&&AckBrief> = acks
            .iter()
            .filter(|a| a.by_payer && a.stage == "accepted")
            .collect();
        let house = acks
            .iter()
            .find(|a| !a.by_payer && matches!(a.stage, "received" | "accepted" | "batch_accepted"));
        let (stopped, fix) = if !acks_loaded {
            (
                String::new(),
                format!(
                    "Check the clearinghouse acknowledgments (999 and 277CA) for this batch. If {} never received it, resend the claims as originals with the acceptance report as proof of timely filing; if it did, call with the claim numbers.",
                    p.name
                ),
            )
        } else if payer_ok.len() == ix.len() {
            let on = payer_ok.iter().filter_map(|a| a.on).min();
            (
                format!(
                    " {} accepted them for processing{} (277CA), so they are on file with it.",
                    p.name,
                    on.map(|d| format!(" on {}", fmt_date(d)))
                        .unwrap_or_default()
                ),
                format!(
                    "Call {} with its claim numbers from the 277CA, or send a 276 status request: it accepted the claims, so ask why they haven't been decided. The 277CA is your proof of timely filing.",
                    p.name
                ),
            )
        } else if let Some(h) = house {
            (
                format!(
                    " {} accepted the batch{} and passed it on, but {} never acknowledged receiving {}.",
                    h.by,
                    h.on.map(|d| format!(" on {}", fmt_date(d)))
                        .unwrap_or_default(),
                    p.name,
                    if ix.len() == 1 { "it" } else { "them" }
                ),
                format!(
                    "Ask {} to trace the batch to {} with the trace numbers on its 277CA. If {} has no record of it, resend the claims as new claims with that 277CA as proof they were sent on time.",
                    h.by, p.name, p.name
                ),
            )
        } else if acks.is_empty() {
            (
                " No 999 or 277CA came back for it, though they did for the batches around it: it may never have reached the clearinghouse.".to_string(),
                "Check that the batch was uploaded to the clearinghouse. If it wasn't, send it again; the claims' filing limits are still running.".to_string(),
            )
        } else {
            (
                String::new(),
                format!(
                    "Check the acknowledgments of each claim below. Resend any {} has no record of, with the clearinghouse's acceptance as proof of timely filing.",
                    p.name
                ),
            )
        };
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
                "None of the {} in batch {batch} ({file}) has a remittance after {}, while {} has answered claims sent since. It {}.{stopped}",
                plural(ix.len(), "claim", "claims"),
                plural(waited as usize, "day", "days"),
                p.name,
                days_text(e)
            ),
            fix,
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
        let accepted = rs
            .iter()
            .filter(|r| {
                r.ack
                    .as_ref()
                    .is_some_and(|a| a.by_payer && a.stage == "accepted")
            })
            .count();
        let ack_note = if !acks_loaded || accepted == 0 {
            String::new()
        } else if accepted == ix.len() {
            format!(
                " {} accepted {} for processing (277CA) and hasn't decided {} since.",
                p.name,
                if ix.len() == 1 { "it" } else { "all of them" },
                if ix.len() == 1 { "it" } else { "them" }
            )
        } else {
            format!(
                " {} accepted {} of them for processing (277CA); the others were never acknowledged by it.",
                p.name,
                fmt_int(accepted as f64)
            )
        };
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
                    "{} sent {ago}, and {} {}. {}{ack_note}",
                    if ix.len() == 1 { "It was" } else { "They were" },
                    p.name,
                    days_text(e),
                    if e.slowed.is_some() {
                        "That allows for its recent slowdown."
                    } else {
                        ""
                    }
                )
                .replace(".  ", ". ")
                .trim()
                .to_string(),
                fix: if acks_loaded && accepted == ix.len() {
                    format!(
                        "Call {} with its claim numbers from the 277CA, or send a 276 status request, and ask when they'll be decided. They're on file, and the 277CA is your proof they were sent on time.",
                        p.name
                    )
                } else {
                    format!(
                        "Check each claim's status with {} (a 276 status request or its portal). Resend the ones it has no record of before the filing limit, with the clearinghouse acceptance report as proof they were sent on time.",
                        p.name
                    )
                },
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

    // Claims a clearinghouse or payer rejected, not sent again: by who
    // rejected them and why.
    let mut refused: BTreeMap<(String, String), Vec<usize>> = BTreeMap::new();
    for (i, r) in rows.iter().enumerate() {
        if r.status != "rejected" || claimed.contains(&i) {
            continue;
        }
        let Some(a) = &r.ack else { continue };
        if a.stage == "batch_rejected" {
            continue;
        }
        let key = a.codes.first().cloned().unwrap_or(a.stage.to_string());
        refused.entry((a.by.clone(), key)).or_default().push(i);
    }
    for ((by, key), ix) in refused {
        let rs: Vec<&ClaimRow> = ix.iter().map(|&i| &rows[i]).collect();
        let (since, last, oldest) = range(&rs);
        let billed: f64 = rs.iter().map(|r| r.billed).sum();
        let a = rs[0].ack.clone().unwrap_or_default();
        let mut payer_ids: Vec<&str> = rs.iter().map(|r| r.payer_id.as_str()).collect();
        payer_ids.sort();
        payer_ids.dedup();
        let (payer_id, payer) = match payer_ids.as_slice() {
            [one] => (one.to_string(), rs[0].payer.clone()),
            _ => (String::new(), by.clone()),
        };
        let n = ix.len();
        let title = if a.stage == "not_found" {
            format!("{by} has no record of {}", plural(n, "claim", "claims"))
        } else {
            format!(
                "{by} rejected {} for {}",
                plural(n, "claim", "claims"),
                reason_phrase(&key)
            )
        };
        let reason = a.text.split(". Lines:").next().unwrap_or("").to_string();
        let resent = resent_by
            .get(&(by.clone(), key.clone()))
            .map(|&(k, first)| {
                format!(
                    " {by} has rejected {} this way{}; {} {} corrected and sent again.",
                    plural(n + k, "claim", "claims"),
                    first
                        .map(|d| format!(" since {}", fmt_date(d)))
                        .unwrap_or_default(),
                    fmt_int(k as f64),
                    if k == 1 { "was" } else { "were" }
                )
            })
            .unwrap_or_default();
        out_rest_rejected.push((
            Pattern {
                id: format!("rejected-{}-{}", slug(&by), slug(&key)),
                kind: "rejected",
                severity: if n >= 5 || billed >= 1000.0 {
                    "high"
                } else {
                    "medium"
                },
                payer_id,
                payer,
                title,
                detail: format!(
                    "{} rejected on {} 277CA with status {key}, “{reason}”, and {} been sent again. A rejected claim never entered {by}'s system, so it won't be paid or denied until it is.{resent}",
                    if n == 1 { "It was" } else { "Each was" },
                    if a.by_payer { "its" } else { "a" },
                    if n == 1 { "hasn't" } else { "none has" },
                ),
                fix: reason_fix(&key, &by, a.stage),
                claims: n,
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
            },
            ix,
        ));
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
    rest.extend(out_rest_rejected);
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
        "payer,payer_id,claim,payer_claim_id,date_of_service,sent_on,status,days,expected_by,line_status,procedure_code,modifiers,units,billed,paid_as,allowed,paid,issue,acknowledgment,acknowledged_by,acknowledged_on,acknowledgment_codes\n",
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
                c.ack
                    .as_ref()
                    .map_or(String::new(), |a| a.stage.to_string()),
                field(c.ack.as_ref().map_or("", |a| a.by.as_str())),
                date(c.ack.as_ref().and_then(|a| a.on)),
                field(&c.ack.as_ref().map_or(String::new(), |a| a.codes.join(" "))),
            ];
            out.push_str(&row.join(","));
            out.push('\n');
        }
    }
    out
}
