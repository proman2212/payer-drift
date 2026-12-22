//! Flattened facts table built from parsed remittances. Every service line
//! becomes one `Line`; strings that repeat (procedure codes, adjustment keys)
//! are interned so series can be grouped with integer keys.

use crate::codes::is_routine;
use crate::era::{ParseOutcome, Remittance};
use chrono::{Datelike, NaiveDate};
use std::collections::HashMap;

#[derive(Debug, Default, Clone)]
pub struct Interner {
    map: HashMap<String, u32>,
    names: Vec<String>,
}

impl Interner {
    pub fn id(&mut self, s: &str) -> u32 {
        if let Some(&i) = self.map.get(s) {
            return i;
        }
        let i = self.names.len() as u32;
        self.names.push(s.to_string());
        self.map.insert(s.to_string(), i);
        i
    }
    pub fn get(&self, s: &str) -> Option<u32> {
        self.map.get(s).copied()
    }
    pub fn name(&self, i: u32) -> &str {
        &self.names[i as usize]
    }
    pub fn len(&self) -> usize {
        self.names.len()
    }
    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }
}

#[derive(Debug, Clone)]
pub struct FileInfo {
    pub name: String,
    pub payer: String,
    pub payment_date: Option<NaiveDate>,
    pub remittances: usize,
    pub claims: usize,
    pub lines: usize,
    pub paid: f64,
    pub bytes: usize,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct PayerMeta {
    pub key: String,
    pub name: String,
    pub remit_dates: Vec<NaiveDate>,
    pub methods: HashMap<String, usize>,
    pub total_paid: f64,
}

#[derive(Debug, Clone)]
pub struct ClaimFact {
    pub payer: u16,
    pub remit: NaiveDate,
    pub dos: Option<NaiveDate>,
    pub pcn: String,
    pub payer_claim_id: String,
    pub status: u16,
    pub charge: f64,
    pub paid: f64,
}

impl ClaimFact {
    /// Days from date of service to payment.
    pub fn lag_days(&self) -> Option<i64> {
        self.dos
            .map(|d| (self.remit - d).num_days())
            .filter(|&l| (0..=730).contains(&l))
    }
}

#[derive(Debug, Clone)]
pub struct Line {
    pub claim: u32,
    pub payer: u16,
    pub remit: NaiveDate,
    pub dos: Option<NaiveDate>,
    pub code: u32,
    pub modifiers: String,
    pub charge: f64,
    pub paid: f64,
    pub allowed: f64,
    pub units: f64,
    /// Non-routine adjustments as (interned `GROUP-REASON`, amount).
    pub adj: Vec<(u32, f64)>,
    pub remarks: Vec<String>,
    pub denied: bool,
}

#[derive(Debug, Default, Clone)]
pub struct Dataset {
    pub source: String,
    pub synthetic: bool,
    pub files: Vec<FileInfo>,
    pub payers: Vec<PayerMeta>,
    pub claims: Vec<ClaimFact>,
    pub lines: Vec<Line>,
    pub codes: Interner,
    pub carcs: Interner,
    pub warnings: Vec<String>,
}

/// Title-case an all-caps payer name while keeping short acronyms (HMO, PPO).
pub fn display_name(raw: &str) -> String {
    let raw = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if raw.chars().any(|c| c.is_ascii_lowercase()) {
        return raw;
    }
    raw.split(' ')
        .map(|w| {
            let has_vowel = w.chars().any(|c| "AEIOUY".contains(c));
            if w.len() <= 3 && !has_vowel || w == "&" {
                w.to_string()
            } else {
                let mut cs = w.chars();
                match cs.next() {
                    Some(f) => f.to_string() + &cs.as_str().to_lowercase(),
                    None => String::new(),
                }
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

impl Dataset {
    pub fn new(source: impl Into<String>) -> Self {
        Self {
            source: source.into(),
            ..Default::default()
        }
    }

    pub fn payer_index(&mut self, rem: &Remittance) -> u16 {
        let key = rem.payer_key();
        if let Some(i) = self.payers.iter().position(|p| p.key == key) {
            return i as u16;
        }
        self.payers.push(PayerMeta {
            key,
            name: display_name(&rem.payer_name),
            ..Default::default()
        });
        (self.payers.len() - 1) as u16
    }

    /// Add one parsed file.
    pub fn add_file(&mut self, name: &str, bytes: usize, parsed: ParseOutcome) {
        let mut info = FileInfo {
            name: name.to_string(),
            payer: String::new(),
            payment_date: None,
            remittances: parsed.remittances.len(),
            claims: 0,
            lines: 0,
            paid: 0.0,
            bytes,
            warnings: parsed.warnings.clone(),
        };
        for w in &parsed.warnings {
            self.warnings.push(format!("{name}: {w}"));
        }
        for rem in parsed.remittances {
            let Some(date) = rem.effective_date() else {
                continue;
            };
            let p = self.payer_index(&rem);
            {
                let meta = &mut self.payers[p as usize];
                meta.remit_dates.push(date);
                *meta.methods.entry(rem.payment_method.clone()).or_default() += 1;
                meta.total_paid += rem.total_paid;
            }
            if info.payer.is_empty() {
                info.payer = self.payers[p as usize].name.clone();
                info.payment_date = Some(date);
            }
            info.paid += rem.total_paid;
            for claim in rem.claims {
                // Reversals and pricing-only responses are not payer behavior.
                if claim.status == 22 || claim.status == 25 {
                    continue;
                }
                info.claims += 1;
                let cid = self.claims.len() as u32;
                let first_dos = claim
                    .services
                    .iter()
                    .filter_map(|s| s.service_date)
                    .min()
                    .or(claim.statement_start);
                self.claims.push(ClaimFact {
                    payer: p,
                    remit: date,
                    dos: first_dos,
                    pcn: claim.pcn.clone(),
                    payer_claim_id: claim.payer_claim_id.clone(),
                    status: claim.status,
                    charge: claim.charge,
                    paid: claim.paid,
                });
                let claim_level: Vec<(String, String, f64)> = claim
                    .adjustments
                    .iter()
                    .map(|a| (a.group.clone(), a.reason.clone(), a.amount))
                    .collect();
                let services = if claim.services.is_empty() {
                    // Claim-level-only remittance: model it as one line.
                    vec![crate::era::Service {
                        code: "(CLAIM)".into(),
                        charge: claim.charge,
                        paid: claim.paid,
                        units: 1.0,
                        service_date: claim.statement_start,
                        ..Default::default()
                    }]
                } else {
                    claim.services
                };
                let n_svc = services.len() as f64;
                for svc in services {
                    info.lines += 1;
                    let code = self.codes.id(&svc.code);
                    let mut adj = Vec::new();
                    let mut pr = 0.0;
                    let mut co_other = 0.0;
                    for a in svc
                        .adjustments
                        .iter()
                        .map(|a| (a.group.clone(), a.reason.clone(), a.amount))
                        .chain(
                            claim_level
                                .iter()
                                .map(|(g, r, amt)| (g.clone(), r.clone(), amt / n_svc)),
                        )
                    {
                        let (g, r, amt) = a;
                        if is_routine(&g, &r) {
                            if g == "PR" {
                                pr += amt;
                            }
                            continue;
                        }
                        co_other += amt;
                        let k = self.carcs.id(&format!("{g}-{r}"));
                        if !adj.iter().any(|(kk, _)| *kk == k) {
                            adj.push((k, amt));
                        }
                    }
                    let allowed = svc.allowed.unwrap_or(svc.paid + pr).max(0.0);
                    let denied = (svc.paid.abs() < 0.005 && svc.charge > 0.0 && co_other > 0.0)
                        || claim.status == 4;
                    let mut remarks = svc.remarks.clone();
                    remarks.extend(claim.remarks.iter().cloned());
                    self.lines.push(Line {
                        claim: cid,
                        payer: p,
                        remit: date,
                        dos: svc.service_date.or(first_dos),
                        code,
                        modifiers: svc.modifiers.join(":"),
                        charge: svc.charge,
                        paid: svc.paid,
                        allowed,
                        units: if svc.units > 0.0 { svc.units } else { 1.0 },
                        adj,
                        remarks,
                        denied,
                    });
                }
            }
        }
        self.files.push(info);
    }

    pub fn date_range(&self) -> Option<(NaiveDate, NaiveDate)> {
        let min = self.lines.iter().map(|l| l.remit).min()?;
        let max = self.lines.iter().map(|l| l.remit).max()?;
        Some((min, max))
    }

    pub fn last_date(&self) -> Option<NaiveDate> {
        self.date_range().map(|r| r.1)
    }
}

/// Monday of the ISO week containing `d`.
pub fn week_start(d: NaiveDate) -> NaiveDate {
    d - chrono::Duration::days(d.weekday().num_days_from_monday() as i64)
}
