//! Claims about to be sent, read for the pre-submission check from an 837
//! batch (professional or institutional) or a CSV.
//!
//! Only what a payer decides on is kept: the claim number, payer, dates,
//! codes, modifiers, units and charges. Patient and subscriber names, member
//! IDs and diagnoses are skipped as the file is read.

use crate::csv::{detect_delimiter, normalize_header, parse_date, parse_money, records};
use crate::x12;
use chrono::NaiveDate;
use serde::Serialize;
use std::collections::HashMap;
use std::fmt::Write as _;

/// The claims CSV template, with example rows.
pub const TEMPLATE: &str = include_str!("../examples/claims-template.csv");

#[derive(Debug, Clone, Default, Serialize)]
pub struct ClaimIn {
    /// The practice's claim number (CLM01, patient control number).
    pub id: String,
    pub payer_name: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub payer_id: String,
    /// CLM05-3: `1` original, `7` replacement, `8` void. Empty when unknown.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub frequency: String,
    /// The payer's claim number a replacement or void refers to (REF*F8).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub original_ref: String,
    /// The prior authorization number for the whole claim (REF*G1).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub prior_auth: String,
    pub lines: Vec<LineIn>,
    /// Where the claim is in its file: the ordinal of its CLM segment in an
    /// 837, or of its first row in a CSV. Fixes find it by this.
    #[serde(skip)]
    pub pos: usize,
    /// When the claim was sent: the 837's creation date (BHT04), or a
    /// submitted-date column in a CSV.
    #[serde(skip)]
    pub submitted: Option<NaiveDate>,
    /// The 837 transaction it was sent in (BHT03, or the ISA control number).
    #[serde(skip)]
    pub batch: String,
    /// The 837's group and transaction set control numbers (GS06 and ST02),
    /// which a 999 acknowledges.
    #[serde(skip)]
    pub group: String,
    #[serde(skip)]
    pub set: String,
}

impl ClaimIn {
    /// Whether this claim replaces or voids one already sent.
    pub fn is_replacement(&self) -> bool {
        matches!(self.frequency.as_str(), "7" | "8")
    }

    pub fn billed(&self) -> f64 {
        self.lines.iter().map(|l| l.billed).sum()
    }

    /// The earliest date of service on the claim.
    pub fn dos(&self) -> Option<NaiveDate> {
        self.lines.iter().filter_map(|l| l.dos).min()
    }
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct LineIn {
    pub code: String,
    pub mods: Vec<String>,
    pub units: f64,
    pub billed: f64,
    pub dos: Option<NaiveDate>,
    /// A prior authorization number for this line alone (REF*G1 in the
    /// 2400 loop, or a CSV row's).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub prior_auth: String,
    /// Where the line is: the ordinal of its service segment (SV1, SV2 or
    /// SV3) within its claim in an 837, or its data row in a CSV.
    #[serde(skip)]
    pub pos: usize,
}

/// One file's claims.
#[derive(Debug, Default)]
pub struct Batch {
    /// `837P`, `837I`, `837` or `csv`.
    pub format: &'static str,
    pub claims: Vec<ClaimIn>,
    pub warnings: Vec<String>,
}

/// Read a file of claims: an 837 or a CSV.
pub fn read(text: &str) -> Result<Batch, String> {
    let t = text.trim_start_matches('\u{feff}').trim_start();
    if crate::contract::is_contract(t) {
        return Err(
            "this is a fee schedule (contracted rates), not claims to send: add it to the remittances Payer Drift learns from, to check for underpayments".into(),
        );
    }
    if t.starts_with("ISA") || t.starts_with("ST") || t.starts_with("GS") {
        parse_837(t)
    } else {
        parse_csv(t)
    }
}

/// Whether a file is an 837 claim batch.
pub fn is_837(text: &str) -> bool {
    let t = text.trim_start_matches('\u{feff}').trim_start();
    if !(t.starts_with("ISA") || t.starts_with("ST") || t.starts_with("GS")) {
        return false;
    }
    let head: String = t.chars().take(4000).collect();
    let cut = head
        .rfind(['~', '\n'])
        .map_or(head.as_str(), |i| &head[..i]);
    x12::segments(cut).is_ok_and(|(_, segs)| segs.iter().any(|s| s.id == "ST" && s.el(1) == "837"))
}

/// Whether a CSV has the columns of a claims file but no payment column, so
/// it is claims to send rather than remittances.
pub fn looks_like_claims_csv(text: &str) -> bool {
    let text = text.trim_start_matches('\u{feff}').trim_start();
    let first = text.lines().next().unwrap_or("");
    let delim = detect_delimiter(first);
    let header = records(first, delim).into_iter().next().unwrap_or_default();
    let cols: Vec<Col> = header.iter().filter_map(|h| column_for(h)).collect();
    cols.contains(&Col::Payer) && cols.contains(&Col::Code)
}

// ---------------------------------------------------------------------------
// 837

fn x12_date(s: &x12::Segment<'_>) -> Option<NaiveDate> {
    // D8 is one date; RD8 is a range, of which the start is used.
    let v = s.el(3);
    let v = v.split('-').next().unwrap_or(v);
    NaiveDate::parse_from_str(v, "%Y%m%d").ok()
}

pub(crate) fn number(s: &str) -> Option<f64> {
    s.trim().parse::<f64>().ok().filter(|v| v.is_finite())
}

/// Read an 837P or 837I batch. Several interchanges, groups, transaction
/// sets and payers may share a file.
pub fn parse_837(text: &str) -> Result<Batch, String> {
    let (_, segs) = x12::segments(text).map_err(|e| e.to_string())?;
    if !segs.iter().any(|s| s.id == "ST" && s.el(1) == "837") {
        return Err(if segs.iter().any(|s| s.id == "ST" && s.el(1) == "835") {
            "this is an 835 remittance, not claims to send: add it to the remittances Payer Drift learns from".into()
        } else {
            "no 837 transaction set (ST*837) found".into()
        });
    }
    let mut out = Batch {
        format: "837",
        ..Default::default()
    };
    let mut formats: Vec<&'static str> = Vec::new();
    // When and in which transaction the claims were sent: BHT04 and BHT03,
    // falling back to the group's date and the interchange control number.
    let mut sent_on: Option<NaiveDate> = None;
    let mut batch = String::new();
    let mut group_date: Option<NaiveDate> = None;
    let mut group = String::new();
    let mut set = String::new();
    let mut interchange = String::new();
    let mut payer = (String::new(), String::new());
    let mut cur: Option<ClaimIn> = None;
    let mut line: Option<LineIn> = None;
    let mut claim_dos: Option<NaiveDate> = None;
    let mut in_claim = false;
    // Loop 2320/2330: other payers on a claim, which are not the payer billed.
    let mut other_payer = false;
    let mut dental = 0usize;
    // Ordinals fixes find claims and lines by.
    let mut clm_n = 0usize;
    let mut sv_n = 0usize;

    fn finish_line(
        cur: &mut Option<ClaimIn>,
        line: &mut Option<LineIn>,
        claim_dos: Option<NaiveDate>,
    ) {
        if let (Some(c), Some(mut l)) = (cur.as_mut(), line.take())
            && !l.code.is_empty()
        {
            l.dos = l.dos.or(claim_dos);
            c.lines.push(l);
        }
    }
    let finish_claim = |out: &mut Batch,
                        cur: &mut Option<ClaimIn>,
                        line: &mut Option<LineIn>,
                        claim_dos: Option<NaiveDate>| {
        finish_line(cur, line, claim_dos);
        if let Some(c) = cur.take() {
            if c.lines.is_empty() {
                out.warnings
                    .push(format!("claim {}: no service lines; skipped", c.id));
            } else {
                out.claims.push(c);
            }
        }
    };

    let ymd = |v: &str| NaiveDate::parse_from_str(v.trim(), "%Y%m%d").ok();
    for s in &segs {
        match s.id {
            "ISA" => interchange = s.el(13).trim().to_string(),
            "GS" => {
                group_date = ymd(s.el(4));
                group = s.el(6).trim().to_string();
            }
            "BHT" => {
                sent_on = ymd(s.el(4)).or(group_date);
                let r = s.el(3).trim();
                batch = if r.is_empty() {
                    interchange.clone()
                } else {
                    r.to_string()
                };
            }
            "ST" => {
                finish_claim(&mut out, &mut cur, &mut line, claim_dos);
                in_claim = false;
                sent_on = group_date;
                batch = interchange.clone();
                set = s.el(2).trim().to_string();
                let v = s.el(3);
                formats.push(if v.contains("X222") {
                    "837P"
                } else if v.contains("X223") {
                    "837I"
                } else if v.contains("X224") {
                    "837D"
                } else {
                    "837"
                });
            }
            "HL" => {
                finish_claim(&mut out, &mut cur, &mut line, claim_dos);
                in_claim = false;
                other_payer = false;
                if s.el(3) == "22" {
                    payer = (String::new(), String::new());
                }
            }
            "NM1" if s.el(1) == "PR" && !in_claim => {
                payer = (s.el(3).to_string(), s.el(9).to_string());
            }
            "CLM" => {
                finish_claim(&mut out, &mut cur, &mut line, claim_dos);
                in_claim = true;
                other_payer = false;
                claim_dos = None;
                let freq = s.comp(5, 3);
                sv_n = 0;
                clm_n += 1;
                cur = Some(ClaimIn {
                    pos: clm_n - 1,
                    id: s.el(1).to_string(),
                    payer_name: payer.0.clone(),
                    payer_id: payer.1.clone(),
                    frequency: freq.to_string(),
                    submitted: sent_on,
                    batch: batch.clone(),
                    group: group.clone(),
                    set: set.clone(),
                    ..Default::default()
                });
            }
            "SBR" if in_claim => other_payer = true,
            "REF" if in_claim && line.is_none() && !other_payer && s.el(1) == "F8" => {
                if let Some(c) = cur.as_mut() {
                    c.original_ref = s.el(2).to_string();
                }
            }
            "REF" if in_claim && !other_payer && s.el(1) == "G1" => {
                let v = s.el(2).to_string();
                match line.as_mut() {
                    Some(l) => l.prior_auth = v,
                    None => {
                        if let Some(c) = cur.as_mut() {
                            c.prior_auth = v;
                        }
                    }
                }
            }
            "DTP" if in_claim => {
                let q = s.el(1);
                if let Some(l) = line.as_mut() {
                    if q == "472" {
                        l.dos = x12_date(s).or(l.dos);
                    }
                } else if matches!(q, "472" | "434" | "435") && claim_dos.is_none() {
                    claim_dos = x12_date(s);
                }
            }
            "LX" if in_claim => {
                finish_line(&mut cur, &mut line, claim_dos);
                line = Some(LineIn::default());
            }
            "SV1" | "SV2" | "SV3" if in_claim => {
                // SV1: HC:code:mods, charge, unit basis, units.
                // SV2: revenue code, HC:code:mods, charge, unit basis, units.
                // SV3: AD:code:mods, charge, ..., quantity in SV306.
                let (proc_el, charge_el, units_el) = match s.id {
                    "SV1" => (1, 2, 4),
                    "SV2" => (2, 3, 5),
                    _ => (1, 2, 6),
                };
                if s.id == "SV3" {
                    dental += 1;
                }
                let comps = s.comps(proc_el);
                let mut code = comps.get(1).copied().unwrap_or("").to_string();
                if code.is_empty() && s.id == "SV2" {
                    code = s.el(1).to_string();
                }
                let mods = comps
                    .iter()
                    .skip(2)
                    .take(4)
                    .filter(|m| !m.is_empty())
                    .map(|m| m.to_ascii_uppercase())
                    .collect();
                let l = line.get_or_insert_with(LineIn::default);
                l.pos = sv_n;
                sv_n += 1;
                l.code = code.trim().to_ascii_uppercase();
                l.mods = mods;
                l.billed = number(s.el(charge_el)).unwrap_or(0.0);
                l.units = number(s.el(units_el)).filter(|&u| u > 0.0).unwrap_or(1.0);
            }
            "SE" => {
                finish_claim(&mut out, &mut cur, &mut line, claim_dos);
                in_claim = false;
            }
            _ => {}
        }
    }
    finish_claim(&mut out, &mut cur, &mut line, claim_dos);
    formats.sort();
    formats.dedup();
    out.format = match formats.as_slice() {
        [one] => one,
        _ => "837",
    };
    if dental > 0 {
        out.warnings.push(format!(
            "{dental} dental line{} read by code only",
            if dental == 1 { "" } else { "s" }
        ));
    }
    if out.claims.is_empty() {
        return Err("no claims with service lines found".into());
    }
    Ok(out)
}

/// Write claims as an 837P batch, as a billing system would send them.
pub fn to_837(claims: &[ClaimIn], sender: &str, date: NaiveDate, control: u32) -> String {
    let d6 = date.format("%y%m%d");
    let d8 = date.format("%Y%m%d");
    let mut segs: Vec<String> = Vec::new();
    segs.push(format!("BHT*0019*00*{control:09}*{d8}*0900*CH"));
    segs.push(format!("NM1*41*2*{sender}*****46*NSOPT"));
    segs.push("PER*IC*BILLING OFFICE*TE*5555550100".into());
    segs.push("NM1*40*2*DEMO CLEARINGHOUSE*****46*DEMOCH".into());
    segs.push("HL*1**20*1".into());
    segs.push(format!("NM1*85*2*{sender}*****XX*1999999984"));
    segs.push("N3*100 DEMO AVENUE".into());
    segs.push("N4*SPRINGFIELD*ST*00000".into());
    segs.push("REF*EI*999999999".into());
    for (i, c) in claims.iter().enumerate() {
        let n = i + 2;
        segs.push(format!("HL*{n}*1*22*0"));
        segs.push("SBR*P*18*******CI".into());
        segs.push(format!("NM1*IL*1*PATIENT*DEMO****MI*DEMO{n:05}"));
        segs.push(format!(
            "NM1*PR*2*{}*****PI*{}",
            c.payer_name.to_uppercase(),
            c.payer_id
        ));
        let freq = if c.frequency.is_empty() {
            "1"
        } else {
            &c.frequency
        };
        segs.push(format!(
            "CLM*{}*{}***11:B:{freq}*Y*A*Y*Y",
            c.id,
            amount(c.billed())
        ));
        if !c.prior_auth.is_empty() {
            segs.push(format!("REF*G1*{}", c.prior_auth));
        }
        if !c.original_ref.is_empty() {
            segs.push(format!("REF*F8*{}", c.original_ref));
        }
        segs.push("HI*ABK:M25561".into());
        for (j, l) in c.lines.iter().enumerate() {
            segs.push(format!("LX*{}", j + 1));
            let mut proc = format!("HC:{}", l.code);
            for m in &l.mods {
                proc.push(':');
                proc.push_str(m);
            }
            segs.push(format!(
                "SV1*{proc}*{}*UN*{}***1",
                amount(l.billed),
                amount(l.units)
            ));
            if let Some(d) = l.dos {
                segs.push(format!("DTP*472*D8*{}", d.format("%Y%m%d")));
            }
        }
    }
    let mut out = String::new();
    let _ = writeln!(
        out,
        "ISA*00*          *00*          *ZZ*{:<15}*ZZ*{:<15}*{d6}*0900*^*00501*{control:09}*0*P*:~",
        "NORTHSTARORTHO", "DEMOCH"
    );
    let _ = writeln!(
        out,
        "GS*HC*NORTHSTARORTHO*DEMOCH*{d8}*0900*{control}*X*005010X222A1~"
    );
    let _ = writeln!(out, "ST*837*0001*005010X222A1~");
    for s in &segs {
        let _ = writeln!(out, "{s}~");
    }
    let _ = writeln!(out, "SE*{}*0001~", segs.len() + 2);
    let _ = writeln!(out, "GE*1*{control}~");
    let _ = writeln!(out, "IEA*1*{control:09}~");
    out
}

/// Amounts without trailing zeros, as X12 writes them.
pub(crate) fn amount(v: f64) -> String {
    let s = format!("{v:.2}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s.is_empty() || s == "-" {
        "0".into()
    } else {
        s.to_string()
    }
}

// ---------------------------------------------------------------------------
// CSV

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) enum Col {
    Claim,
    Payer,
    PayerId,
    Dos,
    Code,
    Mods,
    Units,
    Billed,
    Frequency,
    OriginalRef,
    Submitted,
    PriorAuth,
}

pub(crate) fn column_for(header: &str) -> Option<Col> {
    let h = normalize_header(header);
    let c = match h.as_str() {
        "claim_id"
        | "claim"
        | "claim_number"
        | "claim_no"
        | "pcn"
        | "patient_control_number"
        | "account"
        | "account_number"
        | "encounter"
        | "encounter_id"
        | "visit"
        | "visit_id"
        | "invoice"
        | "ticket" => Col::Claim,
        "payer_name" | "payer" | "insurance" | "insurance_name" | "insurer" | "carrier"
        | "plan" | "plan_name" | "primary_payer" | "primary_insurance" => Col::Payer,
        "payer_id" | "payerid" | "payer_code" | "edi_payer_id" | "payer_number" => Col::PayerId,
        "date_of_service"
        | "dos"
        | "service_date"
        | "from_date"
        | "date"
        | "svc_date"
        | "service_from"
        | "dos_from"
        | "date_of_service_from" => Col::Dos,
        "procedure_code" | "code" | "cpt" | "hcpcs" | "cpt_code" | "hcpcs_code" | "procedure"
        | "cpt_hcpcs" | "proc_code" | "service_code" => Col::Code,
        "modifiers" | "modifier" | "mods" => Col::Mods,
        "units" | "unit" | "qty" | "quantity" | "days_units" | "service_units"
        | "days_or_units" => Col::Units,
        "billed" | "charge" | "charges" | "billed_amount" | "charge_amount" | "amount" | "fee"
        | "line_charge" | "total_charge" => Col::Billed,
        "frequency" | "claim_frequency" | "frequency_code" | "freq" | "resubmission_code" => {
            Col::Frequency
        }
        "payer_claim_id"
        | "original_ref"
        | "icn"
        | "original_claim_number"
        | "payer_claim_number" => Col::OriginalRef,
        "prior_auth"
        | "prior_authorization"
        | "prior_auth_number"
        | "prior_authorization_number"
        | "authorization"
        | "authorization_number"
        | "auth"
        | "auth_number"
        | "auth_no"
        | "pa_number" => Col::PriorAuth,
        "submitted" | "submitted_date" | "submitted_on" | "submission_date" | "date_submitted"
        | "sent" | "sent_date" | "date_sent" | "sent_on" | "bill_date" | "billed_date"
        | "date_billed" | "billed_on" | "claim_date" | "transmission_date" | "batch_date"
        | "file_date" => Col::Submitted,
        _ => {
            let stem = h
                .trim_end_matches(|c: char| c.is_ascii_digit())
                .trim_end_matches('_');
            if stem == "modifier" || stem == "mod" {
                Col::Mods
            } else {
                return None;
            }
        }
    };
    Some(c)
}

/// Modifiers as billing systems export them: `GP:59`, `GP 59`, `GP-59`,
/// `GP,59` or one per column.
pub fn split_mods(s: &str) -> Vec<String> {
    s.split([':', ',', ' ', '-', ';', '/', '|'])
        .map(|m| m.trim().to_ascii_uppercase())
        .filter(|m| !m.is_empty() && m.len() <= 2)
        .collect()
}

const MAX_ROW_WARNINGS: usize = 20;

/// Read a claims CSV: one row per service line. Rows with the same claim
/// number and payer form one claim; without a claim number column, each row
/// is its own claim.
pub fn parse_csv(text: &str) -> Result<Batch, String> {
    let first = text.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    let delim = detect_delimiter(first);
    let mut rows = records(text, delim)
        .into_iter()
        .filter(|r| r.iter().any(|f| !f.trim().is_empty()));
    let header = rows.next().ok_or("the file is empty")?;
    let mut map: HashMap<Col, Vec<usize>> = HashMap::new();
    for (i, h) in header.iter().enumerate() {
        if let Some(c) = column_for(h) {
            map.entry(c).or_default().push(i);
        }
    }
    let mut missing = Vec::new();
    if !map.contains_key(&Col::Payer) && !map.contains_key(&Col::PayerId) {
        missing.push("payer_name (or payer, insurance)");
    }
    if !map.contains_key(&Col::Code) {
        missing.push("procedure_code (or code, cpt, hcpcs)");
    }
    if !missing.is_empty() {
        return Err(format!("missing column {}", missing.join("; ")));
    }
    let mut out = Batch {
        format: "csv",
        ..Default::default()
    };
    if !map.contains_key(&Col::Claim) {
        out.warnings
            .push("no claim_id column: each row is checked as its own claim".into());
    }
    let get = |row: &[String], c: Col| -> String {
        map.get(&c)
            .map(|ix| {
                ix.iter()
                    .filter_map(|&i| row.get(i))
                    .map(|v| v.trim())
                    .filter(|v| !v.is_empty())
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .unwrap_or_default()
    };
    let mut index: HashMap<(String, String), usize> = HashMap::new();
    let mut skipped = 0usize;
    for (n, row) in rows.enumerate() {
        let row_no = n + 2;
        let code = get(&row, Col::Code).to_ascii_uppercase();
        let payer_name = get(&row, Col::Payer);
        let payer_id = get(&row, Col::PayerId);
        let why = if code.is_empty() {
            Some("no procedure code")
        } else if payer_name.is_empty() && payer_id.is_empty() {
            Some("no payer")
        } else {
            None
        };
        if let Some(why) = why {
            skipped += 1;
            if skipped <= MAX_ROW_WARNINGS {
                out.warnings.push(format!("row {row_no}: {why}; skipped"));
            }
            continue;
        }
        let dos_text = get(&row, Col::Dos);
        let dos = parse_date(&dos_text);
        if dos.is_none() && !dos_text.is_empty() && skipped < MAX_ROW_WARNINGS {
            out.warnings.push(format!(
                "row {row_no}: unreadable date of service \"{dos_text}\""
            ));
        }
        let units_text = get(&row, Col::Units);
        let units = number(&units_text).filter(|&u| u > 0.0).unwrap_or(1.0);
        let billed = parse_money(&get(&row, Col::Billed)).unwrap_or(0.0);
        let line = LineIn {
            code,
            mods: split_mods(&get(&row, Col::Mods)),
            units,
            billed,
            dos,
            prior_auth: get(&row, Col::PriorAuth),
            pos: n,
        };
        let id = get(&row, Col::Claim);
        let payer_key = if payer_id.is_empty() {
            payer_name.to_uppercase()
        } else {
            payer_id.to_uppercase()
        };
        let slot = if id.is_empty() {
            None
        } else {
            index.get(&(id.clone(), payer_key.clone())).copied()
        };
        match slot {
            Some(i) => out.claims[i].lines.push(line),
            None => {
                let claim_id = if id.is_empty() {
                    format!("Row {row_no}")
                } else {
                    id.clone()
                };
                if !id.is_empty() {
                    index.insert((id, payer_key), out.claims.len());
                }
                out.claims.push(ClaimIn {
                    pos: n,
                    id: claim_id,
                    payer_name,
                    payer_id,
                    frequency: get(&row, Col::Frequency),
                    original_ref: get(&row, Col::OriginalRef),
                    lines: vec![line],
                    submitted: parse_date(&get(&row, Col::Submitted)),
                    ..Default::default()
                });
            }
        }
    }
    if skipped > MAX_ROW_WARNINGS {
        out.warnings
            .push(format!("{} more rows skipped", skipped - MAX_ROW_WARNINGS));
    }
    if out.claims.is_empty() {
        return Err("no rows with a payer and a procedure code".into());
    }
    Ok(out)
}

/// Write claims as rows of the claims CSV template.
pub fn to_csv(claims: &[ClaimIn]) -> String {
    let mut out = String::from(
        "claim_id,payer_name,payer_id,date_of_service,procedure_code,modifiers,units,billed\n",
    );
    for c in claims {
        for l in &c.lines {
            let _ = writeln!(
                out,
                "{},{},{},{},{},{},{},{:.2}",
                field(&c.id),
                field(&crate::model::display_name(&c.payer_name)),
                field(&c.payer_id),
                l.dos.map(|d| d.to_string()).unwrap_or_default(),
                field(&l.code),
                field(&l.mods.join(":")),
                amount(l.units),
                l.billed
            );
        }
    }
    out
}

fn field(s: &str) -> String {
    if s.contains([',', '"', '\n']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn sample() -> Vec<ClaimIn> {
        vec![
            ClaimIn {
                id: "A1".into(),
                payer_name: "Northwind Health".into(),
                payer_id: "NWHLT".into(),
                lines: vec![
                    LineIn {
                        code: "97110".into(),
                        mods: vec!["GP".into()],
                        units: 4.0,
                        billed: 248.0,
                        dos: Some(d(2026, 12, 15)),
                        ..Default::default()
                    },
                    LineIn {
                        code: "97140".into(),
                        mods: vec!["GP".into(), "59".into()],
                        units: 1.0,
                        billed: 58.0,
                        dos: Some(d(2026, 12, 15)),
                        ..Default::default()
                    },
                ],
                ..Default::default()
            },
            ClaimIn {
                id: "A2".into(),
                payer_name: "Meridian Mutual".into(),
                payer_id: "MRDN1".into(),
                frequency: "7".into(),
                original_ref: "MR123".into(),
                lines: vec![LineIn {
                    code: "99213".into(),
                    mods: vec![],
                    units: 1.0,
                    billed: 165.0,
                    dos: Some(d(2026, 12, 14)),
                    ..Default::default()
                }],
                ..Default::default()
            },
        ]
    }

    #[test]
    fn an_837_round_trips() {
        let text = to_837(&sample(), "NORTHSTAR ORTHOPEDICS", d(2026, 12, 18), 7);
        assert!(is_837(&text));
        let b = read(&text).unwrap();
        assert_eq!(b.format, "837P");
        assert_eq!(b.claims.len(), 2);
        let a = &b.claims[0];
        assert_eq!((a.id.as_str(), a.payer_id.as_str()), ("A1", "NWHLT"));
        assert_eq!(a.payer_name, "NORTHWIND HEALTH");
        assert_eq!(a.lines[0].code, "97110");
        assert_eq!(a.lines[0].units, 4.0);
        assert_eq!(a.lines[1].mods, vec!["GP", "59"]);
        assert_eq!(a.lines[1].dos, Some(d(2026, 12, 15)));
        assert_eq!(a.frequency, "1");
        let r = &b.claims[1];
        assert!(r.is_replacement());
        assert_eq!(r.original_ref, "MR123");
        // Patient names and member IDs are not kept anywhere.
        assert!(!format!("{:?}", b.claims).contains("PATIENT"));
    }

    #[test]
    fn institutional_lines_and_other_payers() {
        let text = "ISA*00*          *00*          *ZZ*A              *ZZ*B              *261218*0900*^*00501*000000001*0*P*:~\
GS*HC*A*B*20261218*0900*1*X*005010X223A2~ST*837*0001*005010X223A2~HL*1**20*1~HL*2*1*22*0~\
NM1*PR*2*COBALT LIFE & HEALTH*****PI*CBLT2~CLM*H1*1150***13:A:1*Y*A*Y*Y~DTP*434*RD8*20261201-20261203~\
SBR*S*18*******CI~NM1*PR*2*SECONDARY PLAN*****PI*SEC9~LX*1~SV2*0610*HC:73721:RT*1150*UN*1~SE*12*0001~GE*1*1~IEA*1*000000001~";
        let b = read(text).unwrap();
        assert_eq!(b.format, "837I");
        let c = &b.claims[0];
        assert_eq!(c.payer_id, "CBLT2");
        assert_eq!(c.lines[0].code, "73721");
        assert_eq!(c.lines[0].mods, vec!["RT"]);
        assert_eq!(c.lines[0].dos, Some(d(2026, 12, 1)));
    }

    #[test]
    fn csv_rows_group_into_claims() {
        let text = to_csv(&sample());
        let b = read(&text).unwrap();
        assert_eq!(b.format, "csv");
        assert_eq!(b.claims.len(), 2);
        assert_eq!(b.claims[0].lines.len(), 2);
        assert_eq!(b.claims[0].lines[1].mods, vec!["GP", "59"]);
        let loose = "Insurance,CPT,Mod 1,Mod 2,Qty,DOS\nNorthwind Health,97110,GP,,4,12/15/2026\n";
        let b = read(loose).unwrap();
        assert_eq!(b.claims[0].lines[0].mods, vec!["GP"]);
        assert_eq!(b.claims[0].lines[0].units, 4.0);
        assert_eq!(b.claims[0].lines[0].dos, Some(d(2026, 12, 15)));
        assert!(looks_like_claims_csv(loose));
        assert!(read("payer,amount\nX,1\n").is_err());
        assert!(read(TEMPLATE).is_ok());
    }

    #[test]
    fn an_835_is_pointed_elsewhere() {
        let text = "ISA*00*          *00*          *ZZ*A              *ZZ*B              *261218*0900*^*00501*000000001*0*P*:~ST*835*0001~SE*1*0001~";
        assert!(!is_837(text));
        assert!(read(text).unwrap_err().contains("835"));
    }
}
