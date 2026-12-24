//! Why each payer denies.
//!
//! For every payer and denial reason, the miner looks for the claim features
//! that predict that denial: the procedure code or code family, other codes
//! billed on the same claim, modifiers present or missing, units, and the
//! time from service to decision. It keeps the few patterns that are
//! frequent, precise, statistically significant and minimal (every condition
//! has to separate denied lines from paid ones), then works out what the
//! paid claims did differently, which is usually the fix.
//!
//! When a detected drift changed how a payer uses a reason, only lines from
//! that change on are used, so the rules describe the payer as it is now.

use crate::codes;
use crate::detect::{Drift, Part};
use crate::model::{Dataset, Line};
use crate::stats::{bern_ll, median, p_value};
use chrono::{Duration, NaiveDate};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};

/// Fewest denied lines a rule must explain.
const MIN_K: usize = 8;
/// Lowest share of matching lines that must be denied.
const MIN_RATE: f64 = 0.25;
/// How many times the payer's usual rate for the reason a rule must reach.
const MIN_LIFT: f64 = 3.0;
/// Corrected significance a rule must reach.
const MAX_P: f64 = 1e-3;
/// Candidate conditions kept per payer and reason.
const MAX_FEATURES: usize = 40;
/// Codes and families tried as the subject of a rule.
const MAX_SUBJECTS: usize = 16;
const MAX_PER_REASON: usize = 3;

/// Modifiers whose absence can be the cause of a denial.
const LACKABLE: &[&str] = &[
    "59", "25", "GP", "GO", "GN", "KX", "RT", "LT", "50", "76", "91", "24", "57", "TC", "26",
];
const UNIT_STEPS: &[u32] = &[2, 3, 4, 5, 6, 8, 10, 12];
const LAG_STEPS: &[u32] = &[60, 90, 120, 180, 365];

/// One condition of a rule.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Cond {
    Code(String),
    Family(&'static str),
    /// Another line on the same claim has this code.
    With(String),
    Mod(String),
    Lacks(String),
    /// At least this many units.
    Units(u32),
    /// Decided at least this many days after the date of service.
    Lag(u32),
}

/// The facts about one service line that conditions are checked against.
#[derive(Debug, Clone)]
pub struct Facts {
    pub code: String,
    /// Normalized: XE, XP, XS and XU count as 59.
    pub mods: Vec<String>,
    pub units: f64,
    /// Other codes on the same claim.
    pub with: Vec<String>,
    pub lag: Option<i64>,
}

pub fn norm_mod(m: &str) -> String {
    let m = m.trim().to_ascii_uppercase();
    match m.as_str() {
        "XE" | "XP" | "XS" | "XU" => "59".into(),
        _ => m,
    }
}

fn family_of(code: &str) -> Option<&'static str> {
    let b = code.as_bytes();
    if code.len() == 5 && code.starts_with("992") && (b[3] == b'0' || b[3] == b'1') {
        Some("em")
    } else if code.len() == 5 && code.starts_with("97") && code.bytes().all(|c| c.is_ascii_digit())
    {
        Some("therapy")
    } else {
        None
    }
}

fn family_text(f: &str) -> &'static str {
    match f {
        "em" => "office visits",
        "therapy" => "therapy services",
        _ => "services",
    }
}

fn family_label(f: &str) -> &'static str {
    match f {
        "em" => "Office visit (99202–99215)",
        "therapy" => "Therapy service (97xxx)",
        _ => "Service",
    }
}

fn mod_text(m: &str) -> String {
    if m == "59" {
        "modifier 59 or an X modifier".into()
    } else {
        format!("modifier {m}")
    }
}

impl Cond {
    pub fn holds(&self, f: &Facts) -> bool {
        match self {
            Cond::Code(c) => f.code == *c,
            Cond::Family(x) => family_of(&f.code) == Some(*x),
            Cond::With(c) => f.with.iter().any(|w| w == c),
            Cond::Mod(m) => f.mods.iter().any(|x| x == m),
            Cond::Lacks(m) => !f.mods.iter().any(|x| x == m),
            Cond::Units(u) => f.units >= *u as f64,
            Cond::Lag(d) => f.lag.is_some_and(|l| l >= *d as i64),
        }
    }

    fn kind(&self) -> &'static str {
        match self {
            Cond::Code(_) => "code",
            Cond::Family(_) => "family",
            Cond::With(_) => "with",
            Cond::Mod(_) => "mod",
            Cond::Lacks(_) => "lacks",
            Cond::Units(_) => "units",
            Cond::Lag(_) => "lag",
        }
    }

    fn value(&self) -> String {
        match self {
            Cond::Code(c) | Cond::With(c) | Cond::Mod(c) | Cond::Lacks(c) => c.clone(),
            Cond::Family(f) => f.to_string(),
            Cond::Units(u) | Cond::Lag(u) => u.to_string(),
        }
    }

    fn key(&self) -> String {
        format!("{}={}", self.kind(), self.value())
    }

    /// Short label for a chip.
    fn label(&self) -> String {
        match self {
            Cond::Code(c) => {
                let l = codes::procedure_label(c);
                if l.is_empty() {
                    format!("Code {c}")
                } else {
                    format!("{c} · {l}")
                }
            }
            Cond::Family(f) => family_label(f).into(),
            Cond::With(c) => format!("Billed with {c}"),
            Cond::Mod(m) => format!("With {}", mod_text(m)),
            Cond::Lacks(m) => format!("Without {}", mod_text(m)),
            Cond::Units(u) => format!("{u} or more units"),
            Cond::Lag(d) => format!("Decided {d}+ days after service"),
        }
    }

    fn order(&self) -> u8 {
        match self {
            Cond::Code(_) | Cond::Family(_) => 0,
            Cond::With(_) => 1,
            Cond::Units(_) => 2,
            Cond::Mod(_) | Cond::Lacks(_) => 3,
            Cond::Lag(_) => 4,
        }
    }
}

/// Facts for every line of a dataset, in line order.
pub fn facts_for(ds: &Dataset) -> Vec<Facts> {
    let mut out: Vec<Option<Facts>> = (0..ds.lines.len()).map(|_| None).collect();
    for (s0, s1) in ds.claim_ranges() {
        let s1 = s1.min(ds.lines.len());
        let claim = &ds.lines[s0.min(s1)..s1];
        for (j, (slot, l)) in out[s0.min(s1)..s1].iter_mut().zip(claim).enumerate() {
            *slot = Some(line_facts(ds, l, claim, j));
        }
    }
    out.into_iter()
        .zip(&ds.lines)
        .map(|(f, l)| f.unwrap_or_else(|| line_facts(ds, l, std::slice::from_ref(l), 0)))
        .collect()
}

fn line_facts(ds: &Dataset, l: &Line, claim: &[Line], own: usize) -> Facts {
    let code = ds.codes.name(l.code).to_string();
    let mut mods: Vec<String> = l
        .modifiers
        .split([':', ',', ' '])
        .filter(|m| !m.trim().is_empty())
        .map(norm_mod)
        .collect();
    mods.sort();
    mods.dedup();
    let mut with: Vec<String> = claim
        .iter()
        .enumerate()
        .filter(|&(j, o)| j != own && o.code != l.code)
        .map(|(_, o)| ds.codes.name(o.code).to_string())
        .collect();
    with.sort();
    with.dedup();
    Facts {
        code,
        mods,
        units: l.units,
        with,
        lag: l
            .dos
            .map(|d| (l.remit - d).num_days())
            .filter(|&x| (0..=1500).contains(&x)),
    }
}

/// Denial reasons on a line with their amounts, by interned CARC key.
fn targets(ds: &Dataset, l: &Line) -> Vec<(u32, f64)> {
    let mut out: Vec<(u32, f64)> = Vec::new();
    for &(k, amt) in &l.adj {
        if amt < 0.5 {
            continue;
        }
        let key = ds.carcs.name(k);
        let (g, r) = key.split_once('-').unwrap_or(("", key));
        if codes::denial_category(g, r).is_some() {
            match out.iter_mut().find(|x| x.0 == k) {
                Some(x) => x.1 += amt,
                None => out.push((k, amt)),
            }
        }
    }
    out
}

fn features(f: &Facts, out: &mut Vec<Cond>) {
    out.clear();
    out.push(Cond::Code(f.code.clone()));
    if let Some(fam) = family_of(&f.code) {
        out.push(Cond::Family(fam));
    }
    for w in &f.with {
        out.push(Cond::With(w.clone()));
    }
    for m in &f.mods {
        out.push(Cond::Mod(m.clone()));
    }
    for m in LACKABLE {
        if !f.mods.iter().any(|x| x == m) {
            out.push(Cond::Lacks((*m).to_string()));
        }
    }
    for &u in UNIT_STEPS {
        if f.units >= u as f64 {
            out.push(Cond::Units(u));
        }
    }
    if let Some(l) = f.lag {
        for &d in LAG_STEPS {
            if l >= d as i64 {
                out.push(Cond::Lag(d));
            }
        }
    }
}

// ---------------------------------------------------------------------------
// bitsets over the lines of one payer

#[derive(Clone)]
struct Bits(Vec<u64>);

impl Bits {
    fn new(n: usize) -> Self {
        Bits(vec![0; n.div_ceil(64)])
    }
    fn set(&mut self, i: usize) {
        self.0[i / 64] |= 1 << (i % 64);
    }
    fn get(&self, i: usize) -> bool {
        ((self.0[i / 64] >> (i % 64)) & 1) == 1
    }
    fn count(&self) -> usize {
        self.0.iter().map(|w| w.count_ones() as usize).sum()
    }
    fn and(&self, o: &Bits) -> Bits {
        Bits(self.0.iter().zip(&o.0).map(|(a, b)| a & b).collect())
    }
    fn and_not(&self, o: &Bits) -> Bits {
        Bits(self.0.iter().zip(&o.0).map(|(a, b)| a & !b).collect())
    }
    fn count_and(&self, o: &Bits) -> usize {
        self.0
            .iter()
            .zip(&o.0)
            .map(|(a, b)| (a & b).count_ones() as usize)
            .sum()
    }
}

// ---------------------------------------------------------------------------
// output

#[derive(Debug, Clone, Serialize)]
pub struct RuleCond {
    pub kind: &'static str,
    pub value: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Tally {
    pub label: String,
    pub n: usize,
    pub k: usize,
    pub rate: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct RuleExample {
    pub claim: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub icn: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dos: Option<NaiveDate>,
    pub remit: NaiveDate,
    pub code: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub mods: String,
    pub units: f64,
    pub billed: f64,
    pub denied: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Rule {
    pub id: String,
    pub payer_id: String,
    pub payer: String,
    pub carc: String,
    pub carc_label: &'static str,
    pub category: &'static str,
    pub conditions: Vec<RuleCond>,
    pub headline: String,
    pub headline_parts: Vec<Part>,
    /// What the rule covers, as a phrase for lists.
    pub scope: String,
    /// Lines from this date on were used, because a drift changed the payer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<NaiveDate>,
    pub matched: usize,
    pub denied: usize,
    pub rate: f64,
    pub lift: f64,
    pub p_value: f64,
    /// The payer's rate for this reason across all its lines in the window.
    pub base_rate: f64,
    /// The payer's other lines, outside the rule.
    pub rest: Tally,
    /// Billed charges denied.
    pub denied_amount: f64,
    /// What the denied lines would have paid, at the payer's usual rate.
    pub lost: f64,
    /// `lost` per month, over the last six months (or since `since`).
    pub monthly: f64,
    pub first_seen: NaiveDate,
    pub last_seen: NaiveDate,
    /// The last 90 days.
    pub recent: Tally,
    /// The same code or family at this payer, outside the rule.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contrast: Option<Tally>,
    /// The same conditions at other payers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub others: Option<Tally>,
    /// What paid claims did differently.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix: Option<Tally>,
    pub action: String,
    pub method: String,
    pub examples: Vec<RuleExample>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drift: Option<String>,
    #[serde(skip)]
    pub conds: Vec<Cond>,
}

impl Rule {
    pub fn matches(&self, f: &Facts) -> bool {
        self.conds.iter().all(|c| c.holds(f))
    }
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct RuleBook {
    pub rules: Vec<Rule>,
    /// Denied dollars over the last 12 months, and the part rules explain.
    pub denied_12m: f64,
    pub explained_12m: f64,
    pub as_of: Option<NaiveDate>,
}

impl RuleBook {
    /// The rule that explains a denial with `carc` on a line, if any.
    pub fn explain(&self, payer_id: &str, carc: &str, date: NaiveDate, f: &Facts) -> Option<&Rule> {
        self.rules.iter().find(|r| {
            r.payer_id == payer_id
                && r.carc == carc
                && r.since.is_none_or(|s| date >= s)
                && r.matches(f)
        })
    }
}

// ---------------------------------------------------------------------------
// mining

struct Cand {
    /// Index into the subjects; 0 is any service.
    subject: usize,
    feats: Vec<usize>,
    n: usize,
    k: usize,
}

fn rate(k: usize, n: usize) -> f64 {
    if n == 0 { 0.0 } else { k as f64 / n as f64 }
}

fn llr(k: usize, n: usize, kk: usize, nn: usize) -> f64 {
    let (k, n, kk, nn) = (k as f64, n as f64, kk as f64, nn as f64);
    (bern_ll(k, n) + bern_ll(kk - k, nn - n) - bern_ll(kk, nn)).max(0.0)
}

/// What each line would usually pay: the payer's median allowed per unit for
/// the code on paid lines, or else its usual allowed share of the charge.
fn worth(ds: &Dataset) -> Vec<f64> {
    let mut per_unit: HashMap<(u16, u32), Vec<f64>> = HashMap::new();
    let mut share: HashMap<u16, Vec<f64>> = HashMap::new();
    for l in ds.lines.iter().filter(|l| !l.denied && l.paid > 0.0) {
        if l.units > 0.0 && l.allowed > 0.0 {
            per_unit
                .entry((l.payer, l.code))
                .or_default()
                .push(l.allowed / l.units);
        }
        if l.charge > 0.0 && l.allowed > 0.0 {
            share
                .entry(l.payer)
                .or_default()
                .push((l.allowed / l.charge).min(1.0));
        }
    }
    let per_unit: HashMap<_, f64> = per_unit
        .into_iter()
        .filter(|(_, v)| v.len() >= 3)
        .map(|(k, v)| (k, median(&v)))
        .collect();
    let share: HashMap<_, f64> = share.into_iter().map(|(k, v)| (k, median(&v))).collect();
    ds.lines
        .iter()
        .map(|l| {
            let units = if l.units > 0.0 { l.units } else { 1.0 };
            match per_unit.get(&(l.payer, l.code)) {
                Some(u) => (u * units).min(l.charge.max(0.0)),
                None => l.charge.max(0.0) * share.get(&l.payer).copied().unwrap_or(1.0),
            }
        })
        .collect()
}

fn is_denial_kind(d: &Drift) -> bool {
    matches!(
        d.kind,
        "denial_spike" | "new_code" | "adjustment_spike" | "improvement"
    )
}

pub fn mine(ds: &Dataset, drifts: &[Drift]) -> RuleBook {
    let Some(as_of) = ds.last_date() else {
        return RuleBook::default();
    };
    let facts = facts_for(ds);
    let tg: Vec<Vec<(u32, f64)>> = ds.lines.iter().map(|l| targets(ds, l)).collect();
    let worth = worth(ds);
    let mut by_payer: Vec<Vec<usize>> = vec![Vec::new(); ds.payers.len()];
    for (i, l) in ds.lines.iter().enumerate() {
        if let Some(v) = by_payer.get_mut(l.payer as usize) {
            v.push(i);
        }
    }

    let mut rules = Vec::new();
    let mut scratch = Vec::new();
    for (pi, lines) in by_payer.iter().enumerate() {
        let meta = &ds.payers[pi];
        // Reasons this payer uses often enough to learn from.
        let mut counts: HashMap<u32, usize> = HashMap::new();
        for &i in lines {
            for &(k, _) in &tg[i] {
                *counts.entry(k).or_default() += 1;
            }
        }
        let mut reasons: Vec<(u32, usize)> =
            counts.into_iter().filter(|&(_, n)| n >= MIN_K).collect();
        reasons.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        reasons.truncate(25);

        for (carc, _) in reasons {
            let carc_key = ds.carcs.name(carc).to_string();
            // Only lines since the payer last changed how it uses this reason.
            let mut since: Option<NaiveDate> = None;
            let mut window: Option<NaiveDate> = None;
            for d in drifts.iter().filter(|d| {
                is_denial_kind(d)
                    && d.payer_id == meta.key
                    && d.carc.as_deref() == Some(carc_key.as_str())
            }) {
                let (start, active) = match d.resolved_on {
                    Some(r) => (r, false),
                    None => (d.onset, d.direction == "worse"),
                };
                if window.is_none_or(|w| start > w) {
                    window = Some(start);
                    since = active.then_some(start);
                }
            }
            let pop: Vec<usize> = lines
                .iter()
                .copied()
                .filter(|&i| window.is_none_or(|w| ds.lines[i].remit >= w))
                .collect();
            let hit = |i: usize| tg[i].iter().any(|t| t.0 == carc);
            let kk = pop.iter().filter(|&&i| hit(i)).count();
            if kk < MIN_K {
                continue;
            }
            let nn = pop.len();
            let base = rate(kk, nn);

            // Candidate conditions: those common among the denied lines. A
            // rule names what is denied (a code, a family, or any service)
            // and adds up to two conditions on how it was billed.
            let mut fcount: HashMap<Cond, usize> = HashMap::new();
            for &i in pop.iter().filter(|&&i| hit(i)) {
                features(&facts[i], &mut scratch);
                for c in scratch.drain(..) {
                    *fcount.entry(c).or_default() += 1;
                }
            }
            let mut feats: Vec<(Cond, usize)> =
                fcount.into_iter().filter(|&(_, k)| k >= MIN_K).collect();
            feats.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
            let (subj, mut rest): (Vec<_>, Vec<_>) = feats
                .into_iter()
                .partition(|(c, _)| matches!(c, Cond::Code(_) | Cond::Family(_)));
            rest.truncate(MAX_FEATURES);
            let mut subjects: Vec<Option<Cond>> = vec![None];
            subjects.extend(subj.into_iter().take(MAX_SUBJECTS).map(|f| Some(f.0)));
            let conds: Vec<Cond> = rest.into_iter().map(|f| f.0).collect();
            let mut sbits: Vec<Bits> = vec![Bits::new(nn); subjects.len()];
            let mut bits: Vec<Bits> = vec![Bits::new(nn); conds.len()];
            let mut tbits = Bits::new(nn);
            for (j, &i) in pop.iter().enumerate() {
                if hit(i) {
                    tbits.set(j);
                }
                for (c, b) in subjects.iter().zip(sbits.iter_mut()) {
                    if c.as_ref().is_none_or(|c| c.holds(&facts[i])) {
                        b.set(j);
                    }
                }
                for (c, b) in conds.iter().zip(bits.iter_mut()) {
                    if c.holds(&facts[i]) {
                        b.set(j);
                    }
                }
            }

            // Every subject alone, with one condition, and with two.
            let mut seen: HashMap<(usize, Vec<usize>), (usize, usize)> = HashMap::new();
            let mut cands: Vec<Cand> = Vec::new();
            let eval = |subject: usize, feats: Vec<usize>, cover: &Bits| Cand {
                subject,
                feats,
                n: cover.count(),
                k: cover.count_and(&tbits),
            };
            for (si, sb) in sbits.iter().enumerate() {
                cands.push(eval(si, vec![], sb));
                let local: Vec<(usize, Bits)> = bits
                    .iter()
                    .enumerate()
                    .map(|(f, b)| (f, sb.and(b)))
                    .filter(|(_, b)| b.count_and(&tbits) >= MIN_K)
                    .collect();
                for (x, (f, fb)) in local.iter().enumerate() {
                    cands.push(eval(si, vec![*f], fb));
                    for (g, gb) in &local[x + 1..] {
                        cands.push(eval(si, vec![*f, *g], &fb.and(gb)));
                    }
                }
            }
            for c in &cands {
                seen.insert((c.subject, c.feats.clone()), (c.n, c.k));
            }
            let tests = cands.len();

            // Keep rules that are frequent, precise, significant and minimal.
            let mut valid: Vec<(Cand, Bits, f64)> = Vec::new();
            for c in cands {
                let r = rate(c.k, c.n);
                if c.k < MIN_K || r < MIN_RATE || r < base * MIN_LIFT {
                    continue;
                }
                let p = p_value(llr(c.k, c.n, kk, nn), tests);
                if p > MAX_P {
                    continue;
                }
                if !minimal(&c, &seen) {
                    continue;
                }
                let mut cover = sbits[c.subject].clone();
                for &f in &c.feats {
                    cover = cover.and(&bits[f]);
                }
                valid.push((c, cover, p));
            }

            // Greedy cover: each rule must explain denials the earlier ones don't.
            let mut covered = Bits::new(nn);
            let mut picked = 0;
            while picked < MAX_PER_REASON {
                let mut best: Option<(usize, f64)> = None;
                for (vi, (c, cover, _)) in valid.iter().enumerate() {
                    let fresh = cover.and_not(&covered);
                    let n = fresh.count();
                    let k = fresh.count_and(&tbits);
                    if k < MIN_K || rate(k, n) < MIN_RATE {
                        continue;
                    }
                    // Excess denials explained. Near-ties go to simpler
                    // rules, then to a named code over a family or any service.
                    let named = match &subjects[c.subject] {
                        Some(Cond::Code(_)) => 1.0,
                        Some(_) => 0.99,
                        None => 0.95,
                    };
                    let score =
                        (k as f64 - n as f64 * base) * (1.0 - 0.02 * c.feats.len() as f64) * named;
                    if best.is_none_or(|b| score > b.1) {
                        best = Some((vi, score));
                    }
                }
                let Some((vi, _)) = best else { break };
                let (mut c, mut cover, mut p) = valid.swap_remove(vi);
                // Prefer the more specific statement when one more condition
                // keeps nearly every denial and sharpens the rule: it usually
                // names the fix (a missing modifier, too many units).
                loop {
                    let sharper = valid
                        .iter()
                        .enumerate()
                        .filter(|(_, (v, _, _))| {
                            v.subject == c.subject
                                && v.feats.len() == c.feats.len() + 1
                                && c.feats.iter().all(|f| v.feats.contains(f))
                                && v.k as f64 >= c.k as f64 * 0.9
                                && rate(v.k, v.n) > rate(c.k, c.n)
                        })
                        .max_by(|a, b| rate(a.1.0.k, a.1.0.n).total_cmp(&rate(b.1.0.k, b.1.0.n)))
                        .map(|(i, _)| i);
                    let Some(si) = sharper else { break };
                    (c, cover, p) = valid.swap_remove(si);
                }
                for (w, x) in covered.0.iter_mut().zip(&cover.0) {
                    *w |= x;
                }
                picked += 1;
                let rule_conds: Vec<Cond> = subjects[c.subject]
                    .iter()
                    .cloned()
                    .chain(c.feats.iter().map(|&f| conds[f].clone()))
                    .collect();
                if let Some(rule) = describe(
                    ds,
                    &facts,
                    &tg,
                    Ctx {
                        payer: pi,
                        carc,
                        carc_key: &carc_key,
                        since,
                        window,
                        pop: &pop,
                        cover: &cover,
                        base,
                        worth: &worth,
                        as_of,
                        p,
                        drifts,
                    },
                    rule_conds,
                ) {
                    rules.push(rule);
                }
            }
        }
    }

    rules.sort_by(|a, b| {
        b.monthly
            .total_cmp(&a.monthly)
            .then_with(|| b.denied.cmp(&a.denied))
            .then_with(|| a.id.cmp(&b.id))
    });

    let mut book = RuleBook {
        rules,
        denied_12m: 0.0,
        explained_12m: 0.0,
        as_of: Some(as_of),
    };
    let year = as_of - Duration::days(365);
    for (i, l) in ds.lines.iter().enumerate() {
        if l.remit < year {
            continue;
        }
        let payer = &ds.payers[l.payer as usize].key;
        for &(k, amt) in &tg[i] {
            book.denied_12m += amt;
            if book
                .explain(payer, ds.carcs.name(k), l.remit, &facts[i])
                .is_some()
            {
                book.explained_12m += amt;
            }
        }
    }
    book.denied_12m = round2(book.denied_12m);
    book.explained_12m = round2(book.explained_12m);
    book
}

/// Each condition must separate: the lines it leaves out (that meet every
/// other condition) must be denied clearly less often.
fn minimal(c: &Cand, seen: &HashMap<(usize, Vec<usize>), (usize, usize)>) -> bool {
    let r = rate(c.k, c.n);
    for skip in 0..c.feats.len() {
        let rest: Vec<usize> = c
            .feats
            .iter()
            .enumerate()
            .filter(|&(j, _)| j != skip)
            .map(|(_, &f)| f)
            .collect();
        let Some(&(n, k)) = seen.get(&(c.subject, rest)) else {
            return false;
        };
        let (nx, kx) = (n - c.n, k - c.k);
        if nx < 5 {
            return false;
        }
        let rx = rate(kx, nx);
        if r - rx < (0.12f64).max(r * 0.4) {
            return false;
        }
    }
    true
}

struct Ctx<'a> {
    payer: usize,
    carc: u32,
    carc_key: &'a str,
    since: Option<NaiveDate>,
    window: Option<NaiveDate>,
    pop: &'a [usize],
    cover: &'a Bits,
    base: f64,
    worth: &'a [f64],
    as_of: NaiveDate,
    p: f64,
    drifts: &'a [Drift],
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn describe(
    ds: &Dataset,
    facts: &[Facts],
    tg: &[Vec<(u32, f64)>],
    cx: Ctx,
    mut conds: Vec<Cond>,
) -> Option<Rule> {
    conds.sort_by(|a, b| a.order().cmp(&b.order()).then(a.cmp(b)));
    let meta = &ds.payers[cx.payer];
    let amount_of = |i: usize| tg[i].iter().find(|t| t.0 == cx.carc).map_or(0.0, |t| t.1);
    let matched: Vec<usize> = cx
        .pop
        .iter()
        .enumerate()
        .filter(|&(j, _)| cx.cover.get(j))
        .map(|(_, &i)| i)
        .collect();
    let denied: Vec<usize> = matched
        .iter()
        .copied()
        .filter(|&i| amount_of(i) > 0.0)
        .collect();
    let first_seen = denied.iter().map(|&i| ds.lines[i].remit).min()?;
    let last_seen = denied.iter().map(|&i| ds.lines[i].remit).max()?;
    // A pattern the payer no longer shows is history, not a rule.
    if last_seen < cx.as_of - Duration::days(120) {
        return None;
    }
    let n = matched.len();
    let k = denied.len();
    let r = rate(k, n);
    let denied_amount: f64 = denied.iter().map(|&i| amount_of(i)).sum();
    let lost: f64 = denied.iter().map(|&i| cx.worth[i]).sum();
    let rest_k = cx.pop.iter().filter(|&&i| amount_of(i) > 0.0).count() - k;
    let rest = Tally {
        label: format!("Everything else from {}", meta.name),
        n: cx.pop.len() - n,
        k: rest_k,
        rate: rate(rest_k, cx.pop.len() - n),
    };

    let start = cx.window.unwrap_or_else(|| {
        cx.pop
            .iter()
            .map(|&i| ds.lines[i].remit)
            .min()
            .unwrap_or(cx.as_of)
    });
    let span_from = (cx.as_of - Duration::days(182)).max(start);
    let span_days = ((cx.as_of - span_from).num_days() + 1).max(28) as f64;
    let in_span: f64 = denied
        .iter()
        .filter(|&&i| ds.lines[i].remit >= span_from)
        .map(|&i| cx.worth[i])
        .sum();
    let monthly = in_span / span_days * 30.44;

    let recent_from = cx.as_of - Duration::days(90);
    let rn = matched
        .iter()
        .filter(|&&i| ds.lines[i].remit >= recent_from)
        .count();
    let rk = denied
        .iter()
        .filter(|&&i| ds.lines[i].remit >= recent_from)
        .count();

    let tally = |label: String, set: &mut dyn Iterator<Item = usize>| {
        let (mut n, mut k) = (0, 0);
        for i in set {
            n += 1;
            if amount_of(i) > 0.0 {
                k += 1;
            }
        }
        Tally {
            label,
            n,
            k,
            rate: rate(k, n),
        }
    };
    let holds_all = |i: usize, skip: Option<usize>| {
        conds
            .iter()
            .enumerate()
            .all(|(j, c)| Some(j) == skip || c.holds(&facts[i]))
    };

    // The same subject at this payer, outside the rule.
    let subject = conds
        .iter()
        .position(|c| matches!(c, Cond::Code(_) | Cond::Family(_)));
    let contrast = match subject {
        Some(si) if conds.len() > 1 => {
            let label = match &conds[si] {
                Cond::Code(c) => format!("Other {c} lines from {}", meta.name),
                Cond::Family(f) => format!("Other {} from {}", family_text(f), meta.name),
                _ => unreachable!(),
            };
            let t = tally(
                label,
                &mut cx
                    .pop
                    .iter()
                    .copied()
                    .filter(|&i| conds[si].holds(&facts[i]) && !holds_all(i, None)),
            );
            (t.n >= 10).then_some(t)
        }
        _ => None,
    };

    // The same conditions at other payers, over the same dates.
    let (mut on, mut ok) = (0usize, 0usize);
    for (i, l) in ds.lines.iter().enumerate() {
        if l.payer as usize == cx.payer || cx.window.is_some_and(|w| l.remit < w) {
            continue;
        }
        if holds_all(i, None) {
            on += 1;
            if tg[i].iter().any(|t| t.0 == cx.carc) {
                ok += 1;
            }
        }
    }
    let others = (on >= 20).then(|| Tally {
        label: "The same lines at other payers".into(),
        n: on,
        k: ok,
        rate: rate(ok, on),
    });

    // What the paid claims did differently.
    let mut fix = None;
    for (j, c) in conds.iter().enumerate() {
        let t = match c {
            Cond::Lacks(m) => tally(
                format!("With {}", mod_text(m)),
                &mut cx
                    .pop
                    .iter()
                    .copied()
                    .filter(|&i| holds_all(i, Some(j)) && facts[i].mods.iter().any(|x| x == m)),
            ),
            Cond::Units(u) if *u > 1 => tally(
                format!("At {} or fewer units", u - 1),
                &mut cx
                    .pop
                    .iter()
                    .copied()
                    .filter(|&i| holds_all(i, Some(j)) && facts[i].units < *u as f64),
            ),
            Cond::Lag(d) => tally(
                format!("Decided within {d} days of service"),
                &mut cx.pop.iter().copied().filter(|&i| {
                    holds_all(i, Some(j)) && facts[i].lag.is_some_and(|x| x < *d as i64)
                }),
            ),
            _ => continue,
        };
        if t.n >= 5 && t.rate <= r / 3.0 {
            fix = Some(t);
            break;
        }
    }
    if fix.is_none() {
        // A modifier the paid lines carried.
        let mut mods: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
        for &i in &matched {
            for m in &facts[i].mods {
                let e = mods.entry(m.as_str()).or_default();
                e.0 += 1;
                if amount_of(i) > 0.0 {
                    e.1 += 1;
                }
            }
        }
        fix = mods
            .into_iter()
            .filter(|&(_, (mn, mk))| mn >= 5 && rate(mk, mn) <= r / 3.0)
            .max_by_key(|&(_, (mn, _))| mn)
            .map(|(m, (mn, mk))| Tally {
                label: format!("With {}", mod_text(m)),
                n: mn,
                k: mk,
                rate: rate(mk, mn),
            });
    }

    let (g, reason) = cx.carc_key.split_once('-').unwrap_or(("", cx.carc_key));
    let cat = codes::denial_category(g, reason).unwrap_or_else(|| codes::category("other"));
    let (headline, parts) = headline(&meta.name, cx.carc_key, cx.since, &conds);
    let action = action_for(&conds, cat, &meta.name);

    let drift = cx
        .drifts
        .iter()
        .filter(|d| {
            is_denial_kind(d)
                && d.direction == "worse"
                && d.payer_id == meta.key
                && d.carc.as_deref() == Some(cx.carc_key)
                && d.code.as_deref().is_none_or(|dc| {
                    dc == "ALL" || conds.iter().any(|c| matches!(c, Cond::Code(x) if x == dc))
                })
        })
        .max_by_key(|d| d.onset)
        .map(|d| d.id.clone());

    let mut recent: Vec<usize> = denied.clone();
    recent.sort_by_key(|&i| std::cmp::Reverse((ds.lines[i].remit, i)));
    let examples = recent
        .iter()
        .take(6)
        .map(|&i| {
            let l = &ds.lines[i];
            let c = &ds.claims[l.claim as usize];
            RuleExample {
                claim: c.pcn.clone(),
                icn: c.payer_claim_id.clone(),
                dos: l.dos,
                remit: l.remit,
                code: ds.codes.name(l.code).to_string(),
                mods: l.modifiers.clone(),
                units: l.units,
                billed: round2(l.charge),
                denied: round2(amount_of(i)),
            }
        })
        .collect();

    let window_text = match cx.window {
        Some(w) => format!(
            "lines decided since {}, when this payer last changed how it uses {}",
            crate::detect::fmt_date(w),
            cx.carc_key
        ),
        None => "every line in the data".into(),
    };
    let vs = if rest.rate > 0.0 {
        let x = r / rest.rate;
        format!(
            "against {:.1}% of the payer's other lines ({}× as often)",
            rest.rate * 100.0,
            if x >= 10.0 {
                format!("{x:.0}")
            } else {
                format!("{x:.1}")
            }
        )
    } else {
        "while none of the payer's other lines were".to_string()
    };
    let kept = if conds.len() > 1 {
        " Each condition was kept only because the lines it leaves out are denied clearly less often."
    } else {
        ""
    };
    let p_text = if cx.p < 1e-12 {
        "p < 10⁻¹²".to_string()
    } else {
        format!("p = {:.1e}", cx.p)
    };
    let method = format!(
        "Searched combinations of code, code family, codes billed alongside, modifiers, units and days to decision over {} lines from {} ({window_text}). This one matches {} lines, {:.0}% denied with {}, {vs}. Significance: {p_text}, corrected for every combination tried.{kept}",
        crate::detect::fmt_int(cx.pop.len() as f64),
        meta.name,
        crate::detect::fmt_int(n as f64),
        r * 100.0,
        cx.carc_key,
    );

    let id = format!(
        "{}|{}|{}",
        meta.key,
        cx.carc_key,
        conds.iter().map(Cond::key).collect::<Vec<_>>().join(",")
    );
    Some(Rule {
        id,
        payer_id: meta.key.clone(),
        payer: meta.name.clone(),
        carc: cx.carc_key.to_string(),
        carc_label: codes::carc_label(reason),
        category: cat.id,
        conditions: conds
            .iter()
            .map(|c| RuleCond {
                kind: c.kind(),
                value: c.value(),
                label: c.label(),
            })
            .collect(),
        headline,
        headline_parts: parts,
        scope: scope_text(&conds),
        since: cx.since,
        matched: n,
        denied: k,
        rate: r,
        lift: r / cx.base.max(1e-9),
        p_value: cx.p,
        base_rate: cx.base,
        rest,
        denied_amount: round2(denied_amount),
        lost: round2(lost),
        monthly: round2(monthly),
        first_seen,
        last_seen,
        recent: Tally {
            label: "Last 90 days".into(),
            n: rn,
            k: rk,
            rate: rate(rk, rn),
        },
        contrast,
        others,
        fix,
        action,
        method,
        examples,
        drift,
        conds,
    })
}

fn headline(
    payer: &str,
    carc: &str,
    since: Option<NaiveDate>,
    conds: &[Cond],
) -> (String, Vec<Part>) {
    let mut parts: Vec<Part> = Vec::new();
    let mut text = |k: &'static str, t: String| parts.push(Part { k, t });
    if let Some(s) = since {
        text("text", "Since ".into());
        text("date", crate::detect::fmt_date(s));
        text("text", ", ".into());
    }
    text("payer", payer.to_string());
    text("text", " denies ".into());
    match conds
        .iter()
        .find(|c| matches!(c, Cond::Code(_) | Cond::Family(_)))
    {
        Some(Cond::Code(c)) => text("code", c.clone()),
        Some(Cond::Family(f)) => text("text", family_text(f).into()),
        _ => text("text", "services".into()),
    }
    text("text", " with ".into());
    text("carc", carc.to_string());
    let billed: Vec<&Cond> = conds
        .iter()
        .filter(|c| {
            matches!(
                c,
                Cond::With(_) | Cond::Units(_) | Cond::Mod(_) | Cond::Lacks(_)
            )
        })
        .collect();
    if !billed.is_empty() {
        text("text", " when billed".into());
        for c in billed {
            match c {
                Cond::With(w) => {
                    text("text", " with ".into());
                    text("code", w.clone());
                }
                Cond::Units(u) => text("text", format!(" at {u} or more units")),
                Cond::Mod(m) => text("text", format!(" with {}", mod_text(m))),
                Cond::Lacks(m) => text("text", format!(" without {}", mod_text(m))),
                _ => {}
            }
        }
    }
    if let Some(Cond::Lag(d)) = conds.iter().find(|c| matches!(c, Cond::Lag(_))) {
        text(
            "text",
            format!(" when decided {d} or more days after the service"),
        );
    }
    text("text", ".".into());
    let s = parts.iter().map(|p| p.t.as_str()).collect::<String>();
    (s, parts)
}

/// What the rule covers, as a phrase: "97110 billed with 97140 without
/// modifier 59", "Office visits billed with 20610 without modifier 25".
fn scope_text(conds: &[Cond]) -> String {
    let mut s = match conds
        .iter()
        .find(|c| matches!(c, Cond::Code(_) | Cond::Family(_)))
    {
        Some(Cond::Code(c)) => c.clone(),
        Some(Cond::Family(f)) => {
            let t = family_text(f);
            t[..1].to_uppercase() + &t[1..]
        }
        _ => "Any service".into(),
    };
    let mut billed = false;
    for c in conds {
        let part = match c {
            Cond::With(w) => format!(" with {w}"),
            Cond::Mod(m) => format!(" with {}", mod_text(m)),
            Cond::Lacks(m) => format!(" without {}", mod_text(m)),
            Cond::Units(u) => {
                s.push_str(&format!(" at {u} or more units"));
                continue;
            }
            Cond::Lag(d) => {
                s.push_str(&format!(", decided {d}+ days after the service"));
                continue;
            }
            _ => continue,
        };
        if !billed {
            s.push_str(" billed");
            billed = true;
        }
        s.push_str(&part);
    }
    s
}

fn action_for(conds: &[Cond], cat: &codes::DenialCategory, payer: &str) -> String {
    let subject = match conds
        .iter()
        .find(|c| matches!(c, Cond::Code(_) | Cond::Family(_)))
    {
        Some(Cond::Code(c)) => c.clone(),
        Some(Cond::Family(f)) => family_text(f).trim_end_matches('s').to_string(),
        _ => "the service".into(),
    };
    let with: Vec<&str> = conds
        .iter()
        .filter_map(|c| match c {
            Cond::With(w) => Some(w.as_str()),
            _ => None,
        })
        .collect();
    let with_text = if with.is_empty() {
        String::new()
    } else {
        format!(" billed with {}", with.join(" and "))
    };
    for c in conds {
        match c {
            Cond::Lacks(m) if m == "59" => {
                return format!(
                    "When {subject}{with_text} was a separate service (its own time block or body area), add modifier 59 or XE, XP, XS or XU and document why. If it wasn't separate, don't bill it to {payer}."
                );
            }
            Cond::Lacks(m) if m == "25" => {
                return format!(
                    "Add modifier 25 to the {subject}{with_text} when the visit was significant and separately identifiable, with notes that show it. Otherwise leave the visit off the claim."
                );
            }
            Cond::Lacks(m) => {
                return format!(
                    "Before the claim goes out, add modifier {m} to {subject}{with_text} when it applies."
                );
            }
            Cond::Units(u) => {
                return format!(
                    "Bill {subject} to {payer} at no more than {} units, or get approval for more before the visit and send the notes that support it.",
                    u - 1
                );
            }
            Cond::Lag(d) => {
                return format!(
                    "Get claims to {payer} sooner: these were decided {d}+ days after the service. Check the filing limit and keep proof of the first submission."
                );
            }
            _ => {}
        }
    }
    if cat.id == "auth" {
        return format!(
            "Get prior authorization from {payer} for {subject} before scheduling, and put the number on the claim."
        );
    }
    if cat.id == "noncovered" {
        return format!(
            "{payer} doesn't cover {subject}. Tell patients before the service and have them sign a waiver, or use a covered alternative."
        );
    }
    format!("{}. {}", cat.action, cat.detail)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detect::Config;

    #[test]
    fn x_modifiers_count_as_59_and_conditions_hold() {
        let f = Facts {
            code: "97110".into(),
            mods: vec![norm_mod("gp"), norm_mod("XS")],
            units: 4.0,
            with: vec!["97140".into()],
            lag: Some(95),
        };
        assert_eq!(f.mods, vec!["GP", "59"]);
        assert!(Cond::Mod("59".into()).holds(&f));
        assert!(!Cond::Lacks("59".into()).holds(&f));
        assert!(Cond::Lacks("25".into()).holds(&f));
        assert!(Cond::Family("therapy").holds(&f));
        assert!(!Cond::Family("em").holds(&f));
        assert!(Cond::Units(4).holds(&f) && !Cond::Units(5).holds(&f));
        assert!(Cond::Lag(90).holds(&f) && !Cond::Lag(120).holds(&f));
        assert!(Cond::With("97140".into()).holds(&f));
        assert_eq!(family_of("99214"), Some("em"));
        assert_eq!(family_of("99281"), None);
    }

    #[test]
    fn demo_rules_find_the_planted_patterns() {
        let ds = crate::synth::demo_dataset(835);
        let first = ds.first_pass();
        let drifts = crate::detect::detect(&ds, &Config::default());
        let book = mine(&first, &drifts);
        let names = || book.rules.iter().map(|r| &r.headline).collect::<Vec<_>>();
        let find = |payer: &str, carc: &str| {
            book.rules
                .iter()
                .find(|r| r.payer_id == payer && r.carc == carc)
                .unwrap_or_else(|| panic!("no {payer} {carc} rule in {:#?}", names()))
        };
        let code = |c: &str| Cond::Code(c.into());

        let nw = find("NWHLT", "CO-151");
        assert_eq!(nw.conds, vec![code("97110"), Cond::Units(4)]);
        let fix = nw.fix.as_ref().expect("units fix");
        assert!(fix.n > 500 && fix.rate < 0.02, "{fix:?}");
        assert!(nw.action.contains("no more than 3 units"));

        let au = find("AURHP", "CO-97");
        assert_eq!(
            au.conds,
            vec![
                Cond::Family("em"),
                Cond::With("20610".into()),
                Cond::Lacks("25".into())
            ]
        );
        assert!(au.fix.as_ref().is_some_and(|f| f.rate < 0.05));

        let td = find("TDWMC", "CO-96");
        assert_eq!(td.conds, vec![code("J3301")]);
        assert!(td.others.as_ref().is_some_and(|o| o.rate < 0.05));

        let mr = find("MRDN1", "CO-97");
        assert_eq!(
            mr.conds,
            vec![
                code("97110"),
                Cond::With("97140".into()),
                Cond::Lacks("59".into())
            ]
        );
        assert_eq!(mr.since, Some(crate::synth::planted::meridian_co97()));
        assert!(mr.drift.is_some() && mr.action.contains("modifier 59"));

        let cb = find("CBLT2", "CO-197");
        assert_eq!(cb.conds, vec![code("73721")]);
        assert!(cb.since.is_some() && cb.drift.is_some());

        // Nothing from the episodes that ended, and nothing from noise.
        assert_eq!(book.rules.len(), 5, "{:#?}", names());
        assert!(book.explained_12m > 0.0 && book.explained_12m < book.denied_12m);
        for r in &book.rules {
            assert!(r.rate > r.rest.rate * 5.0 && r.p_value < MAX_P);
            assert!(r.monthly > 0.0 && r.lost <= r.denied_amount + 0.01);
            assert!(!r.examples.is_empty() && r.recent.n > 0);
        }
    }
}
