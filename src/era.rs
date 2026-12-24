//! ASC X12 005010X221A1 (835 Health Care Claim Payment/Advice) parser.
//!
//! Only what drift detection needs is kept. Patient names and member IDs
//! (`NM1*QC`, `NM1*IL`) are deliberately never read, so they never reach
//! memory, the API or the dashboard.

use crate::x12::{Segment, segments};
use anyhow::Result;
use chrono::NaiveDate;

#[derive(Debug, Clone, PartialEq)]
pub struct Adjustment {
    /// Claim adjustment group code: CO, PR, OA, PI or CR.
    pub group: String,
    /// Claim adjustment reason code (CARC), e.g. `97`.
    pub reason: String,
    pub amount: f64,
}

impl Adjustment {
    /// `CO-97` style key.
    pub fn key(&self) -> String {
        format!("{}-{}", self.group, self.reason)
    }
}

#[derive(Debug, Clone, Default)]
pub struct Service {
    pub qualifier: String,
    pub code: String,
    pub modifiers: Vec<String>,
    pub charge: f64,
    pub paid: f64,
    pub units: f64,
    /// SVC06: the code that was billed, when the payer adjudicated the line
    /// under a different one (a downcode or a bundled replacement).
    pub billed_code: Option<String>,
    pub service_date: Option<NaiveDate>,
    pub allowed: Option<f64>,
    pub adjustments: Vec<Adjustment>,
    pub remarks: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct Claim {
    /// Patient control number (CLP01): the provider's own claim id.
    pub pcn: String,
    /// Claim status code (CLP02).
    pub status: u16,
    pub charge: f64,
    pub paid: f64,
    pub patient_resp: f64,
    pub filing_indicator: String,
    pub payer_claim_id: String,
    pub received: Option<NaiveDate>,
    pub statement_start: Option<NaiveDate>,
    pub adjustments: Vec<Adjustment>,
    pub remarks: Vec<String>,
    pub services: Vec<Service>,
}

#[derive(Debug, Clone, Default)]
pub struct Remittance {
    pub payer_name: String,
    pub payer_id: String,
    pub payee_name: String,
    pub payee_npi: String,
    pub payment_date: Option<NaiveDate>,
    pub production_date: Option<NaiveDate>,
    pub payment_method: String,
    pub total_paid: f64,
    pub trace_number: String,
    pub claims: Vec<Claim>,
}

impl Remittance {
    /// The date the payer applied its decisions: BPR16, else DTM*405.
    pub fn effective_date(&self) -> Option<NaiveDate> {
        self.payment_date.or(self.production_date)
    }

    pub fn payer_key(&self) -> String {
        if !self.payer_id.is_empty() {
            self.payer_id.clone()
        } else {
            self.payer_name.trim().to_uppercase()
        }
    }
}

#[derive(Debug, Default)]
pub struct ParseOutcome {
    pub remittances: Vec<Remittance>,
    pub warnings: Vec<String>,
}

pub fn parse_date(s: &str) -> Option<NaiveDate> {
    let s = s.trim();
    match s.len() {
        8 => NaiveDate::parse_from_str(s, "%Y%m%d").ok(),
        6 => NaiveDate::parse_from_str(s, "%y%m%d").ok(),
        _ => None,
    }
}

fn amount(s: &str) -> f64 {
    s.trim().parse::<f64>().unwrap_or(0.0)
}

fn parse_cas(seg: &Segment) -> Vec<Adjustment> {
    let group = seg.el(1).to_uppercase();
    let mut out = Vec::new();
    // Up to six reason/amount/quantity triples: CAS02-04, 05-07, ... 17-19.
    let mut i = 2;
    while i <= 17 {
        let reason = seg.el(i);
        if !reason.is_empty() {
            out.push(Adjustment {
                group: group.clone(),
                reason: reason.to_uppercase(),
                amount: amount(seg.el(i + 1)),
            });
        }
        i += 3;
    }
    out
}

#[derive(PartialEq)]
enum Ctx {
    Header,
    Payer,
    Payee,
    Claim,
    Service,
}

/// Parse every 835 transaction set (ST..SE) in an interchange.
pub fn parse_835(input: &str) -> Result<ParseOutcome> {
    let (_, segs) = segments(input)?;
    let mut out = ParseOutcome::default();
    let mut cur: Option<Remittance> = None;
    let mut ctx = Ctx::Header;
    let mut st_type = String::new();

    let finish = |rem: Option<Remittance>, out: &mut ParseOutcome| {
        if let Some(r) = rem {
            if r.effective_date().is_none() {
                out.warnings.push(format!(
                    "remittance {} from {} has no payment or production date; skipped",
                    r.trace_number, r.payer_name
                ));
            } else {
                out.remittances.push(r);
            }
        }
    };

    for seg in &segs {
        match seg.id {
            "ST" => {
                finish(cur.take(), &mut out);
                st_type = seg.el(1).to_string();
                if st_type == "835" {
                    cur = Some(Remittance::default());
                    ctx = Ctx::Header;
                }
            }
            "SE" => {
                finish(cur.take(), &mut out);
                st_type.clear();
            }
            _ if st_type != "835" => {}
            _ => {
                let Some(rem) = cur.as_mut() else { continue };
                match seg.id {
                    "BPR" => {
                        rem.total_paid = amount(seg.el(2));
                        rem.payment_method = seg.el(4).to_string();
                        rem.payment_date = parse_date(seg.el(16));
                    }
                    "TRN" => {
                        rem.trace_number = seg.el(2).to_string();
                    }
                    "N1" => match seg.el(1) {
                        "PR" => {
                            ctx = Ctx::Payer;
                            rem.payer_name = seg.el(2).to_string();
                            if !seg.el(4).is_empty() {
                                rem.payer_id = seg.el(4).to_string();
                            }
                        }
                        "PE" => {
                            ctx = Ctx::Payee;
                            rem.payee_name = seg.el(2).to_string();
                            rem.payee_npi = seg.el(4).to_string();
                        }
                        _ => {}
                    },
                    "REF" if ctx == Ctx::Payer && seg.el(1) == "2U" && rem.payer_id.is_empty() => {
                        rem.payer_id = seg.el(2).to_string();
                    }
                    "CLP" => {
                        ctx = Ctx::Claim;
                        rem.claims.push(Claim {
                            pcn: seg.el(1).to_string(),
                            status: seg.el(2).parse().unwrap_or(0),
                            charge: amount(seg.el(3)),
                            paid: amount(seg.el(4)),
                            patient_resp: amount(seg.el(5)),
                            filing_indicator: seg.el(6).to_string(),
                            payer_claim_id: seg.el(7).to_string(),
                            ..Default::default()
                        });
                    }
                    "SVC" => {
                        if let Some(claim) = rem.claims.last_mut() {
                            ctx = Ctx::Service;
                            let comps = seg.comps(1);
                            let units = match seg.el(5) {
                                "" => 1.0,
                                u => u.parse().unwrap_or(1.0),
                            };
                            let code = comps.get(1).copied().unwrap_or("").to_uppercase();
                            let billed_code = seg
                                .comps(6)
                                .get(1)
                                .map(|c| c.trim().to_uppercase())
                                .filter(|c| !c.is_empty() && *c != code);
                            claim.services.push(Service {
                                qualifier: comps.first().copied().unwrap_or("").to_string(),
                                code,
                                billed_code,
                                modifiers: comps
                                    .iter()
                                    .skip(2)
                                    .filter(|m| !m.is_empty())
                                    .map(|m| m.to_uppercase())
                                    .collect(),
                                charge: amount(seg.el(2)),
                                paid: amount(seg.el(3)),
                                units,
                                ..Default::default()
                            });
                        }
                    }
                    "CAS" => {
                        let adj = parse_cas(seg);
                        if let Some(claim) = rem.claims.last_mut() {
                            match (&ctx, claim.services.last_mut()) {
                                (Ctx::Service, Some(svc)) => svc.adjustments.extend(adj),
                                _ => claim.adjustments.extend(adj),
                            }
                        }
                    }
                    "DTM" => {
                        let d = parse_date(seg.el(2));
                        match (&ctx, seg.el(1)) {
                            (Ctx::Header, "405") => rem.production_date = d,
                            (Ctx::Claim, "050") => {
                                if let Some(c) = rem.claims.last_mut() {
                                    c.received = d;
                                }
                            }
                            (Ctx::Claim, "232") => {
                                if let Some(c) = rem.claims.last_mut() {
                                    c.statement_start = d;
                                }
                            }
                            (Ctx::Service, "472" | "150") => {
                                if let Some(svc) =
                                    rem.claims.last_mut().and_then(|c| c.services.last_mut())
                                    && (svc.service_date.is_none() || seg.el(1) == "472")
                                {
                                    svc.service_date = d;
                                }
                            }
                            _ => {}
                        }
                    }
                    "AMT" if ctx == Ctx::Service && seg.el(1) == "B6" => {
                        if let Some(svc) = rem.claims.last_mut().and_then(|c| c.services.last_mut())
                        {
                            svc.allowed = Some(amount(seg.el(2)));
                        }
                    }
                    "LQ" if ctx == Ctx::Service && seg.el(1) == "HE" => {
                        if let Some(svc) = rem.claims.last_mut().and_then(|c| c.services.last_mut())
                        {
                            svc.remarks.push(seg.el(2).to_uppercase());
                        }
                    }
                    "MOA" | "MIA" if ctx == Ctx::Claim => {
                        if let Some(c) = rem.claims.last_mut() {
                            let range = if seg.id == "MOA" { 3..=7 } else { 5..=5 };
                            for i in range {
                                let r = seg.el(i);
                                if !r.is_empty() && r.chars().any(|c| c.is_ascii_alphabetic()) {
                                    c.remarks.push(r.to_uppercase());
                                }
                            }
                        }
                    }
                    // Patient / insured / provider names are intentionally ignored.
                    "NM1" => {}
                    "PLB" => {}
                    _ => {}
                }
            }
        }
    }
    finish(cur.take(), &mut out);
    if out.remittances.is_empty() && out.warnings.is_empty() {
        out.warnings.push("no 835 transaction sets found".into());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    pub const SAMPLE: &str = "ISA*00*          *00*          *ZZ*MERIDIAN       *ZZ*NORTHSTAR      *260303*0900*^*00501*000000101*0*P*:~\
GS*HP*MERIDIAN*NORTHSTAR*20260303*0900*101*X*005010X221A1~\
ST*835*0001~\
BPR*I*183.44*C*ACH*CCP*01*999999999*DA*123456*1512345678**01*888888888*DA*654321*20260303~\
TRN*1*EFT0303001*1512345678~\
DTM*405*20260302~\
N1*PR*MERIDIAN MUTUAL*XV*MRDN1~\
N1*PE*NORTHSTAR ORTHOPEDICS & PT*XX*1234567893~\
LX*1~\
CLP*PCN-1001*1*310*183.44*20*12*MM2026001*11*1~\
NM1*QC*1*DOE*JANE****MI*XYZ123~\
DTM*050*20260210~\
SVC*HC:97110:GP*124*0**2~\
DTM*472*20260209~\
CAS*CO*97*61.20**45*62.80~\
REF*6R*1~\
LQ*HE*M15~\
SVC*HC:97140:GP*186*183.44**3~\
DTM*472*20260209~\
CAS*CO*45*82.56~\
CAS*PR*2*20~\
AMT*B6*203.44~\
SE*20*0001~\
GE*1*101~\
IEA*1*000000101~";

    #[test]
    fn parses_core_loops() {
        let out = parse_835(SAMPLE).unwrap();
        assert!(out.warnings.is_empty(), "{:?}", out.warnings);
        assert_eq!(out.remittances.len(), 1);
        let r = &out.remittances[0];
        assert_eq!(r.payer_name, "MERIDIAN MUTUAL");
        assert_eq!(r.payer_id, "MRDN1");
        assert_eq!(r.payment_date, NaiveDate::from_ymd_opt(2026, 3, 3));
        assert_eq!(r.claims.len(), 1);
        let c = &r.claims[0];
        assert_eq!(c.pcn, "PCN-1001");
        assert_eq!(c.received, NaiveDate::from_ymd_opt(2026, 2, 10));
        assert_eq!(c.services.len(), 2);
        let s = &c.services[0];
        assert_eq!(s.code, "97110");
        assert_eq!(s.modifiers, vec!["GP"]);
        assert_eq!(s.units, 2.0);
        assert_eq!(s.paid, 0.0);
        assert_eq!(s.adjustments.len(), 2);
        assert_eq!(s.adjustments[0].key(), "CO-97");
        assert_eq!(s.adjustments[1].key(), "CO-45");
        assert_eq!(s.remarks, vec!["M15"]);
        assert_eq!(c.services[1].allowed, Some(203.44));
    }
}
