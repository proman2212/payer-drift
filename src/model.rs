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
    /// `835`, `csv` (remittance lines), `contract` (a fee schedule) or
    /// `sent` (claims the practice sent: an 837 or a claims CSV).
    pub kind: &'static str,
    pub name: String,
    pub payer: String,
    pub payment_date: Option<NaiveDate>,
    pub remittances: usize,
    pub claims: usize,
    pub lines: usize,
    pub paid: f64,
    /// For claims sent: the charges on them.
    pub billed: f64,
    pub bytes: usize,
    pub warnings: Vec<String>,
}

/// A claim the practice sent, from an 837 or a claims CSV, to match with the
/// remittances that answer it.
#[derive(Debug, Clone)]
pub struct SentClaim {
    /// Index of the file in `Dataset::files`.
    pub file: u32,
    /// The batch within the file: the 837's transaction reference (BHT03),
    /// or the submission date for a CSV.
    pub batch: String,
    pub claim: crate::claims::ClaimIn,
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
    /// The code billed, when the payer adjudicated the line as `code`
    /// instead (SVC06).
    pub billed_code: Option<u32>,
    /// Non-routine adjustments as (interned `GROUP-REASON`, amount).
    pub adj: Vec<(u32, f64)>,
    pub remarks: Vec<String>,
    pub denied: bool,
    /// Decided as a secondary or tertiary payer (claim status 2 or 3, or a
    /// prior payer's adjustment OA-23): what it allows depends on what the
    /// primary paid, so it isn't compared with a contract rate.
    pub secondary: bool,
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
    /// Contracted rates from fee schedule files.
    pub contract: Vec<crate::contract::Rate>,
    /// Claims sent, from 837s and claims CSVs.
    pub sent: Vec<SentClaim>,
    /// 999 answers to the 837s sent, by transaction set.
    pub batch_acks: Vec<crate::ack::BatchAck>,
    /// 277CA (and 277) statuses of the claims sent.
    pub acks: Vec<crate::ack::ClaimAck>,
    /// Files read so far, by a hash of their contents: the name each was
    /// first read under and what it was, so the same file added twice (a
    /// folder dropped again, a download saved twice) is read once.
    pub seen: std::collections::HashMap<u64, (String, crate::ingest::Format)>,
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
            kind: "835",
            name: name.to_string(),
            payer: String::new(),
            payment_date: None,
            remittances: parsed.remittances.len(),
            claims: 0,
            lines: 0,
            paid: 0.0,
            billed: 0.0,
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
                    let billed_code = svc.billed_code.as_deref().map(|c| self.codes.id(c));
                    let mut adj = Vec::new();
                    let mut pr = 0.0;
                    let mut co_other = 0.0;
                    // Sequestration (CO-253) is taken from the payment, not
                    // the allowed amount.
                    let mut seq = 0.0;
                    let mut prior_payer = false;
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
                            } else if r == "253" {
                                seq += amt;
                            } else if r == "23" {
                                prior_payer = true;
                            }
                            continue;
                        }
                        co_other += amt;
                        let k = self.carcs.id(&format!("{g}-{r}"));
                        if !adj.iter().any(|(kk, _)| *kk == k) {
                            adj.push((k, amt));
                        }
                    }
                    let allowed = svc.allowed.unwrap_or(svc.paid + pr + seq).max(0.0);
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
                        billed_code,
                        adj,
                        remarks,
                        denied,
                        secondary: prior_payer || matches!(claim.status, 2 | 3),
                    });
                }
            }
        }
        self.files.push(info);
    }

    /// Add one fee schedule file.
    pub fn add_contract(&mut self, name: &str, bytes: usize, parsed: crate::contract::Parsed) {
        for w in &parsed.warnings {
            self.warnings.push(format!("{name}: {w}"));
        }
        let payers: std::collections::BTreeSet<String> = parsed
            .rates
            .iter()
            .map(|r| {
                crate::contract::normalize_name(if r.payer_name.is_empty() {
                    &r.payer_id
                } else {
                    &r.payer_name
                })
            })
            .collect();
        self.files.push(FileInfo {
            kind: "contract",
            name: name.to_string(),
            payer: if payers.len() == 1 {
                parsed.rates[0].payer_name.clone()
            } else {
                format!("{} payers", payers.len())
            },
            payment_date: None,
            remittances: 0,
            claims: 0,
            lines: parsed.rates.len(),
            paid: 0.0,
            billed: 0.0,
            bytes,
            warnings: parsed.warnings,
        });
        self.contract.extend(parsed.rates);
    }

    /// Add one file of claims sent.
    pub fn add_sent(&mut self, name: &str, bytes: usize, batch: crate::claims::Batch) {
        for w in &batch.warnings {
            self.warnings.push(format!("{name}: {w}"));
        }
        let file = self.files.len() as u32;
        let payers: std::collections::BTreeSet<String> = batch
            .claims
            .iter()
            .map(|c| crate::contract::normalize_name(&c.payer_name))
            .collect();
        self.files.push(FileInfo {
            kind: "sent",
            name: name.to_string(),
            payer: match payers.len() {
                1 => display_name(&batch.claims[0].payer_name),
                n => format!("{n} payers"),
            },
            payment_date: batch.claims.iter().filter_map(|c| c.submitted).max(),
            remittances: 0,
            claims: batch.claims.len(),
            lines: batch.claims.iter().map(|c| c.lines.len()).sum(),
            paid: 0.0,
            billed: batch.claims.iter().map(|c| c.billed()).sum(),
            bytes,
            warnings: batch.warnings,
        });
        for c in batch.claims {
            let batch = if c.batch.is_empty() {
                c.submitted.map(|d| d.to_string()).unwrap_or_default()
            } else {
                c.batch.clone()
            };
            self.sent.push(SentClaim {
                file,
                batch,
                claim: c,
            });
        }
    }

    /// Acknowledgments of claims sent: a 999, a 277CA or a 277.
    pub fn add_acks(&mut self, name: &str, bytes: usize, mut a: crate::ack::AckFile) {
        for w in &a.warnings {
            self.warnings.push(format!("{name}: {w}"));
        }
        let file = self.files.len() as u32;
        let rejected = a.batches.iter().filter(|b| b.rejected()).count()
            + a.claims.iter().filter(|c| c.refused()).count();
        self.files.push(FileInfo {
            kind: "ack",
            name: name.to_string(),
            payer: match a.sources.len() {
                0 => a.format.to_string(),
                1 => a.sources[0].clone(),
                n => format!("{n} senders"),
            },
            payment_date: a.latest(),
            remittances: a.batches.len(),
            claims: a.claims.len(),
            lines: rejected,
            paid: 0.0,
            billed: 0.0,
            bytes,
            warnings: a.warnings.clone(),
        });
        if let Some(f) = self.files.last_mut() {
            f.payer = format!("{} · {}", a.format, f.payer);
        }
        for b in &mut a.batches {
            b.file = file;
        }
        for c in &mut a.claims {
            c.file = file;
        }
        self.batch_acks.extend(a.batches);
        self.acks.extend(a.claims);
    }

    /// Line index range of each claim (lines are stored claim by claim).
    pub fn claim_ranges(&self) -> Vec<(usize, usize)> {
        let mut ranges = vec![(0usize, 0usize); self.claims.len()];
        let mut i = 0;
        while i < self.lines.len() {
            let c = self.lines[i].claim as usize;
            let s0 = i;
            while i < self.lines.len() && self.lines[i].claim as usize == c {
                i += 1;
            }
            ranges[c] = (s0, i);
        }
        ranges
    }

    /// For each claim, whether it re-decides service lines the same payer
    /// already decided on an earlier remittance: a corrected claim, an
    /// appeal decision or a reprocessing. Lines match on the claim number,
    /// procedure code and date of service (or the charge, when there is no
    /// date), so a practice that reuses claim numbers across visits is not
    /// mistaken for one that resubmitted.
    pub fn readjudicated(&self) -> Vec<bool> {
        let ranges = self.claim_ranges();
        let mut order: Vec<usize> = (0..self.claims.len()).collect();
        order.sort_by_key(|&i| (self.claims[i].remit, i));
        let mut seen: HashMap<(u16, &str, u32, i64), NaiveDate> = HashMap::new();
        let mut flags = vec![false; self.claims.len()];
        for ci in order {
            let c = &self.claims[ci];
            let (s0, s1) = ranges[ci];
            let keys: Vec<_> = self.lines[s0..s1]
                .iter()
                .map(|l| (c.payer, c.pcn.as_str(), l.code, line_anchor(l)))
                .collect();
            flags[ci] = keys
                .iter()
                .any(|k| seen.get(k).is_some_and(|&d| d < c.remit));
            for k in keys {
                seen.entry(k).or_insert(c.remit);
            }
        }
        flags
    }

    /// The dataset without re-decided claims: first-pass adjudication only,
    /// which is what payer behavior is learned from.
    pub fn first_pass(&self) -> std::borrow::Cow<'_, Dataset> {
        let flags = self.readjudicated();
        if !flags.iter().any(|&f| f) {
            return std::borrow::Cow::Borrowed(self);
        }
        let mut map = vec![u32::MAX; self.claims.len()];
        let mut claims = Vec::with_capacity(self.claims.len());
        for (i, c) in self.claims.iter().enumerate() {
            if !flags[i] {
                map[i] = claims.len() as u32;
                claims.push(c.clone());
            }
        }
        let lines = self
            .lines
            .iter()
            .filter(|l| !flags[l.claim as usize])
            .map(|l| Line {
                claim: map[l.claim as usize],
                ..l.clone()
            })
            .collect();
        std::borrow::Cow::Owned(Dataset {
            source: self.source.clone(),
            synthetic: self.synthetic,
            files: self.files.clone(),
            payers: self.payers.clone(),
            claims,
            lines,
            codes: self.codes.clone(),
            carcs: self.carcs.clone(),
            warnings: self.warnings.clone(),
            contract: self.contract.clone(),
            // Claims sent are matched against every decision, not the first
            // pass, so they aren't copied; nor is what was read, as nothing
            // more is added to this view.
            sent: Vec::new(),
            batch_acks: Vec::new(),
            acks: Vec::new(),
            seen: Default::default(),
        })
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

/// What identifies a service line across adjudications besides its code:
/// the date of service, or the charge in cents when there is no date.
pub fn line_anchor(l: &Line) -> i64 {
    match l.dos {
        Some(d) => d.num_days_from_ce() as i64,
        None => -(l.charge * 100.0).round() as i64 - 1,
    }
}

/// Monday of the ISO week containing `d`.
pub fn week_start(d: NaiveDate) -> NaiveDate {
    d - chrono::Duration::days(d.weekday().num_days_from_monday() as i64)
}
