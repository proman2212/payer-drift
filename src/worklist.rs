//! The denial worklist: every denied or partly denied claim, why it was
//! denied, who usually works that kind of denial, what it is worth, and
//! whether a later remittance already settled it.
//!
//! Outcomes are read from the remittances themselves. When the payer
//! decides the same service line again (a corrected claim, an appeal
//! decision, a reprocessing), the later decision says whether the denial
//! was recovered or upheld. Nothing about a claim's status is guessed.

use crate::codes::{self, DenialCategory};
use crate::detect::Drift;
use crate::model::{Dataset, Line, line_anchor};
use chrono::{Duration, NaiveDate};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};

/// Denials newer than this have not had time to be worked, so they are left
/// out when measuring how often a payer's denials get recovered.
const SETTLE_DAYS: i64 = 60;
/// Weight of the default recovery rate, in denials, when blending it with a
/// payer's own history.
const PRIOR_WEIGHT: f64 = 8.0;

#[derive(Serialize)]
pub struct Worklist {
    pub items: Vec<DenialItem>,
    pub categories: &'static [DenialCategory],
    pub reasons: BTreeMap<String, ReasonInfo>,
    pub remarks: BTreeMap<String, &'static str>,
    pub codes: BTreeMap<String, String>,
    pub history: Vec<RecoveryRate>,
    pub as_of: Option<NaiveDate>,
}

#[derive(Serialize)]
pub struct ReasonInfo {
    pub label: &'static str,
    pub group: &'static str,
    pub category: &'static str,
}

#[derive(Serialize)]
pub struct DenialItem {
    /// Stable across reloads: payer, claim number and decision date.
    pub key: String,
    pub payer_id: String,
    pub claim: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub icn: String,
    /// Date of the remittance that carried the denial.
    pub on: NaiveDate,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dos: Option<NaiveDate>,
    pub billed: f64,
    pub paid: f64,
    pub denied: f64,
    pub category: &'static str,
    pub reason: String,
    /// The denied lines.
    pub lines: Vec<DenialLine>,
    /// The claim's other lines, as (code, modifiers, paid): context such as
    /// which code a bundled service was billed with.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub also: Vec<(String, String, f64)>,
    /// Estimated chance the denied amount is recovered if worked.
    pub likely: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outcome: Option<Outcome>,
    /// The drift this denial is part of, when it matches one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drift: Option<String>,
    /// This decision is itself a re-decision: a resubmission or appeal that
    /// was denied again.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub repeat: bool,
    /// The payer rule this denial matches, from `rules`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule: Option<String>,
}

#[derive(Serialize)]
pub struct DenialLine {
    pub code: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub mods: String,
    #[serde(skip_serializing_if = "is_one")]
    pub units: f64,
    pub billed: f64,
    #[serde(skip_serializing_if = "is_zero")]
    pub paid: f64,
    pub denied: f64,
    /// Denial reasons on the line as (`GROUP-REASON`, amount).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub reasons: Vec<(String, f64)>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub remarks: Vec<String>,
}

#[derive(Serialize)]
pub struct Outcome {
    /// recovered, partial, denied_again or original_paid
    pub kind: &'static str,
    pub on: NaiveDate,
    pub amount: f64,
    /// For denied_again: the key of the later denial.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
}

#[derive(Serialize)]
pub struct RecoveryRate {
    pub payer_id: String,
    pub category: &'static str,
    /// Settled first-time denials (old enough to have been worked).
    pub denied: usize,
    pub recovered: usize,
}

/// The denied amount on a line and its denial reasons. A line can be
/// partly denied (paid, with a denial reason on part of the charge).
pub(crate) fn denial_of(ds: &Dataset, l: &Line) -> (f64, Vec<(String, f64)>) {
    let mut reasons = Vec::new();
    for &(k, amt) in &l.adj {
        let key = ds.carcs.name(k);
        let (g, r) = key.split_once('-').unwrap_or(("", key));
        if codes::denial_category(g, r).is_some() && amt > 0.0 {
            reasons.push((key.to_string(), amt));
        }
    }
    let mut denied: f64 = reasons.iter().map(|r| r.1).sum();
    if l.denied && reasons.is_empty() {
        // Denied with no reason on the line (claim status 4 only).
        denied = (l.charge - l.paid).max(0.0);
        reasons.push(("OA-0".to_string(), denied));
    }
    reasons.sort_by(|a, b| b.1.total_cmp(&a.1));
    (denied, reasons)
}

/// What identifies one service line across decisions.
type LineKey<'a> = (u16, &'a str, u32, i64);

fn line_key<'a>(ds: &'a Dataset, l: &Line) -> LineKey<'a> {
    let pcn = ds.claims[l.claim as usize].pcn.as_str();
    (l.payer, pcn, l.code, line_anchor(l))
}

pub fn build(ds: &Dataset, drifts: &[Drift], rules: &crate::rules::RuleBook) -> Worklist {
    let as_of = ds.last_date();
    let ranges = ds.claim_ranges();
    let repeat = ds.readjudicated();

    // Every decision on every service line, in date order.
    let mut decisions: HashMap<LineKey, Vec<(NaiveDate, usize)>> = HashMap::new();
    for (i, l) in ds.lines.iter().enumerate() {
        decisions
            .entry(line_key(ds, l))
            .or_default()
            .push((l.remit, i));
    }
    for v in decisions.values_mut() {
        v.sort();
    }

    let mut order: Vec<usize> = (0..ds.claims.len()).collect();
    order.sort_by_key(|&i| (ds.claims[i].remit, i));

    let mut keys_seen: HashMap<String, usize> = HashMap::new();
    let mut claim_key: HashMap<usize, String> = HashMap::new();
    let mut items = Vec::new();
    let mut item_lines: Vec<Vec<usize>> = Vec::new();
    for &ci in &order {
        let c = &ds.claims[ci];
        let (s0, s1) = ranges[ci];
        let mut lines = Vec::new();
        let mut also = Vec::new();
        let mut denied_idx = Vec::new();
        let mut total = 0.0;
        let mut primary: Option<(f64, String)> = None;
        for (j, l) in ds.lines[s0..s1].iter().enumerate() {
            let (denied, reasons) = denial_of(ds, l);
            let code = ds.codes.name(l.code).to_string();
            if denied < 0.5 {
                also.push((code, l.modifiers.clone(), round2(l.paid)));
                continue;
            }
            total += denied;
            if primary.as_ref().is_none_or(|p| reasons[0].1 > p.0) {
                primary = Some((reasons[0].1, reasons[0].0.clone()));
            }
            denied_idx.push(s0 + j);
            lines.push(DenialLine {
                code,
                mods: l.modifiers.clone(),
                units: l.units,
                billed: round2(l.charge),
                paid: round2(l.paid),
                denied: round2(denied),
                reasons: reasons.into_iter().map(|(k, a)| (k, round2(a))).collect(),
                remarks: l.remarks.clone(),
            });
        }
        let Some((_, reason)) = primary else {
            continue;
        };
        let payer = &ds.payers[c.payer as usize];
        let base = format!("{}|{}|{}", payer.key, c.pcn, c.remit);
        let n = keys_seen.entry(base.clone()).or_default();
        *n += 1;
        let key = if *n == 1 { base } else { format!("{base}#{n}") };
        claim_key.insert(ci, key.clone());
        let (g, r) = reason.split_once('-').unwrap_or(("", &reason));
        let category = codes::denial_category(g, r).map_or("other", |c| c.id);
        items.push(DenialItem {
            key,
            payer_id: payer.key.clone(),
            claim: c.pcn.clone(),
            icn: c.payer_claim_id.clone(),
            on: c.remit,
            dos: c.dos,
            billed: round2(c.charge),
            paid: round2(c.paid),
            denied: round2(total),
            category,
            reason,
            lines,
            also,
            likely: 0.0,
            outcome: None,
            drift: None,
            repeat: repeat[ci],
            rule: None,
        });
        item_lines.push(denied_idx);
    }

    // The payer rule each denial matches, if any.
    if !rules.rules.is_empty() {
        let facts = crate::rules::facts_for(ds);
        for (item, idx) in items.iter_mut().zip(&item_lines) {
            'found: for (dl, &i) in item.lines.iter().zip(idx) {
                for (reason, _) in &dl.reasons {
                    if let Some(r) = rules.explain(&item.payer_id, reason, item.on, &facts[i]) {
                        item.rule = Some(r.id.clone());
                        break 'found;
                    }
                }
            }
        }
    }

    // Outcomes: the next decision on each denied line.
    for (item, idx) in items.iter_mut().zip(&item_lines) {
        let c = &ds.claims[ds.lines[idx[0]].claim as usize];
        let (mut decided, mut denied_lines, mut paid_lines) = (0, 0, 0);
        let (mut recovered, mut last) = (0.0, None::<NaiveDate>);
        let mut next = None;
        let mut original_paid = None;
        for l in idx.iter().map(|&i| &ds.lines[i]) {
            denied_lines += 1;
            let hist = &decisions[&line_key(ds, l)];
            let later = hist.iter().find(|(d, _)| *d > c.remit);
            if item.category == "duplicate" {
                if let Some(&(d, li)) = hist
                    .iter()
                    .find(|(d, li)| *d < c.remit && ds.lines[*li].paid > 0.0)
                {
                    original_paid = Some((d, ds.lines[li].paid));
                }
            }
            let Some(&(d, li)) = later else { continue };
            decided += 1;
            last = Some(last.map_or(d, |x: NaiveDate| x.max(d)));
            let nl = &ds.lines[li];
            if nl.paid > 0.0 {
                paid_lines += 1;
                recovered += nl.paid;
            } else if next.is_none() {
                next = claim_key.get(&(nl.claim as usize)).cloned();
            }
        }
        item.outcome = if let Some((d, amt)) = original_paid.filter(|_| decided == 0) {
            Some(Outcome {
                kind: "original_paid",
                on: d,
                amount: round2(amt),
                next: None,
            })
        } else if paid_lines > 0 {
            Some(Outcome {
                kind: if paid_lines == denied_lines {
                    "recovered"
                } else {
                    "partial"
                },
                on: last.unwrap_or(c.remit),
                amount: round2(recovered),
                next: None,
            })
        } else if decided > 0 {
            Some(Outcome {
                kind: "denied_again",
                on: last.unwrap_or(c.remit),
                amount: 0.0,
                next,
            })
        } else {
            None
        };
    }

    // How often each payer's denials of each kind were recovered.
    let mut hist: BTreeMap<(String, &'static str), (usize, usize)> = BTreeMap::new();
    if let Some(end) = as_of {
        let settled = end - Duration::days(SETTLE_DAYS);
        for it in items.iter().filter(|it| !it.repeat && it.on <= settled) {
            let e = hist.entry((it.payer_id.clone(), it.category)).or_default();
            e.0 += 1;
            if it
                .outcome
                .as_ref()
                .is_some_and(|o| o.kind == "recovered" || o.kind == "partial")
            {
                e.1 += 1;
            }
        }
    }
    for it in &mut items {
        let base = codes::category(it.category).base;
        let (n, k) = hist
            .get(&(it.payer_id.clone(), it.category))
            .copied()
            .unwrap_or((0, 0));
        let mut p = (k as f64 + base * PRIOR_WEIGHT) / (n as f64 + PRIOR_WEIGHT);
        if it.repeat {
            // Denied again after a resubmission or appeal: harder to win.
            p *= 0.6;
        }
        if matches!(&it.outcome, Some(o) if o.kind == "original_paid") {
            p = 0.02;
        }
        it.likely = (p * 1000.0).round() / 1000.0;
    }

    // Link each denial to the drift it is part of.
    for it in &mut items {
        it.drift = drifts
            .iter()
            .filter(|d| {
                d.payer_id == it.payer_id
                    && matches!(d.kind, "denial_spike" | "new_code" | "adjustment_spike")
                    && d.onset <= it.on
                    && d.resolved_on.is_none_or(|r| it.on <= r)
            })
            .find(|d| {
                it.lines.iter().any(|l| {
                    d.code.as_deref().is_some_and(|c| c == "ALL" || c == l.code)
                        && l.reasons
                            .iter()
                            .any(|(k, _)| d.carc.as_deref() == Some(k.as_str()))
                })
            })
            .map(|d| d.id.clone());
    }

    let mut reasons = BTreeMap::new();
    let mut remarks = BTreeMap::new();
    let mut code_labels = BTreeMap::new();
    for it in &items {
        for l in &it.lines {
            let label = codes::procedure_label(&l.code);
            if !label.is_empty() {
                code_labels.entry(l.code.clone()).or_insert(label);
            }
            for (k, _) in &l.reasons {
                reasons.entry(k.clone()).or_insert_with(|| {
                    let (g, r) = k.split_once('-').unwrap_or(("", k));
                    ReasonInfo {
                        label: if r == "0" {
                            "Denied with no reason code on the line"
                        } else {
                            codes::carc_label(r)
                        },
                        group: codes::group_label(g),
                        category: codes::denial_category(g, r).map_or("other", |c| c.id),
                    }
                });
            }
            for rc in &l.remarks {
                remarks
                    .entry(rc.clone())
                    .or_insert_with(|| codes::rarc_label(rc));
            }
        }
    }
    items.sort_by(|a, b| b.on.cmp(&a.on).then_with(|| a.key.cmp(&b.key)));

    Worklist {
        items,
        categories: codes::CATEGORIES,
        reasons,
        remarks,
        codes: code_labels,
        history: hist
            .into_iter()
            .map(|((payer_id, category), (denied, recovered))| RecoveryRate {
                payer_id,
                category,
                denied,
                recovered,
            })
            .collect(),
        as_of,
    }
}

fn is_one(v: &f64) -> bool {
    *v == 1.0
}

fn is_zero(v: &f64) -> bool {
    *v == 0.0
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::era::parse_835;

    fn remit(date: &str, claims: &str) -> String {
        format!(
            "ISA*00*{:10}*00*{:10}*ZZ*{:<15}*ZZ*{:<15}*260101*0600*^*00501*000000001*0*P*:~\
             ST*835*0001~BPR*I*0*C*ACH************{date}~TRN*1*X*1~N1*PR*TEST PLAN*XV*TP1~\
             LX*1~{claims}SE*1*0001~IEA*1*000000001~",
            "", "", "P", "R"
        )
    }

    fn dataset(files: &[String]) -> Dataset {
        let mut ds = Dataset::new("test");
        for (i, f) in files.iter().enumerate() {
            ds.add_file(&format!("f{i}"), f.len(), parse_835(f).expect("parses"));
        }
        ds
    }

    #[test]
    fn tracks_recovery_and_repeat_denials() {
        let denied = "CLP*A1*4*100*0**12*X1~SVC*HC:97110*100*0**1~DTM*472*20260105~CAS*CO*197*100~\
                      CLP*B2*4*80*0**12*X2~SVC*HC:73721*80*0**1~DTM*472*20260106~CAS*CO*16*80~LQ*HE*M51~";
        let later = "CLP*A1*1*100*70**12*X3~SVC*HC:97110*100*70**1~DTM*472*20260105~CAS*CO*45*30~\
                     CLP*B2*4*80*0**12*X4~SVC*HC:73721*80*0**1~DTM*472*20260106~CAS*CO*16*80~";
        let ds = dataset(&[remit("20260120", denied), remit("20260301", later)]);
        let wl = build(&ds, &[], &crate::rules::RuleBook::default());
        assert_eq!(wl.items.len(), 3, "two denials and one repeat denial");
        let a1 = wl.items.iter().find(|i| i.claim == "A1").unwrap();
        assert_eq!(a1.category, "auth");
        let o = a1.outcome.as_ref().unwrap();
        assert_eq!((o.kind, o.amount), ("recovered", 70.0));
        let b2: Vec<_> = wl.items.iter().filter(|i| i.claim == "B2").collect();
        let first = b2.iter().find(|i| !i.repeat).unwrap();
        let again = b2.iter().find(|i| i.repeat).unwrap();
        assert_eq!(first.category, "info");
        let o = first.outcome.as_ref().unwrap();
        assert_eq!(o.kind, "denied_again");
        assert_eq!(o.next.as_deref(), Some(again.key.as_str()));
        assert!(again.outcome.is_none());
        assert!(again.likely < first.likely);
        // Detection only sees the first decision on each line.
        assert_eq!(ds.first_pass().claims.len(), 2);
    }

    #[test]
    fn partial_denials_and_routine_codes() {
        let claims = "CLP*C3*1*300*120**12*X5~\
                      SVC*HC:97110*200*120**2~DTM*472*20260105~CAS*CO*45*30~CAS*CO*151*50~\
                      SVC*HC:97140*100*0**1~DTM*472*20260105~CAS*CO*97*100~LQ*HE*M15~\
                      CLP*D4*1*100*80**12*X6~SVC*HC:99213*100*80**1~DTM*472*20260105~CAS*CO*45*20~";
        let ds = dataset(&[remit("20260120", claims)]);
        let wl = build(&ds, &[], &crate::rules::RuleBook::default());
        assert_eq!(
            wl.items.len(),
            1,
            "a paid claim with only CO-45 is not a denial"
        );
        let it = &wl.items[0];
        assert_eq!(it.denied, 150.0);
        assert_eq!(it.lines.len(), 2);
        assert_eq!(it.paid, 120.0);
        assert_eq!((it.reason.as_str(), it.category), ("CO-97", "coding"));
        assert_eq!(it.lines[0].denied, 50.0);
        assert_eq!(
            wl.remarks.get("M15").copied(),
            Some(codes::rarc_label("M15"))
        );
    }
}
