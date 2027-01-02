//! Pre-submission check: claims about to be sent are tested against what was
//! learned from each payer's remittances, so a denial can be fixed before
//! it happens.
//!
//! A line is flagged when it matches a mined denial rule, when the payer
//! recently began denying its code, when the claim was already paid or
//! denied, or when there is nothing learned to check it against. A claim
//! already sent is checked against its 999 and 277CA acknowledgments: a
//! correction of a claim the payer rejected, a second copy of one it is
//! still deciding, a resend of a rejection. A line served longer ago than
//! the payer's filing limit is denied for timely filing. Each line
//! is valued at the payer's recent allowed amount, so the dollars at risk
//! are what the practice would actually lose.

use crate::claims::{self, ClaimIn, LineIn};
use crate::codes;
use crate::detect::{Drift, fmt_date, fmt_int, fmt_money};
use crate::fix::Op;
use crate::model::{Dataset, display_name};
use crate::report::Report;
use crate::rules::{Cond, Facts, Rule, norm_mod};
use crate::stats::{median, quantile};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};

/// Paid lines per payer and code used for the current price.
const PRICE_LINES: usize = 30;
/// Paid lines needed before "more units than ever paid" is said.
const UNITS_HISTORY: usize = 20;
/// Days before the filing limit when a line is worth a look: time for a
/// rejection to come back and be corrected.
const FILING_SOON: i64 = 14;

/// Timely filing: days from the date of service to get a claim to the
/// payer, for every payer unless one has its own. The same settings as the
/// worklist's, so the dashboard can send its own.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Filing {
    #[serde(default = "default_filing_days")]
    pub filing_days: u32,
    #[serde(default)]
    pub payer_filing: BTreeMap<String, u32>,
}

fn default_filing_days() -> u32 {
    90
}

impl Default for Filing {
    fn default() -> Self {
        Filing {
            filing_days: default_filing_days(),
            payer_filing: BTreeMap::new(),
        }
    }
}

impl From<&crate::workstate::Settings> for Filing {
    fn from(s: &crate::workstate::Settings) -> Self {
        Filing {
            filing_days: s.filing_days,
            payer_filing: s.payer_filing.clone(),
        }
    }
}

impl Filing {
    /// A payer's limit in days, and whether it is the payer's own.
    pub fn days(&self, payer_key: &str) -> (u32, bool) {
        let key = payer_key.trim().to_uppercase();
        match self
            .payer_filing
            .iter()
            .find(|(k, _)| k.trim().to_uppercase() == key)
        {
            Some((_, &d)) if d > 0 => (d, true),
            _ => (self.filing_days.max(1), false),
        }
    }
}

/// What the filing check needs to know about one claim.
struct FilingCtx {
    days: u32,
    own: bool,
    /// When the claim was first sent, if it was.
    first_sent: Option<NaiveDate>,
}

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

/// A claim sent and not settled, from matching the claims sent with their
/// acknowledgments and remittances: waiting, overdue or rejected.
struct Sent {
    /// The claims-sent row, for a link.
    key: String,
    /// `waiting`, `overdue` or `rejected`; or how it was answered, when a
    /// correction sent after the answer was rejected.
    status: &'static str,
    /// A correction sent after the claim was answered was rejected.
    correction_rejected: bool,
    sent_on: Option<NaiveDate>,
    /// When its first submission was sent.
    first_sent: Option<NaiveDate>,
    expected_by: Option<NaiveDate>,
    days: i64,
    payer_claim_id: String,
    ack: Option<crate::matching::AckBrief>,
    services: Vec<(String, Option<NaiveDate>)>,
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
    /// Claims sent and not settled, by payer ID (upper case) and claim number.
    sent: HashMap<(String, String), Sent>,
    /// Whether any 999s or 277CAs were loaded.
    acks: bool,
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

        // Claims sent that aren't settled, with their acknowledgments.
        let mut sent: HashMap<(String, String), Sent> = HashMap::new();
        for r in &rep.matching.claims {
            let correction_rejected = r.issues.contains(&"rejected") && r.status != "rejected";
            if !matches!(r.status, "waiting" | "overdue" | "rejected") && !correction_rejected {
                continue;
            }
            sent.insert(
                (r.payer_id.trim().to_uppercase(), r.id.clone()),
                Sent {
                    key: r.key.clone(),
                    status: r.status,
                    correction_rejected,
                    sent_on: r.sent_on,
                    first_sent: r
                        .history
                        .iter()
                        .find(|h| h.kind == "sent")
                        .and_then(|h| h.on)
                        .or(r.sent_on),
                    expected_by: r.expected_by,
                    days: r.days,
                    payer_claim_id: r.payer_claim_id.clone(),
                    ack: r.ack.clone(),
                    services: r.lines.iter().map(|l| (l.code.clone(), l.dos)).collect(),
                },
            );
        }

        Learned {
            source: ds.source.clone(),
            synthetic: ds.synthetic,
            data_end,
            files: ds.files.len(),
            payers,
            codes,
            history,
            sent,
            acks: !ds.acks.is_empty() || !ds.batch_acks.is_empty(),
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
    /// units, missing_dos, fee, slow, filing; from the acknowledgments:
    /// replaces_rejected, was_rejected, in_process, unacknowledged, payer_ref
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
    /// The claim sent it is about, on the Claims sent page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sent: Option<String>,
    /// The same finding on different claims shares a key.
    pub key: String,
    /// Corrections that can be made in the file, the first the usual one.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub fixes: Vec<FixOption>,
}

/// A correction to make in the file of claims, as [`crate::fix::apply`]
/// takes it.
#[derive(Debug, Clone, Serialize)]
pub struct FixOption {
    pub label: String,
    pub ops: Vec<Op>,
    /// Paperwork that can be made on every claim at once: the frequency
    /// code, the payer claim number, holding back a duplicate. Coding
    /// changes, and claims held for a reason someone has to weigh, are
    /// chosen claim by claim.
    pub routine: bool,
    /// The value to ask for before it can be made, as a field label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ask: Option<String>,
}

impl FixOption {
    fn new(label: String, ops: Vec<Op>, routine: bool) -> FixOption {
        FixOption {
            label,
            ops,
            routine,
            ask: None,
        }
    }

    fn hold(label: &str, routine: bool) -> FixOption {
        FixOption::new(label.into(), vec![Op::Hold], routine)
    }

    fn new_claim(routine: bool) -> FixOption {
        FixOption::new(
            "Send as a new claim (frequency code 1)".into(),
            vec![Op::Frequency { code: "1".into() }],
            routine,
        )
    }

    fn replacement(icn: &str, routine: bool) -> FixOption {
        FixOption::new(
            format!("Send as a replacement of {icn} (frequency code 7)"),
            vec![
                Op::Frequency { code: "7".into() },
                Op::PayerRef { value: icn.into() },
            ],
            routine,
        )
    }

    fn prior_auth(code: &str) -> FixOption {
        FixOption {
            label: "Add the prior authorization number".into(),
            ops: vec![Op::PriorAuth {
                value: String::new(),
            }],
            routine: false,
            ask: Some(format!("Prior authorization number for {code}")),
        }
    }

    /// Leave a line off, or the claim out when it is the only line.
    fn line_off(c: &ClaimIn, li: usize) -> FixOption {
        if c.lines.len() <= 1 {
            FixOption::hold("Leave the claim out of the batch", false)
        } else {
            FixOption::new(
                format!("Leave {} off the claim", c.lines[li].code),
                vec![Op::RemoveLine { line: li }],
                false,
            )
        }
    }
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
    /// Its place among the claims read from its file, which fixes name.
    pub seq: usize,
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
    /// Claims sent and not settled (waiting, overdue or rejected) that a
    /// claim checked can be found among.
    pub open_sent: usize,
    /// Whether 999s or 277CAs were loaded.
    pub acks: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct CheckReport {
    pub as_of: NaiveDate,
    /// `today`, or `data_end` for the demo, which is dated from the end of
    /// its data so it reads the same any day.
    pub dated_from: &'static str,
    pub learned: LearnedFrom,
    /// The filing limits the claims were checked against.
    pub filing: Filing,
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
        self.check_with(files, today, &Filing::default())
    }

    /// Check, with the practice's filing limits.
    pub fn check_with(
        &self,
        files: &[(&str, &str)],
        today: NaiveDate,
        filing: &Filing,
    ) -> CheckReport {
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
                    for (seq, c) in batch.claims.iter().enumerate() {
                        let mut cc = self.check_claim(c, name, as_of, filing);
                        cc.seq = seq;
                        claims_out.push(cc);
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
            filing: filing.clone(),
            learned: LearnedFrom {
                source: self.source.clone(),
                files: self.files,
                payers: self.payers.len(),
                rules: self.rules(),
                changes: self.changes(),
                open_sent: self.sent.len(),
                acks: self.acks,
            },
            files: out_files,
            claims: claims_out,
            summary,
        }
    }

    fn check_claim(
        &self,
        c: &ClaimIn,
        file: &str,
        as_of: NaiveDate,
        filing: &Filing,
    ) -> ClaimCheck {
        let pi = self.resolve(c);
        let filing_ctx = self.filing_ctx(c, pi, filing);
        let payer_name = match pi {
            Some(p) => self.payers[p].name.clone(),
            None if !c.payer_name.trim().is_empty() => display_name(&c.payer_name),
            None => c.payer_id.clone(),
        };
        let mut claim_findings: Vec<Finding> = Vec::new();
        let lines: Vec<LineCheck> = c
            .lines
            .iter()
            .enumerate()
            .map(|(li, l)| self.check_line(c, li, l, pi, &payer_name, as_of, filing_ctx.as_ref()))
            .collect();

        match pi {
            None => {
                claim_findings.push(Finding {
 fixes: Vec::new(),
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
                sent: None,
                key: format!("unknown_payer:{}", normalize_name(&payer_name)),
            });
                // A payer sent claims but no remittances yet.
                claim_findings.extend(self.prior_sent(c, &c.payer_id, &payer_name, false, None));
            }
            Some(p) => {
                // An already-paid claim risks no payment, only a duplicate
                // denial, so it adds nothing to the dollars at risk.
                let decided = self.prior_decision(c, p, &payer_name);
                let was_decided = decided.is_some();
                if let Some(f) = decided {
                    claim_findings.push(f);
                }
                claim_findings.extend(self.prior_sent(
                    c,
                    &self.payers[p].key,
                    &payer_name,
                    was_decided,
                    Some(p),
                ));
                let key = &self.payers[p].key;
                for d in self
                    .drifts
                    .iter()
                    .filter(|d| d.kind == "slowdown" && is_active_worse(d) && &d.payer_id == key)
                {
                    claim_findings.push(Finding {
                        fixes: Vec::new(),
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
                        sent: None,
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
            seq: 0,
            findings: claim_findings,
            lines,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn check_line(
        &self,
        c: &ClaimIn,
        li: usize,
        l: &LineIn,
        pi: Option<usize>,
        payer_name: &str,
        as_of: NaiveDate,
        filing: Option<&FilingCtx>,
    ) -> LineCheck {
        let mut findings = Vec::new();
        if let (Some(fc), Some(dos)) = (filing, l.dos)
            && let Some(mut f) = filing_finding(fc, dos, as_of, payer_name)
        {
            if f.key == "filing_past" {
                f.fixes = vec![FixOption::hold("Leave the claim out of the batch", false)];
            }
            findings.push(f);
        }
        // A prior authorization number on the line, or on the claim.
        let auth = if l.prior_auth.trim().is_empty() {
            c.prior_auth.trim()
        } else {
            l.prior_auth.trim()
        };
        let expected = pi.and_then(|p| self.expected(p, l, as_of)).map(round2);
        if l.dos.is_none() {
            findings.push(Finding {
                fixes: Vec::new(),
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
                sent: None,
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
                if r.category == "auth" && !auth.is_empty() {
                    findings.push(auth_on_claim(
                        auth,
                        &l.code,
                        payer_name,
                        &r.carc,
                        r.rate,
                        Some(r.id.clone()),
                        r.drift.clone(),
                    ));
                    continue;
                }
                let mut f = rule_finding(r);
                f.fixes = rule_fixes(r, c, l, li);
                findings.push(f);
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
                let carc = d.carc.clone().unwrap_or_default();
                let category = carc
                    .split_once('-')
                    .and_then(|(g, r)| codes::denial_category(g, r))
                    .map_or("other", |k| k.id);
                if category == "auth" && !auth.is_empty() {
                    findings.push(auth_on_claim(
                        auth,
                        &l.code,
                        payer_name,
                        &carc,
                        d.after.value,
                        None,
                        Some(d.id.clone()),
                    ));
                    continue;
                }
                let mut f = change_finding(d, &l.code, payer_name);
                match category {
                    "auth" => f.fixes = vec![FixOption::prior_auth(&l.code)],
                    "noncovered" => f.fixes = vec![FixOption::line_off(c, li)],
                    _ => {}
                }
                findings.push(f);
            }
            for d in self.drifts.iter().filter(|d| {
                d.kind == "payment_cut"
                    && is_active_worse(d)
                    && d.payer_id == payer.key
                    && d.code.as_deref() == Some(l.code.as_str())
            }) {
                findings.push(Finding {
                    fixes: Vec::new(),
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
                    sent: None,
                    key: format!("drift:{}", d.id),
                });
            }
            match self.codes.get(&(p, l.code.clone())) {
                None => findings.push(Finding {
 fixes: Vec::new(),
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
                    sent: None,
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
 fixes: Vec::new(),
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
                        sent: None,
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

    /// The filing limit a claim is held to, or none when the payer already
    /// has it on file: decided, or accepted on a 277CA. Its first
    /// submission was in time then, and a correction has its own limit.
    fn filing_ctx(&self, c: &ClaimIn, pi: Option<usize>, filing: &Filing) -> Option<FilingCtx> {
        let key = pi.map_or(c.payer_id.as_str(), |p| self.payers[p].key.as_str());
        let same = |code: &str, dos: Option<NaiveDate>| {
            c.lines
                .iter()
                .any(|l| l.code == code && (l.dos.is_none() || dos.is_none() || l.dos == dos))
        };
        let decided = pi
            .and_then(|p| self.history.get(&(p, c.id.clone())))
            .is_some_and(|priors| {
                priors
                    .iter()
                    .any(|pr| pr.lines.iter().any(|pl| same(&pl.code, pl.dos)))
            });
        let sent = self
            .sent
            .get(&(key.trim().to_uppercase(), c.id.clone()))
            .filter(|st| {
                st.services.is_empty() || st.services.iter().any(|(code, dos)| same(code, *dos))
            });
        let accepted = sent.is_some_and(|st| {
            st.status != "rejected"
                && st
                    .ack
                    .as_ref()
                    .is_some_and(|a| a.by_payer && a.stage == "accepted")
        });
        if decided || accepted {
            return None;
        }
        let (days, own) = filing.days(key);
        Some(FilingCtx {
            days,
            own,
            first_sent: sent.and_then(|st| st.first_sent),
        })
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
        let icn_id = last.payer_claim_id.trim();
        let icn = if icn_id.is_empty() {
            String::new()
        } else {
            format!(" {icn_id}")
        };
        let base = |kind, severity, title: String, detail: String, action: String| Finding {
            fixes: Vec::new(),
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
            sent: None,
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
            f.fixes = vec![FixOption::hold("Leave it out of the batch", true)];
            if !icn_id.is_empty() {
                f.fixes.push(FixOption::replacement(icn_id, false));
            }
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
        if !icn_id.is_empty() {
            f.fixes = vec![FixOption::replacement(icn_id, true)];
        }
        Some(f)
    }

    /// What the acknowledgments of a claim already sent say about sending
    /// it again: a claim rejected was never on file, so it goes as a new
    /// claim, not a correction; a claim still being decided shouldn't be
    /// sent twice; a correction needs the payer's own claim number.
    fn prior_sent(
        &self,
        c: &ClaimIn,
        payer_key: &str,
        payer: &str,
        decided: bool,
        pi: Option<usize>,
    ) -> Vec<Finding> {
        let mut out = Vec::new();
        let Some(st) = self
            .sent
            .get(&(payer_key.trim().to_uppercase(), c.id.clone()))
        else {
            return out;
        };
        // The same services, as for decisions: claim numbers reused across
        // visits are different claims.
        let same = st.services.is_empty()
            || c.lines.iter().any(|l| {
                st.services.iter().any(|(code, dos)| {
                    *code == l.code && (l.dos.is_none() || dos.is_none() || l.dos == *dos)
                })
            });
        if !same {
            return out;
        }
        let finding = |kind: &'static str,
                       severity: &'static str,
                       title: String,
                       detail: String,
                       action: String| Finding {
            fixes: Vec::new(),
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
            sent: Some(st.key.clone()),
            key: kind.to_string(),
        };
        let void = c.frequency == "8";
        let replacing = c.is_replacement();
        let ack = st.ack.as_ref();
        let on =
            |d: Option<NaiveDate>| d.map(fmt_date).unwrap_or_else(|| "a date not given".into());
        let sent_on = on(st.sent_on);

        // Rejected: by its batch's 999, or by a 277CA.
        let rejected = st.status == "rejected" || st.correction_rejected;
        if rejected && let Some(a) = ack {
            let batch = a.stage == "batch_rejected";
            let key = a.codes.first().cloned().unwrap_or_default();
            let by = if a.by.is_empty() {
                payer
            } else {
                a.by.as_str()
            };
            let said = if batch {
                let errors = a
                    .text
                    .strip_prefix("999 rejected")
                    .unwrap_or(&a.text)
                    .trim_start_matches(": ")
                    .trim_end_matches('.');
                format!(
                    "{by}'s 999 rejected its whole batch on {}{}",
                    on(a.on),
                    if errors.is_empty() {
                        String::new()
                    } else {
                        format!(": {errors}")
                    }
                )
            } else if key.is_empty() {
                format!(
                    "{by} rejected it on {}: {}",
                    on(a.on),
                    lower_first(a.text.trim_end_matches('.'))
                )
            } else {
                format!(
                    "{by} rejected it on {} for {} (277CA status {key})",
                    on(a.on),
                    crate::matching::reason_phrase(&key)
                )
            };
            let fix = if batch {
                "Fix what the 999 names in your billing system, and send it in a new batch."
                    .to_string()
            } else {
                crate::matching::fix_one(&key, payer)
            };
            let why = if batch {
                "with its batch".to_string()
            } else if key.is_empty() {
                String::new()
            } else {
                format!("for {}", crate::matching::reason_phrase(&key))
            };
            if st.correction_rejected {
                // The claim is on file; only its last correction was turned
                // away.
                if replacing {
                    out.push(finding(
                        "was_rejected",
                        "note",
                        format!("Its last correction was rejected on {} {why}", on(a.on)).trim_end().to_string(),
                        format!(
                            "{said}. Correct that before sending this {}, or it is rejected the same way.",
                            if void { "void" } else { "replacement" }
                        ),
                        fix,
                    ));
                }
            } else if replacing {
                let (what, verb) = if void {
                    ("void (frequency code 8)", "void")
                } else {
                    ("replacement (frequency code 7)", "replace")
                };
                let mut f = finding(
                    "replaces_rejected",
                    "fix",
                    format!("Nothing on file to {verb}"),
                    format!(
                        "{said}. A rejected claim never entered {payer}'s system, so a {what} has nothing to {verb} and is rejected too."
                    ),
                    if void {
                        format!("Don't send the void: {payer} has nothing on file to cancel.")
                    } else {
                        format!(
                            "{fix} Then send it as a new claim (frequency code 1), without a payer claim number."
                        )
                    },
                );
                f.fixes = vec![if void {
                    FixOption::hold("Leave the void out of the batch", true)
                } else {
                    FixOption::new_claim(true)
                }];
                out.push(f);
                return out;
            } else {
                out.push(finding(
                    "was_rejected",
                    "note",
                    format!("Rejected on {} {why}", on(a.on)).trim_end().to_string(),
                    format!(
                        "{said}. Sending it again as a new claim is right, but it is rejected the same way unless that was corrected."
                    ),
                    fix,
                ));
            }
        }

        // Still being decided.
        if !rejected && matches!(st.status, "waiting" | "overdue") {
            let overdue = st.status == "overdue";
            let payer_ack = ack.filter(|a| a.by_payer && a.stage == "accepted");
            let icn = payer_ack
                .map(|a| a.payer_claim_id.as_str())
                .filter(|s| !s.is_empty())
                .unwrap_or(st.payer_claim_id.as_str());
            let icn_text = if icn.is_empty() {
                String::new()
            } else {
                format!(" (payer claim number {icn})")
            };
            match (payer_ack, replacing) {
                (Some(a), false) => {
                    let mut f = finding(
                        "in_process",
                        "fix",
                        format!("Already accepted by {payer} on {}", on(a.on)),
                        format!(
                            "{payer} accepted claim {}{icn_text} for processing on {} and hasn't decided it yet. A second original claim for the same services is rejected or denied as a duplicate (CO-18).",
                            c.id,
                            on(a.on)
                        ),
                        if overdue {
                            format!(
                                "Don't resend it. It's been {} days without a decision, longer than {payer} usually takes: ask {payer} for its status (a 276 status request, or a call) instead.",
                                st.days
                            )
                        } else {
                            format!(
                                "Don't resend it.{} If something changed, send a replacement (frequency code 7) with the payer's claim number{}.",
                                st.expected_by
                                    .map(|d| format!(" Its decision is due by {}.", fmt_date(d)))
                                    .unwrap_or_default(),
                                if icn.is_empty() { String::new() } else { format!(" {icn}") }
                            )
                        },
                    );
                    f.carc = Some("CO-18".into());
                    f.fixes = vec![FixOption::hold("Leave it out of the batch", true)];
                    out.push(f);
                }
                (Some(a), true) if !decided => out.push(finding(
                    "replaces",
                    "info",
                    format!("{} the claim {payer} accepted on {}", if void { "Voids" } else { "Replaces" }, on(a.on)),
                    format!(
                        "{payer} accepted claim {}{icn_text} on {} and hasn't decided it yet, so there is a claim on file to {}.",
                        c.id,
                        on(a.on),
                        if void { "void" } else { "replace" }
                    ),
                    String::new(),
                )),
                (Some(_), true) => {}
                (None, false) if overdue => {
                    let (title, detail) = match ack {
                        Some(a) if self.acks => (
                            format!("{payer} never acknowledged it"),
                            format!(
                                "Claim {} was sent on {sent_on}, and the last word on it was {}'s on {}: {}. {payer} never acknowledged or answered it in {} days, so sending it again is right.",
                                c.id,
                                a.by,
                                on(a.on),
                                lower_first(a.text.trim_end_matches('.')),
                                st.days
                            ),
                        ),
                        _ if self.acks => (
                            format!("{payer} never acknowledged it"),
                            format!(
                                "Claim {} was sent on {sent_on}, and no 999 or 277CA came back for it. {payer} hasn't answered it in {} days, so sending it again is right.",
                                c.id, st.days
                            ),
                        ),
                        _ => (
                            format!("Unanswered for {} days", st.days),
                            format!(
                                "Claim {} was sent on {sent_on} and {payer} hasn't answered it, later than it usually takes. Sending it again is right if {payer} has no record of it.",
                                c.id
                            ),
                        ),
                    };
                    out.push(finding("unacknowledged", "info", title, detail, String::new()));
                }
                (None, false) => {
                    let mut f = finding(
                        "in_process",
                        "risk",
                        format!("Sent on {sent_on}, not answered yet"),
                        format!(
                            "Claim {} went to {payer} on {sent_on}{} and is still on time. A second original claim for the same services can be rejected or denied as a duplicate (CO-18).",
                            c.id,
                            st.expected_by
                                .map(|d| format!(", with a decision due by {}", fmt_date(d)))
                                .unwrap_or_default()
                        ),
                        "Don't resend it yet. If something changed, wait for the decision, then send a replacement (frequency code 7).".to_string(),
                    );
                    f.carc = Some("CO-18".into());
                    f.key = "in_process_waiting".into();
                    f.fixes = vec![FixOption::hold("Leave it out of the batch", true)];
                    out.push(f);
                }
                (None, true) if !decided && self.acks => out.push(Finding {
                    fixes: vec![if overdue {
                        FixOption::new_claim(false)
                    } else {
                        FixOption::hold("Hold it until the payer accepts the claim", false)
                    }],
                    key: "replaces_unconfirmed".into(),
                    ..finding(
                    "replaces_rejected",
                    "risk",
                    format!("Nothing confirmed on file to {}", if void { "void" } else { "replace" }),
                    format!(
                        "Claim {} was sent on {sent_on}, and {payer} hasn't acknowledged it yet{}. Until it accepts the claim, it has nothing to {} and rejects this {}.",
                        c.id,
                        ack.map(|a| format!(" (the last word was {}'s on {}: {})", a.by, on(a.on), lower_first(a.text.trim_end_matches('.'))))
                            .unwrap_or_default(),
                        if void { "void" } else { "replace" },
                        if void { "void" } else { "replacement" }
                    ),
                    if overdue {
                        format!("Ask {payer} whether it has the claim. If it has no record, send it as a new claim (frequency code 1).")
                    } else {
                        format!("Wait for {payer}'s 277CA accepting the claim, and use the payer claim number it gives.")
                    },
                )}),
                (None, true) => {}
            }
        }

        // A correction must name the claim on file by the payer's number.
        if replacing && !out.iter().any(|f| f.kind == "replaces_rejected") {
            let mut known: Vec<(Option<NaiveDate>, String)> = Vec::new();
            if let Some(a) = ack.filter(|a| !a.payer_claim_id.is_empty()) {
                known.push((a.on, a.payer_claim_id.clone()));
            }
            if !st.payer_claim_id.is_empty() {
                known.push((st.sent_on, st.payer_claim_id.clone()));
            }
            if let Some(p) = pi
                && let Some(priors) = self.history.get(&(p, c.id.clone()))
            {
                for pr in priors.iter().filter(|pr| !pr.payer_claim_id.is_empty()) {
                    known.push((Some(pr.remit), pr.payer_claim_id.clone()));
                }
            }
            known.sort();
            let norm = |s: &str| s.trim().to_uppercase();
            if let Some((_, latest)) = known.last().cloned() {
                let given = norm(&c.original_ref);
                if given.is_empty() {
                    let mut f = finding(
                        "payer_ref",
                        "risk",
                        "No payer claim number".into(),
                        format!(
                            "A {} needs {payer}'s claim number to find the claim it {}, and this one has none.",
                            if void { "void" } else { "replacement" },
                            if void { "cancels" } else { "replaces" }
                        ),
                        format!("Add {payer}'s claim number {latest} (REF*F8)."),
                    );
                    f.fixes = vec![FixOption::new(
                        format!("Add payer claim number {latest}"),
                        vec![Op::PayerRef {
                            value: latest.clone(),
                        }],
                        true,
                    )];
                    out.push(f);
                } else if !known.iter().any(|(_, k)| norm(k) == given) {
                    let mut f = finding(
                        "payer_ref",
                        "fix",
                        "Payer claim number doesn't match".into(),
                        format!(
                            "It refers to {payer} claim number {}, but {payer} numbered claim {} {latest}. A {} that names no claim on file is rejected.",
                            c.original_ref.trim(),
                            c.id,
                            if void { "void" } else { "replacement" }
                        ),
                        format!("Use {latest} as the payer claim number (REF*F8)."),
                    );
                    f.key = "payer_ref_mismatch".into();
                    f.fixes = vec![FixOption::new(
                        format!("Use payer claim number {latest}"),
                        vec![Op::PayerRef {
                            value: latest.clone(),
                        }],
                        true,
                    )];
                    out.push(f);
                }
            }
        }
        out
    }
}

/// A line past its filing limit, or close to it.
fn filing_finding(
    fc: &FilingCtx,
    dos: NaiveDate,
    as_of: NaiveDate,
    payer: &str,
) -> Option<Finding> {
    let deadline = dos + chrono::Duration::days(fc.days as i64);
    let left = (deadline - as_of).num_days();
    if left > FILING_SOON {
        return None;
    }
    let limit = if fc.own {
        format!(
            "{} days from the date of service, as set for {payer}",
            fc.days
        )
    } else {
        format!(
            "{} days from the date of service, as set for every payer",
            fc.days
        )
    };
    let base = |severity, title: String, detail: String, action: String, key: &str| Finding {
        fixes: Vec::new(),
        kind: "filing",
        severity,
        title,
        detail,
        action,
        rate: None,
        carc: None,
        rule: None,
        drift: None,
        worklist: None,
        sent: None,
        key: key.into(),
    };
    let days = |n: i64| {
        if n == 1 {
            "1 day".to_string()
        } else {
            format!("{n} days")
        }
    };
    if left < 0 {
        let action = match fc.first_sent {
            Some(s) if s <= deadline => format!(
                "It was first sent on {}, in time: send it with proof of timely filing, such as the clearinghouse's acceptance report for that submission, and ask {payer} to accept it.",
                fmt_date(s)
            ),
            _ => format!(
                "Check the limit in your contract with {payer} first; if it's longer, change it under Filing limits. Otherwise send it only with proof that it reached {payer} in time, or it can't be paid."
            ),
        };
        let mut f = base(
            "fix",
            format!("Past the filing limit by {}", days(-left)),
            format!(
                "Served on {}, so the filing limit ({limit}) ran out on {}. A claim received after it is denied with CO-29 (time limit for filing has expired), and the patient usually can't be billed instead.",
                fmt_date(dos),
                fmt_date(deadline)
            ),
            action,
            "filing_past",
        );
        f.rate = Some(1.0);
        f.carc = Some("CO-29".into());
        return Some(f);
    }
    Some(base(
        "note",
        if left == 0 {
            "Last day to file".into()
        } else {
            format!("{} left to file", days(left))
        },
        format!(
            "Served on {}: the filing limit ({limit}) runs out on {}. If the claim is rejected, its correction has to reach {payer} by then too.",
            fmt_date(dos),
            fmt_date(deadline)
        ),
        "Send it today and watch for its 277CA. Correct and resend a rejection the same day."
            .into(),
        "filing_soon",
    ))
}

/// "Rejected for invalid information" in the middle of a sentence. Codes
/// and names in capitals keep them.
fn lower_first(s: &str) -> String {
    let mut it = s.chars();
    match (it.next(), it.next()) {
        (Some(a), Some(b)) if a.is_uppercase() && !b.is_uppercase() => {
            a.to_lowercase().chain(s.chars().skip(1)).collect()
        }
        _ => s.to_string(),
    }
}

fn fmt_money_cents(v: f64) -> String {
    crate::detect::fmt_money_cents(v)
}

/// What can be changed on a line a rule says is denied: the modifier it
/// lacks, the units it allows, an authorization, or the line left off.
fn rule_fixes(r: &Rule, c: &ClaimIn, l: &LineIn, li: usize) -> Vec<FixOption> {
    let mut out = Vec::new();
    let mut lacks = false;
    for cond in &r.conds {
        match cond {
            Cond::Lacks(m) => {
                lacks = true;
                if l.mods.len() < 4 {
                    out.push(FixOption::new(
                        format!("Add modifier {m} to {}", l.code),
                        vec![Op::AddModifier {
                            line: li,
                            modifier: m.clone(),
                        }],
                        false,
                    ));
                }
            }
            Cond::Units(n) if *n > 1 => out.push(FixOption::new(
                format!("Bill {} units of {}", n - 1, l.code),
                vec![Op::SetUnits {
                    line: li,
                    units: f64::from(n - 1),
                }],
                false,
            )),
            _ => {}
        }
    }
    if r.category == "auth" {
        out.push(FixOption::prior_auth(&l.code));
    }
    let with = r.conds.iter().any(|c| matches!(c, Cond::With(_)));
    if r.category == "noncovered" || (lacks && with) {
        out.push(FixOption::line_off(c, li));
    }
    out
}

/// A line a payer denies without an authorization, sent with one.
fn auth_on_claim(
    auth: &str,
    code: &str,
    payer: &str,
    carc: &str,
    rate: f64,
    rule: Option<String>,
    drift: Option<String>,
) -> Finding {
    Finding {
        kind: "prior_auth",
        severity: "info",
        title: format!("Prior authorization {auth} is on the claim"),
        detail: format!(
            "{payer} denies {} of {code} lines like this with {carc} when the authorization is missing. This one has it: make sure it covers {code} on this date of service.",
            pct(rate)
        ),
        action: String::new(),
        rate: None,
        carc: None,
        rule,
        drift,
        worklist: None,
        sent: None,
        key: "prior_auth_on_claim".into(),
        fixes: Vec::new(),
    }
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
        fixes: Vec::new(),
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
        sent: None,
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
        fixes: Vec::new(),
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
        sent: None,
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
                    action: group_action(f),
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
    match f.key.as_str() {
        "duplicate" => "Already paid: sending again would be a duplicate".into(),
        "resubmit" => "Denied before: send the correction as a replacement".into(),
        "missing_dos" => "No date of service".into(),
        "replaces_rejected" => "Correcting a rejected claim: nothing on file to correct".into(),
        "replaces_unconfirmed" => "Correcting a claim the payer hasn't accepted yet".into(),
        "was_rejected" => "Rejected before: check the cause was corrected".into(),
        "in_process" => "Still being decided: sending again would be a duplicate".into(),
        "in_process_waiting" => "Sent and not answered yet: too soon to resend".into(),
        "payer_ref" => "Correction without the payer's claim number".into(),
        "payer_ref_mismatch" => "Payer claim number doesn't match the claim on file".into(),
        "filing_past" => "Past the filing limit: denied for timely filing (CO-29)".into(),
        "filing_soon" => "Close to the filing limit: send today".into(),
        _ => f.title.clone(),
    }
}

/// What to do about a group of findings, when each claim's own action
/// names its dates and numbers.
fn group_action(f: &Finding) -> String {
    match f.key.as_str() {
        "replaces_rejected" => "Send each as a new claim (frequency code 1), once what was rejected is corrected.".into(),
        "replaces_unconfirmed" => "Wait for the payer's 277CA accepting each claim, and use the payer claim number it gives.".into(),
        "was_rejected" => "Correct what the 999 or 277CA named before sending each again.".into(),
        "in_process" => "Don't resend them. Ask the payer for the status of any that are overdue.".into(),
        "in_process_waiting" => "Wait for the decisions. If something changed, send a replacement afterwards.".into(),
        "payer_ref" => "Add the payer's claim number (REF*F8) to each correction.".into(),
        "payer_ref_mismatch" => "Use the payer's claim number for the claim on file (REF*F8).".into(),
        "filing_past" => "Send each only with proof of timely filing, after checking the limit in the payer's contract.".into(),
        "filing_soon" => "Send them today and correct any rejection the same day.".into(),
        _ => f.action.clone(),
    }
}
