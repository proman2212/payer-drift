//! Underpayments: service lines a payer allowed less for than it should.
//!
//! Each paid line is compared with the contracted rate for its code and date
//! of service (the lesser of the rate and the billed charge, as payers
//! allow). Where no contract rate is loaded, a line can still be compared
//! with the payer's own usual rate for the code when that rate is steady,
//! with the payer's earlier rate standing in after a detected fee cut.
//!
//! Short lines are then explained and grouped into patterns a billing team
//! can take to the payer: a rate change it never loaded, a code it pays at
//! the wrong rate, units it didn't pay for, reductions to check.

use crate::codes;
use crate::contract::{self, Index, Miss};
use crate::detect::{Drift, fmt_date, fmt_int, fmt_money};
use crate::model::{Dataset, Line, line_anchor};
use crate::stats;
use chrono::{Duration, NaiveDate};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// A line is short when it is at least this many dollars short...
const MIN_SHORT: f64 = 1.0;
/// ...and this share of what was expected, against a contract rate...
const CONTRACT_SHARE: f64 = 0.01;
/// ...or this share, against the payer's usual rate.
const USUAL_SHARE: f64 = 0.05;
/// Usual rates need this many paid lines...
const MIN_USUAL_LINES: usize = 20;
/// ...this share of them within 1% of the rate...
const STABLE_SHARE: f64 = 0.6;
/// Lines paid at the same wrong rate that make their own pattern.
const PATTERN_MIN: usize = 5;
/// A pattern with a line paid this recently is still happening.
const ACTIVE_DAYS: i64 = 45;
/// Claims listed in full; the rest count in the totals.
const MAX_CLAIMS: usize = 2000;

#[derive(Debug, Serialize, Default)]
pub struct Underpaid {
    pub as_of: Option<NaiveDate>,
    /// `contract` (every compared line against the contract), `mixed`,
    /// `usual` (no contract loaded) or `none` (nothing to compare).
    pub basis: &'static str,
    pub summary: Summary,
    pub patterns: Vec<Pattern>,
    pub claims: Vec<ClaimRow>,
    pub coverage: Coverage,
}

#[derive(Debug, Serialize, Default)]
pub struct Summary {
    /// Allowed amounts short of the contract or usual rate.
    pub owed: f64,
    pub lines: usize,
    pub claims: usize,
    pub payers: usize,
    /// Owed per month by the patterns still happening, from the last 90 days.
    pub monthly: f64,
    pub active_patterns: usize,
    /// Paid lines compared, and their allowed amounts.
    pub compared_lines: usize,
    pub compared_allowed: f64,
    pub contract_lines: usize,
    pub usual_lines: usize,
    /// Paid lines that couldn't be compared, and their allowed amounts.
    pub not_compared_lines: usize,
    pub not_compared_allowed: f64,
    /// Lines allowed above the contract rate: often a contract out of date.
    pub above_lines: usize,
    pub above_amount: f64,
    /// Claims listed (at most `MAX_CLAIMS`, most owed first).
    pub claims_listed: usize,
}

#[derive(Debug, Serialize, Clone)]
pub struct Pattern {
    pub id: String,
    pub payer_id: String,
    pub payer: String,
    /// `rate` (a code paid at one wrong rate), `old_rate` (a contract change
    /// not loaded), `units` (fewer units paid than billed), `reduction`
    /// (a multiple-procedure reduction), `fee_cut` (below the payer's earlier
    /// rate, with no contract) or `other`.
    pub cause: &'static str,
    /// `contract` or `usual`.
    pub basis: &'static str,
    pub title: String,
    pub detail: String,
    pub action: String,
    pub codes: Vec<String>,
    pub lines: usize,
    pub claims: usize,
    pub owed: f64,
    pub monthly: f64,
    pub first_dos: Option<NaiveDate>,
    pub last_dos: Option<NaiveDate>,
    pub last_remit: NaiveDate,
    pub active: bool,
    /// The fee-schedule drift behind it, if one was detected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drift: Option<String>,
    /// For one-code patterns: the expected and the paid rate per unit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_rate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paid_rate: Option<f64>,
    /// When it started: the contract change, the cut, or the first line.
    pub since: Option<NaiveDate>,
}

#[derive(Debug, Serialize, Clone)]
pub struct ClaimRow {
    /// The worklist's key for the same remittance claim: payer ID, claim
    /// number and remittance date joined by `|`.
    #[serde(skip)]
    pub key: String,
    pub pcn: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub payer_claim_id: String,
    pub payer_id: String,
    /// The payer's name (the report's payer list has it too).
    #[serde(skip)]
    pub payer: String,
    pub dos: Option<NaiveDate>,
    pub remit: NaiveDate,
    pub billed: f64,
    pub paid: f64,
    pub owed: f64,
    /// Indexes into `patterns` (each line has its own).
    #[serde(skip)]
    pub patterns: Vec<usize>,
    pub lines: Vec<LineRow>,
}

#[derive(Debug, Serialize, Clone)]
pub struct LineRow {
    /// The code billed: for a recoded line, the one the payer replaced.
    pub code: String,
    /// The code the payer paid instead, when the remittance says (SVC06).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paid_as: Option<String>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub mods: String,
    pub units: f64,
    pub billed: f64,
    pub expected: f64,
    pub allowed: f64,
    pub paid: f64,
    pub short: f64,
    /// Expected per unit, and what it came from.
    pub rate: f64,
    pub basis: &'static str,
    /// The pattern's cause.
    #[serde(skip)]
    pub cause: &'static str,
    pub pattern: usize,
    /// Units the payer paid for, when fewer than billed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub units_paid: Option<f64>,
    /// The contract rate's start, and its row in the fee schedule file.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<NaiveDate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub row: Option<usize>,
    #[serde(skip)]
    pub file: String,
    /// For the payer's earlier rate after a detected cut: when it was cut.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cut_on: Option<NaiveDate>,
}

impl LineRow {
    /// One sentence: the rate, where it came from, and what was allowed.
    pub fn why(&self, payer: &str) -> String {
        let per = self.allowed / self.units;
        let src = match (self.basis, self.cut_on) {
            ("contract", _) => format!(
                "Contract: {} per unit{}{}",
                money(self.rate),
                self.from
                    .map(|f| format!(" from {}", fmt_date(f)))
                    .unwrap_or_default(),
                self.row
                    .map(|r| format!(" ({} row {r})", self.file))
                    .unwrap_or_default()
            ),
            (_, Some(on)) => format!(
                "{payer}'s rate before {}: {} per unit",
                fmt_date(on),
                money(self.rate)
            ),
            _ => format!("{payer}'s usual rate: {} per unit", money(self.rate)),
        };
        let what = match (self.cause, self.units_paid) {
            ("units", Some(u)) => format!(
                "Allowed {} for {} of {} units",
                money(self.allowed),
                fmt_int(u),
                fmt_int(self.units)
            ),
            ("old_rate", _) => format!(
                "Allowed {} per unit, the rate before {}",
                money(per),
                self.from.map(fmt_date).unwrap_or_default()
            ),
            ("reduction", _) => format!(
                "Allowed {} after a multiple-procedure reduction",
                money(self.allowed)
            ),
            ("recoded", _) => format!(
                "Paid as {}: allowed {} per unit",
                self.paid_as.as_deref().unwrap_or("another code"),
                money(per)
            ),
            _ => format!("Allowed {} per unit", money(per)),
        };
        format!("{src}. {what}.")
    }
}

#[derive(Debug, Serialize, Default)]
pub struct Coverage {
    pub rates: usize,
    pub files: Vec<String>,
    /// Payers with contracted rates, by name.
    pub payers: Vec<String>,
    /// Payers in the contract that no remittance matched.
    pub unmatched: Vec<String>,
    /// Payer and code pairs paid without being compared, most allowed first.
    pub gaps: Vec<Gap>,
}

#[derive(Debug, Serialize, Clone)]
pub struct Gap {
    pub payer_id: String,
    pub payer: String,
    pub code: String,
    pub label: String,
    pub lines: usize,
    pub allowed: f64,
    /// Of `lines`, how many were compared with the payer's usual rate
    /// instead; the rest weren't compared.
    pub usual: usize,
    /// `no_rate` (no contract rate for the code), `modifier` (a pricing
    /// modifier without a rate) or `no_contract` (no fee schedule for the
    /// payer at all).
    pub reason: &'static str,
}

fn money(v: f64) -> String {
    let c = (v * 100.0).round() as i64;
    let whole = fmt_money((c / 100) as f64);
    format!("{whole}.{:02}", (c % 100).abs())
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{} {}", fmt_int(n as f64), if n == 1 { one } else { many })
}

fn list(items: &[String]) -> String {
    match items.len() {
        0 => String::new(),
        1 => items[0].clone(),
        2 => format!("{} and {}", items[0], items[1]),
        n if n <= 6 => format!("{} and {}", items[..n - 1].join(", "), items[n - 1]),
        n => format!("{} and {} more", items[..5].join(", "), n - 5),
    }
}

/// A rate to compare with, for one line.
struct Expect {
    rate: f64,
    basis: &'static str,
    /// The contract row: file and row.
    source: Option<(String, usize)>,
    /// For contract rates: the rate before a change, and when it changed.
    previous: Option<(f64, Option<NaiveDate>)>,
    from: Option<NaiveDate>,
    /// For usual rates after a detected cut: the drift.
    cut: Option<(String, NaiveDate)>,
}

/// Dates of service between two detected changes, and the rate to hold
/// them to.
struct Segment {
    start: NaiveDate,
    end: Option<NaiveDate>,
    /// Per unit, when the payer's rate is steady enough to be one.
    rate: Option<f64>,
    /// After a detected cut: its drift id and onset.
    cut: Option<(String, NaiveDate)>,
}

/// One payer and code's usual rate, by date-of-service segment.
struct Usual {
    segments: Vec<Segment>,
}

impl Usual {
    fn at(&self, dos: NaiveDate) -> Option<(f64, Option<(String, NaiveDate)>)> {
        self.segments
            .iter()
            .rev()
            .find(|s| dos >= s.start && s.end.is_none_or(|e| dos < e))
            .and_then(|s| s.rate.map(|r| (r, s.cut.clone())))
    }
}

fn eligible(l: &Line, ds: &Dataset) -> bool {
    !l.denied
        && !l.secondary
        && l.allowed > 0.0
        && l.charge > 0.0
        && l.units > 0.0
        && ds.codes.name(l.code) != "(CLAIM)"
}

fn line_mods(l: &Line) -> Vec<String> {
    l.modifiers
        .split(':')
        .filter(|m| !m.is_empty())
        .map(|m| m.to_ascii_uppercase())
        .collect()
}

/// Each payer and code's usual rate, learned from first-pass paid lines,
/// split where a fee-schedule drift was detected.
fn usual_rates(ds: &Dataset, drifts: &[Drift]) -> HashMap<(u16, u32), Usual> {
    let fp = ds.first_pass();
    let mut series: HashMap<(u16, u32), Vec<(NaiveDate, f64)>> = HashMap::new();
    for l in fp.lines.iter().filter(|l| eligible(l, &fp)) {
        if line_mods(l)
            .iter()
            .any(|m| contract::is_pricing_modifier(m))
        {
            continue;
        }
        series
            .entry((l.payer, l.code))
            .or_default()
            .push((l.dos.unwrap_or(l.remit), l.allowed / l.units));
    }
    let mut out = HashMap::new();
    for ((p, code), mut vals) in series {
        if vals.len() < MIN_USUAL_LINES {
            continue;
        }
        vals.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let per: Vec<f64> = vals.iter().map(|v| v.1).collect();
        let keep = stats::level_consistent(&per, 15, 0.15);
        let vals: Vec<(NaiveDate, f64)> = vals
            .into_iter()
            .zip(keep)
            .filter(|(_, k)| *k)
            .map(|(v, _)| v)
            .collect();
        let key = &ds.payers[p as usize].key;
        let code_name = ds.codes.name(code);
        // Boundaries from fee-schedule drifts on this payer and code.
        let mut cuts: Vec<&Drift> = drifts
            .iter()
            .filter(|d| {
                matches!(d.kind, "payment_cut" | "payment_raise")
                    && &d.payer_id == key
                    && d.code.as_deref() == Some(code_name)
            })
            .collect();
        cuts.sort_by_key(|d| d.onset);
        let first = vals.first().map(|v| v.0).unwrap_or_default();
        let mut bounds: Vec<(NaiveDate, Option<&Drift>)> = vec![(first, None)];
        for d in &cuts {
            bounds.push((d.after.start, Some(*d)));
            if let Some(end) = d.resolved_on {
                bounds.push((end, None));
            }
        }
        bounds.sort_by_key(|b| b.0);
        let mut segments = Vec::new();
        let mut prev_ref: Option<f64> = None;
        for (i, (start, drift)) in bounds.iter().enumerate() {
            let end = bounds.get(i + 1).map(|b| b.0);
            let seg: Vec<f64> = vals
                .iter()
                .filter(|v| v.0 >= *start && end.is_none_or(|e| v.0 < e))
                .map(|v| v.1)
                .collect();
            let own = (seg.len() >= MIN_USUAL_LINES)
                .then(|| stats::median(&seg))
                .filter(|m| {
                    let near = seg.iter().filter(|v| ((*v - m) / m).abs() <= 0.01).count();
                    near as f64 >= STABLE_SHARE * seg.len() as f64
                });
            match drift {
                // After a cut, the earlier rate is the one to check against.
                Some(d) if d.kind == "payment_cut" && prev_ref.is_some() => {
                    segments.push(Segment {
                        start: *start,
                        end,
                        rate: prev_ref,
                        cut: Some((d.id.clone(), d.after.start)),
                    });
                }
                _ => {
                    segments.push(Segment {
                        start: *start,
                        end,
                        rate: own,
                        cut: None,
                    });
                    if own.is_some() {
                        prev_ref = own;
                    }
                }
            }
        }
        // Lines before the first one learned from use the first segment.
        if let Some(s) = segments.first_mut() {
            s.start = NaiveDate::MIN;
        }
        out.insert((p, code), Usual { segments });
    }
    out
}

struct Short {
    line: usize,
    exp: Expect,
    expected: f64,
    short: f64,
    cause: &'static str,
    /// Units paid for, when fewer than billed.
    units_paid: Option<f64>,
}

pub fn build(ds: &Dataset, drifts: &[Drift]) -> Underpaid {
    let as_of = ds.last_date();
    let payer_list: Vec<(String, String)> = ds
        .payers
        .iter()
        .map(|p| (p.key.clone(), p.name.clone()))
        .collect();
    let index = Index::new(&ds.contract, &payer_list);
    let usual = usual_rates(ds, drifts);

    // The payer's latest decision on each service line.
    let mut latest: HashMap<(u16, &str, u32, i64), usize> = HashMap::new();
    for (i, l) in ds.lines.iter().enumerate() {
        let c = &ds.claims[l.claim as usize];
        let k = (l.payer, c.pcn.as_str(), l.code, line_anchor(l));
        match latest.get(&k) {
            Some(&j) if ds.lines[j].remit > l.remit => {}
            _ => {
                latest.insert(k, i);
            }
        }
    }
    let mut order: Vec<usize> = latest.into_values().collect();
    order.sort_unstable();

    let mut summary = Summary::default();
    let mut shorts: Vec<Short> = Vec::new();
    let mut gaps: HashMap<(u16, u32, &'static str), (usize, f64, usize)> = HashMap::new();
    for &i in &order {
        let l = &ds.lines[i];
        if !eligible(l, ds) {
            continue;
        }
        let dos = l.dos.unwrap_or(l.remit);
        // A line paid under another code is compared with the code billed.
        let billed_code = l.billed_code.unwrap_or(l.code);
        let code = ds.codes.name(billed_code);
        let mods = line_mods(l);
        let p = l.payer as usize;
        let exp = match index.find(p, code, &mods, dos) {
            Ok(f) => Some(Expect {
                rate: f.rate.rate,
                basis: "contract",
                source: Some((f.rate.file.clone(), f.rate.row)),
                previous: f.previous.map(|r| (r.rate, r.from)),
                from: f.rate.from,
                cut: None,
            }),
            Err(miss) => {
                let has_contract = index.has_payer(p);
                let pricing = mods.iter().any(|m| contract::is_pricing_modifier(m));
                let reason = if miss == Miss::Modifier || (pricing && has_contract) {
                    "modifier"
                } else if has_contract {
                    "no_rate"
                } else {
                    "no_contract"
                };
                let u = (!pricing)
                    .then(|| usual.get(&(l.payer, billed_code)).and_then(|u| u.at(dos)))
                    .flatten();
                match u {
                    Some((rate, cut)) => {
                        if reason != "no_contract" || !index.is_empty() {
                            let g = gaps.entry((l.payer, billed_code, reason)).or_default();
                            g.0 += 1;
                            g.1 += l.allowed;
                            g.2 += 1;
                        }
                        Some(Expect {
                            rate,
                            basis: "usual",
                            source: None,
                            previous: None,
                            from: None,
                            cut,
                        })
                    }
                    None => {
                        let g = gaps.entry((l.payer, billed_code, reason)).or_default();
                        g.0 += 1;
                        g.1 += l.allowed;
                        None
                    }
                }
            }
        };
        let Some(exp) = exp else {
            summary.not_compared_lines += 1;
            summary.not_compared_allowed += l.allowed;
            continue;
        };
        summary.compared_lines += 1;
        summary.compared_allowed += l.allowed;
        if exp.basis == "contract" {
            summary.contract_lines += 1;
        } else {
            summary.usual_lines += 1;
        }
        let expected = ((exp.rate * l.units).min(l.charge) * 100.0).round() / 100.0;
        let short = ((expected - l.allowed) * 100.0).round() / 100.0;
        let share = if exp.basis == "contract" {
            CONTRACT_SHARE
        } else {
            USUAL_SHARE
        };
        if short < -MIN_SHORT.max(share * expected) && exp.basis == "contract" {
            summary.above_lines += 1;
            summary.above_amount += -short;
        }
        if short < MIN_SHORT.max(share * expected) {
            continue;
        }
        // Why: reductions the payer named, then units, then a rate the
        // contract replaced, then a cut, then a wrong rate.
        let tol = |x: f64| (x - l.allowed).abs() <= 0.02_f64.max(0.002 * x);
        let reduced = l.adj.iter().any(|(k, _)| {
            let key = ds.carcs.name(*k);
            key.ends_with("-59")
        });
        let units_paid = (l.units >= 2.0 && l.units.fract() == 0.0)
            .then(|| {
                (1..l.units as i64)
                    .map(|k| l.units - k as f64)
                    .find(|u| tol(((exp.rate * u).min(l.charge) * 100.0).round() / 100.0))
            })
            .flatten();
        let old = exp.previous.filter(|(r, _)| {
            *r < exp.rate && tol(((r * l.units).min(l.charge) * 100.0).round() / 100.0)
        });
        let cause = if l.billed_code.is_some() {
            "recoded"
        } else if reduced {
            "reduction"
        } else if units_paid.is_some() {
            "units"
        } else if old.is_some() {
            "old_rate"
        } else if exp.cut.is_some() {
            "fee_cut"
        } else {
            "rate"
        };
        shorts.push(Short {
            line: i,
            exp,
            expected,
            short,
            cause,
            units_paid,
        });
    }

    // Group into patterns.
    #[derive(PartialEq, Eq, PartialOrd, Ord, Clone)]
    enum Key {
        Payer(u16, &'static str, Option<NaiveDate>),
        Rate(u16, u32, i64),
        Cut(u16, u32, String),
        /// Billed code, code paid.
        Recode(u16, u32, u32),
    }
    let mut groups: BTreeMap<Key, Vec<usize>> = BTreeMap::new();
    for (si, s) in shorts.iter().enumerate() {
        let l = &ds.lines[s.line];
        let k = match s.cause {
            "old_rate" => Key::Payer(l.payer, "old_rate", s.exp.from),
            "units" => Key::Payer(l.payer, "units", None),
            "reduction" => Key::Payer(l.payer, "reduction", None),
            "recoded" => Key::Recode(l.payer, l.billed_code.unwrap_or(l.code), l.code),
            "fee_cut" => Key::Cut(
                l.payer,
                l.code,
                s.exp.cut.as_ref().map(|c| c.0.clone()).unwrap_or_default(),
            ),
            _ => Key::Rate(
                l.payer,
                l.code,
                ((l.allowed / l.units) * 100.0).round() as i64,
            ),
        };
        groups.entry(k).or_default().push(si);
    }
    // Small wrong-rate groups fold into one "other" pattern per payer.
    let mut folded: BTreeMap<Key, Vec<usize>> = BTreeMap::new();
    for (k, v) in groups {
        let k = match &k {
            Key::Rate(p, _, _) if v.len() < PATTERN_MIN => Key::Payer(*p, "other", None),
            _ => k,
        };
        folded.entry(k).or_default().extend(v);
    }

    let data_end = as_of.unwrap_or_default();
    let recent = data_end - Duration::days(90);
    let mut patterns: Vec<(Pattern, Vec<usize>)> = Vec::new();
    for (k, members) in folded {
        let first = &shorts[members[0]];
        let l0 = &ds.lines[first.line];
        let payer = &ds.payers[l0.payer as usize];
        let mut codes: Vec<String> = Vec::new();
        let mut claims: BTreeSet<u32> = BTreeSet::new();
        let (mut owed, mut recent_owed) = (0.0, 0.0);
        let mut first_dos: Option<NaiveDate> = None;
        let mut last_dos: Option<NaiveDate> = None;
        let mut last_remit = NaiveDate::MIN;
        let mut basis = "contract";
        for &si in &members {
            let s = &shorts[si];
            let l = &ds.lines[s.line];
            let c = ds.codes.name(l.billed_code.unwrap_or(l.code)).to_string();
            if !codes.contains(&c) {
                codes.push(c);
            }
            claims.insert(l.claim);
            owed += s.short;
            if l.remit > recent {
                recent_owed += s.short;
            }
            let d = l.dos.unwrap_or(l.remit);
            first_dos = Some(first_dos.map_or(d, |f| f.min(d)));
            last_dos = Some(last_dos.map_or(d, |f| f.max(d)));
            last_remit = last_remit.max(l.remit);
            if s.exp.basis == "usual" {
                basis = "usual";
            }
        }
        codes.sort();
        let active = (data_end - last_remit).num_days() <= ACTIVE_DAYS;
        let n = members.len();
        let nc = claims.len();
        let who = &payer.name;
        let code_list = list(&codes);
        let against = if basis == "contract" {
            "your contract"
        } else {
            "its usual rate"
        };
        let (cause, title, detail, action, since, exp_rate, paid_rate, drift) = match &k {
            Key::Payer(_, "old_rate", from) => {
                let when = from.map(fmt_date).unwrap_or_else(|| "the new rates' start".into());
                (
                    "old_rate",
                    format!("{who} is still paying your old rates for {}", plural(codes.len(), "code", "codes")),
                    format!(
                        "Your contract changed the rates for {code_list} from {when}. {who} has paid {} since at the rates before, {} less than the contract.",
                        plural(n, "line", "lines"),
                        fmt_money(owed)
                    ),
                    format!(
                        "Send {who} the amended fee schedule, ask them to load it, and ask for every claim with a date of service from {when} to be reprocessed."
                    ),
                    *from,
                    None,
                    None,
                    None,
                )
            }
            Key::Payer(_, "units", _) => (
                "units",
                format!("{who} paid for fewer units than billed on {}", plural(n, "line", "lines")),
                format!(
                    "On multi-unit lines of {code_list}, {who} allowed the rate for fewer units than were billed and wrote off the rest, {} in all.",
                    fmt_money(owed)
                ),
                format!(
                    "Check that the units billed are documented, then ask {who} to reprocess the lines for the units billed."
                ),
                first_dos,
                None,
                None,
                None,
            ),
            Key::Payer(_, "reduction", _) => (
                "reduction",
                format!("{who} applied a multiple-procedure reduction to {}", plural(n, "line", "lines")),
                format!(
                    "{who} reduced {code_list} for multiple procedures on the same day (CARC 59), {} below {against}.",
                    fmt_money(owed)
                ),
                "Check whether your contract allows multiple-procedure reductions for these codes. If it doesn't, ask for reprocessing.".to_string(),
                first_dos,
                None,
                None,
                None,
            ),
            Key::Payer(_, _, _) => (
                "other",
                format!("{} more paid below {against} by {who}", plural(n, "line", "lines")),
                format!(
                    "{code_list}, each paid at a rate of its own, {} short in all.",
                    fmt_money(owed)
                ),
                format!("Review them with the remittances and ask {who} to reprocess the ones the contract covers."),
                first_dos,
                None,
                None,
                None,
            ),
            Key::Rate(_, code, cents) => {
                let code_name = ds.codes.name(*code).to_string();
                let paid_rate = *cents as f64 / 100.0;
                let exp_rate = first.exp.rate;
                let drift = drifts
                    .iter()
                    .find(|d| {
                        d.kind == "payment_cut"
                            && d.payer_id == payer.key
                            && d.code.as_deref() == Some(code_name.as_str())
                    })
                    .map(|d| d.id.clone());
                (
                    "rate",
                    format!(
                        "{who} pays {code_name} at {}, not {}",
                        money(paid_rate),
                        if basis == "contract" {
                            format!("your contracted {}", money(exp_rate))
                        } else {
                            format!("its usual {}", money(exp_rate))
                        }
                    ),
                    format!(
                        "Since {} (date of service), {} of {code_name} were allowed {} less per unit than {against}, {} in all.",
                        first_dos.map(fmt_date).unwrap_or_default(),
                        plural(n, "line", "lines"),
                        money(exp_rate - paid_rate),
                        fmt_money(owed)
                    ),
                    if basis == "contract" {
                        format!(
                            "Ask {who} to reprocess these claims at the contracted rate. If they changed their fee schedule, check your contract's amendment terms: most require notice before a rate changes."
                        )
                    } else {
                        format!("Check the rate in your contract with {who}. If it says {}, ask them to reprocess these claims.", money(exp_rate))
                    },
                    first_dos,
                    Some(exp_rate),
                    Some(paid_rate),
                    drift,
                )
            }
            Key::Recode(_, from, to) => {
                let (from, to) = (ds.codes.name(*from), ds.codes.name(*to));
                (
                    "recoded",
                    format!("{who} paid {from} as {to} on {}", plural(n, "line", "lines")),
                    format!(
                        "The remittances say {who} decided {from} as {to} (SVC06) and allowed {to}'s rate: {} below {against} for {from}.",
                        fmt_money(owed)
                    ),
                    format!(
                        "Check that the notes support {from}. If they do, appeal with them; if {who} recodes every such claim, ask your provider representative which policy it applies and whether your contract allows it."
                    ),
                    first_dos,
                    Some(first.exp.rate),
                    None,
                    None,
                )
            }
            Key::Cut(_, code, drift_id) => {
                let code_name = ds.codes.name(*code).to_string();
                let exp_rate = first.exp.rate;
                let mut rates: Vec<f64> = members
                    .iter()
                    .map(|&si| {
                        let l = &ds.lines[shorts[si].line];
                        l.allowed / l.units
                    })
                    .collect();
                rates.sort_by(|a, b| a.total_cmp(b));
                let paid_rate = rates[rates.len() / 2];
                let cut_on = first.exp.cut.as_ref().map(|c| c.1);
                (
                    "fee_cut",
                    format!(
                        "{who} cut {code_name} from {} to {}",
                        money(exp_rate),
                        money(paid_rate)
                    ),
                    format!(
                        "There is no contract rate for {code_name} at {who}, so its lines are compared with what it paid before {}. If your contract didn't change, {} are underpaid by {}.",
                        cut_on.map(fmt_date).unwrap_or_default(),
                        plural(n, "line", "lines"),
                        fmt_money(owed)
                    ),
                    format!(
                        "Check your contract. If it still says {}, ask {who} to reprocess these claims. Add your fee schedule to check every code against it.",
                        money(exp_rate)
                    ),
                    cut_on,
                    Some(exp_rate),
                    Some(paid_rate),
                    (!drift_id.is_empty()).then(|| drift_id.clone()),
                )
            }
        };
        let id = format!(
            "{}|{}|{}",
            payer.key,
            cause,
            match &k {
                Key::Rate(_, c, cents) => format!("{}@{}", ds.codes.name(*c), cents),
                Key::Cut(_, c, _) => ds.codes.name(*c).to_string(),
                Key::Recode(_, a, b) => format!("{}>{}", ds.codes.name(*a), ds.codes.name(*b)),
                Key::Payer(_, _, d) => d.map(|d| d.to_string()).unwrap_or_default(),
            }
        );
        patterns.push((
            Pattern {
                id,
                payer_id: payer.key.clone(),
                payer: payer.name.clone(),
                cause,
                basis,
                title,
                detail,
                action,
                codes,
                lines: n,
                claims: nc,
                owed: (owed * 100.0).round() / 100.0,
                monthly: if active { recent_owed / 3.0 } else { 0.0 },
                first_dos,
                last_dos,
                last_remit,
                active,
                drift,
                expected_rate: exp_rate,
                paid_rate,
                since,
            },
            members,
        ));
    }
    patterns.sort_by(|a, b| {
        (a.0.cause == "other")
            .cmp(&(b.0.cause == "other"))
            .then(b.0.owed.total_cmp(&a.0.owed))
    });

    // Claims, most owed first.
    let mut pattern_of = vec![0usize; shorts.len()];
    for (pi, (_, members)) in patterns.iter().enumerate() {
        for &si in members {
            pattern_of[si] = pi;
        }
    }
    let mut by_claim: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
    for (si, s) in shorts.iter().enumerate() {
        by_claim.entry(ds.lines[s.line].claim).or_default().push(si);
    }
    let mut claims: Vec<ClaimRow> = by_claim
        .into_iter()
        .map(|(ci, sis)| {
            let c = &ds.claims[ci as usize];
            let payer = &ds.payers[c.payer as usize];
            let lines: Vec<LineRow> = sis
                .iter()
                .map(|&si| {
                    let s = &shorts[si];
                    let l = &ds.lines[s.line];
                    let code = ds.codes.name(l.billed_code.unwrap_or(l.code)).to_string();
                    LineRow {
                        code,
                        paid_as: l.billed_code.map(|_| ds.codes.name(l.code).to_string()),
                        mods: l.modifiers.clone(),
                        units: l.units,
                        billed: l.charge,
                        expected: s.expected,
                        allowed: l.allowed,
                        paid: l.paid,
                        short: s.short,
                        rate: s.exp.rate,
                        basis: s.exp.basis,
                        cause: s.cause,
                        pattern: pattern_of[si],
                        units_paid: s.units_paid,
                        from: s.exp.from,
                        row: s.exp.source.as_ref().map(|x| x.1),
                        file: s
                            .exp
                            .source
                            .as_ref()
                            .map(|x| x.0.clone())
                            .unwrap_or_default(),
                        cut_on: s.exp.cut.as_ref().map(|c| c.1),
                    }
                })
                .collect();
            let mut pats: Vec<usize> = lines.iter().map(|l| l.pattern).collect();
            pats.sort();
            pats.dedup();
            ClaimRow {
                key: format!("{}|{}|{}", payer.key, c.pcn, c.remit),
                pcn: c.pcn.clone(),
                payer_claim_id: c.payer_claim_id.clone(),
                payer_id: payer.key.clone(),
                payer: payer.name.clone(),
                dos: c.dos,
                remit: c.remit,
                billed: c.charge,
                paid: c.paid,
                owed: (lines.iter().map(|l| l.short).sum::<f64>() * 100.0).round() / 100.0,
                patterns: pats,
                lines,
            }
        })
        .collect();
    claims.sort_by(|a, b| b.owed.total_cmp(&a.owed).then(b.remit.cmp(&a.remit)));

    summary.owed = (shorts.iter().map(|s| s.short).sum::<f64>() * 100.0).round() / 100.0;
    summary.lines = shorts.len();
    summary.claims = claims.len();
    summary.payers = shorts
        .iter()
        .map(|s| ds.lines[s.line].payer)
        .collect::<BTreeSet<_>>()
        .len();
    summary.monthly = patterns.iter().map(|p| p.0.monthly).sum();
    summary.active_patterns = patterns.iter().filter(|p| p.0.active).count();
    summary.above_amount = (summary.above_amount * 100.0).round() / 100.0;
    claims.truncate(MAX_CLAIMS);
    summary.claims_listed = claims.len();

    let mut gap_list: Vec<Gap> = gaps
        .into_iter()
        .map(|((p, code, reason), (lines, allowed, usual))| {
            let payer = &ds.payers[p as usize];
            let code = ds.codes.name(code).to_string();
            Gap {
                payer_id: payer.key.clone(),
                payer: payer.name.clone(),
                label: codes::procedure_label(&code),
                code,
                lines,
                allowed: (allowed * 100.0).round() / 100.0,
                usual,
                reason,
            }
        })
        .collect();
    gap_list.sort_by(|a, b| b.allowed.total_cmp(&a.allowed));
    gap_list.truncate(40);
    let mut files: Vec<String> = ds.contract.iter().map(|r| r.file.clone()).collect();
    files.dedup();
    let coverage = Coverage {
        rates: ds.contract.len(),
        files,
        payers: index
            .payers
            .iter()
            .map(|&p| ds.payers[p].name.clone())
            .collect(),
        unmatched: index.unmatched.clone(),
        gaps: gap_list,
    };
    let basis = if summary.compared_lines == 0 {
        "none"
    } else if summary.usual_lines == 0 {
        "contract"
    } else if summary.contract_lines == 0 {
        "usual"
    } else {
        "mixed"
    };
    Underpaid {
        as_of,
        basis,
        summary,
        patterns: patterns.into_iter().map(|p| p.0).collect(),
        claims,
        coverage,
    }
}

/// Every underpaid line as a CSV, for a reprocessing request to the payer.
pub fn lines_csv(u: &Underpaid) -> String {
    let esc = |s: &str| {
        if s.contains([',', '"', '\n']) {
            format!("\"{}\"", s.replace('"', "\"\""))
        } else {
            s.to_string()
        }
    };
    let mut out = String::from(
        "payer,payer_id,claim,payer_claim_id,date_of_service,paid_date,procedure_code,modifiers,units,billed,expected_allowed,allowed,paid,underpaid,compared_with,reason\n",
    );
    for c in &u.claims {
        for l in &c.lines {
            let _ = std::fmt::Write::write_fmt(
                &mut out,
                format_args!(
                    "{},{},{},{},{},{},{},{},{},{:.2},{:.2},{:.2},{:.2},{:.2},{},{}\n",
                    esc(&c.payer),
                    esc(&c.payer_id),
                    esc(&c.pcn),
                    esc(&c.payer_claim_id),
                    c.dos.map(|d| d.to_string()).unwrap_or_default(),
                    c.remit,
                    esc(&l.code),
                    l.mods.replace(':', " "),
                    l.units,
                    l.billed,
                    l.expected,
                    l.allowed,
                    l.paid,
                    l.short,
                    if l.basis == "contract" {
                        "contract"
                    } else {
                        "usual rate"
                    },
                    esc(&l.why(&c.payer)),
                ),
            );
        }
    }
    out
}
