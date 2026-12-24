//! The practice's contracted rates: what each payer agreed to allow per unit
//! of each procedure, read from a fee schedule CSV.
//!
//! One row per payer, code and (optionally) modifier, with the dates the
//! rate applies to. A rate that changes gets a second row: the old one ends
//! the day before the new one starts.

use crate::csv::{detect_delimiter, normalize_header, parse_date, parse_money, records};
use chrono::NaiveDate;
use serde::Serialize;
use std::collections::HashMap;
use std::fmt::Write as _;

/// The fee schedule CSV template, with example rows.
pub const TEMPLATE: &str = include_str!("../examples/contract-template.csv");

/// Modifiers that change what a service is paid. A line billed with one is
/// only compared with a rate written for that modifier; the others (GP, RT,
/// 59, 25 and so on) don't change the price.
pub const PRICING_MODIFIERS: &[&str] = &[
    "26", "TC", "50", "52", "53", "62", "73", "74", "80", "81", "82", "AS", "CQ", "CO",
];

pub fn is_pricing_modifier(m: &str) -> bool {
    PRICING_MODIFIERS.contains(&m)
}

#[derive(Debug, Clone, Serialize)]
pub struct Rate {
    pub payer_name: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub payer_id: String,
    pub code: String,
    /// Pricing modifiers this rate is for. Empty: the code without them.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub mods: Vec<String>,
    /// Allowed per unit.
    pub rate: f64,
    pub from: Option<NaiveDate>,
    pub to: Option<NaiveDate>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub note: String,
    pub file: String,
    /// Row in the file, counting the header as row 1.
    pub row: usize,
}

impl Rate {
    pub fn covers(&self, dos: NaiveDate) -> bool {
        self.from.is_none_or(|f| dos >= f) && self.to.is_none_or(|t| dos <= t)
    }
}

/// One fee schedule file.
#[derive(Debug, Default)]
pub struct Parsed {
    pub rates: Vec<Rate>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Col {
    Payer,
    PayerId,
    Code,
    Mods,
    Rate,
    From,
    To,
    Note,
    // Columns that say a file is something else.
    Claim,
    Dos,
    Paid,
    Units,
}

/// Rate headers that only a fee schedule has.
fn strong_rate(h: &str) -> bool {
    matches!(
        h,
        "rate"
            | "contract_rate"
            | "contracted_rate"
            | "contracted_amount"
            | "contract_amount"
            | "contracted_fee"
            | "contract_fee"
            | "contract_allowed"
            | "allowed"
            | "allowed_amount"
            | "allowable"
            | "max_allowable"
            | "maximum_allowable"
            | "fee_schedule"
            | "fee_schedule_amount"
            | "fee_schedule_rate"
            | "reimbursement"
            | "reimbursement_rate"
            | "expected"
            | "expected_allowed"
            | "expected_reimbursement"
            | "payment_rate"
            | "unit_rate"
            | "rate_per_unit"
            | "allowed_per_unit"
    )
}

fn column_for(header: &str, weak_rate: bool) -> Option<Col> {
    let h = normalize_header(header);
    if strong_rate(&h) || (weak_rate && matches!(h.as_str(), "fee" | "amount" | "price")) {
        return Some(Col::Rate);
    }
    let c = match h.as_str() {
        "payer_name" | "payer" | "insurance" | "insurance_name" | "insurer" | "carrier"
        | "plan" | "plan_name" | "contract" | "contract_name" => Col::Payer,
        "payer_id" | "payerid" | "payer_code" | "edi_payer_id" | "payer_number" => Col::PayerId,
        "procedure_code" | "code" | "cpt" | "hcpcs" | "cpt_code" | "hcpcs_code" | "procedure"
        | "cpt_hcpcs" | "proc_code" | "service_code" => Col::Code,
        "modifiers" | "modifier" | "mods" | "modifier_1" | "modifier_2" | "mod_1" | "mod_2"
        | "mod1" | "mod2" | "modifier1" | "modifier2" => Col::Mods,
        "effective_from" | "effective" | "effective_date" | "start" | "start_date" | "from"
        | "begin" | "begin_date" | "valid_from" | "from_date" => Col::From,
        "effective_to" | "end" | "end_date" | "to" | "termination" | "termination_date"
        | "expires" | "expiration" | "expiration_date" | "valid_to" | "thru" | "through"
        | "to_date" => Col::To,
        "notes" | "note" | "comment" | "comments" | "description" | "source" => Col::Note,
        "claim_id" | "claim" | "claim_number" | "pcn" | "account" | "encounter" => Col::Claim,
        "date_of_service" | "dos" | "service_date" | "paid_date" | "check_date" => Col::Dos,
        "paid" | "paid_amount" | "payment" | "payment_amount" | "billed" | "charge" | "charges"
        | "billed_amount" | "charge_amount" => Col::Paid,
        "units" | "unit" | "qty" | "quantity" => Col::Units,
        _ => return None,
    };
    Some(c)
}

fn header_cols(header: &[String]) -> HashMap<Col, Vec<usize>> {
    let plain: Vec<Option<Col>> = header.iter().map(|h| column_for(h, false)).collect();
    // "fee" or "amount" is a rate only in a file with no other money column,
    // no claim and no date of service: otherwise it is a charge.
    let weak = !plain.iter().flatten().any(|c| {
        matches!(
            c,
            Col::Rate | Col::Claim | Col::Dos | Col::Paid | Col::Units
        )
    });
    let mut map: HashMap<Col, Vec<usize>> = HashMap::new();
    for (i, h) in header.iter().enumerate() {
        if let Some(c) = column_for(h, weak) {
            map.entry(c).or_default().push(i);
        }
    }
    map
}

/// Whether a CSV is a fee schedule: a procedure code and a rate, and no
/// claims, dates of service or payments.
pub fn is_contract(text: &str) -> bool {
    let t = text.trim_start_matches('\u{feff}').trim_start();
    if t.starts_with("ISA") || t.starts_with("ST*") || t.starts_with("GS*") {
        return false;
    }
    let first = t.lines().next().unwrap_or("");
    let header = records(first, detect_delimiter(first))
        .into_iter()
        .next()
        .unwrap_or_default();
    let map = header_cols(&header);
    map.contains_key(&Col::Code)
        && map.contains_key(&Col::Rate)
        && !map.contains_key(&Col::Claim)
        && !map.contains_key(&Col::Dos)
        && !map.contains_key(&Col::Paid)
}

const MAX_ROW_WARNINGS: usize = 20;

/// Read a fee schedule CSV.
pub fn parse(name: &str, text: &str) -> Result<Parsed, String> {
    let text = text.trim_start_matches('\u{feff}');
    let first = text.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    let delim = detect_delimiter(first);
    let mut rows = records(text, delim)
        .into_iter()
        .filter(|r| r.iter().any(|f| !f.trim().is_empty()));
    let header = rows.next().ok_or("the file is empty")?;
    let map = header_cols(&header);
    let mut missing = Vec::new();
    if !map.contains_key(&Col::Payer) && !map.contains_key(&Col::PayerId) {
        missing.push("payer_name (or payer, insurance)");
    }
    if !map.contains_key(&Col::Code) {
        missing.push("procedure_code (or code, cpt, hcpcs)");
    }
    if !map.contains_key(&Col::Rate) {
        missing.push("rate (or contract_rate, allowed, fee_schedule)");
    }
    if !missing.is_empty() {
        return Err(format!("missing column {}", missing.join("; ")));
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
    let mut out = Parsed::default();
    let mut skipped = 0usize;
    let mut warn = |out: &mut Parsed, msg: String| {
        skipped += 1;
        if skipped <= MAX_ROW_WARNINGS {
            out.warnings.push(msg);
        }
    };
    for (n, row) in rows.enumerate() {
        let row_no = n + 2;
        let code = get(&row, Col::Code).to_ascii_uppercase();
        let payer_name = get(&row, Col::Payer);
        let payer_id = get(&row, Col::PayerId).to_ascii_uppercase();
        let rate_text = get(&row, Col::Rate);
        if code.is_empty() {
            warn(
                &mut out,
                format!("row {row_no}: no procedure code; skipped"),
            );
            continue;
        }
        if payer_name.is_empty() && payer_id.is_empty() {
            warn(&mut out, format!("row {row_no}: no payer; skipped"));
            continue;
        }
        let Some(rate) = parse_money(&rate_text).filter(|r| *r > 0.0) else {
            warn(
                &mut out,
                format!("row {row_no}: no rate for {code} (\"{rate_text}\"); skipped"),
            );
            continue;
        };
        let date = |c: Col, out: &mut Parsed| {
            let t = get(&row, c);
            let d = parse_date(&t);
            if d.is_none() && !t.is_empty() {
                out.warnings
                    .push(format!("row {row_no}: unreadable date \"{t}\"; ignored"));
            }
            d
        };
        let from = date(Col::From, &mut out);
        let to = date(Col::To, &mut out);
        if let (Some(f), Some(t)) = (from, to)
            && t < f
        {
            warn(
                &mut out,
                format!("row {row_no}: {code} ends before it starts; skipped"),
            );
            continue;
        }
        let mut mods: Vec<String> = crate::claims::split_mods(&get(&row, Col::Mods))
            .into_iter()
            .filter(|m| is_pricing_modifier(m))
            .collect();
        mods.sort();
        mods.dedup();
        out.rates.push(Rate {
            payer_name,
            payer_id,
            code,
            mods,
            rate,
            from,
            to,
            note: get(&row, Col::Note),
            file: name.to_string(),
            row: row_no,
        });
    }
    if skipped > MAX_ROW_WARNINGS {
        out.warnings
            .push(format!("{} more rows skipped", skipped - MAX_ROW_WARNINGS));
    }
    if out.rates.is_empty() {
        return Err("no rates could be read".into());
    }
    Ok(out)
}

/// Write rates as a fee schedule CSV in the template's columns.
pub fn to_csv(rates: &[Rate]) -> String {
    let esc = |s: &str| {
        if s.contains([',', '"', '\n']) {
            format!("\"{}\"", s.replace('"', "\"\""))
        } else {
            s.to_string()
        }
    };
    let date = |d: Option<NaiveDate>| d.map(|d| d.to_string()).unwrap_or_default();
    let mut out = String::from(
        "payer_name,payer_id,procedure_code,modifiers,rate,effective_from,effective_to,notes\n",
    );
    for r in rates {
        let _ = writeln!(
            out,
            "{},{},{},{},{:.2},{},{},{}",
            esc(&r.payer_name),
            esc(&r.payer_id),
            esc(&r.code),
            r.mods.join(" "),
            r.rate,
            date(r.from),
            date(r.to),
            esc(&r.note)
        );
    }
    out
}

/// Payer names compared case- and punctuation-blind ("Cobalt Life & Health"
/// is "COBALT LIFE AND HEALTH").
pub fn normalize_name(s: &str) -> String {
    let s = s.to_uppercase().replace('&', " AND ");
    s.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Which of the known payers (key, display name) a name or ID refers to: by
/// ID, then by name, then ("Northwind" for "Northwind Health") by every word
/// of the shorter name appearing in the longer, when only one payer fits.
pub fn match_payer(payers: &[(String, String)], id: &str, name: &str) -> Option<usize> {
    let id = id.trim().to_uppercase();
    if !id.is_empty()
        && let Some(i) = payers.iter().position(|p| p.0.to_uppercase() == id)
    {
        return Some(i);
    }
    let name = normalize_name(name);
    if name.is_empty() {
        return None;
    }
    if let Some(i) = payers
        .iter()
        .position(|p| normalize_name(&p.1) == name || normalize_name(&p.0) == name)
    {
        return Some(i);
    }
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
    let fits: Vec<usize> = payers
        .iter()
        .enumerate()
        .filter(|(_, p)| {
            let theirs = words(&normalize_name(&p.1));
            let (short, long) = if mine.len() <= theirs.len() {
                (&mine, &theirs)
            } else {
                (&theirs, &mine)
            };
            !short.is_empty() && short.iter().all(|w| long.contains(w))
        })
        .map(|(i, _)| i)
        .collect();
    (fits.len() == 1).then(|| fits[0])
}

/// Rates indexed by payer and code, for lookups by date of service.
#[derive(Debug, Default)]
pub struct Index {
    /// (payer index, code) → rates, in effective-date order.
    by_code: HashMap<(usize, String), Vec<Rate>>,
    /// Contract payers that matched no payer in the remittances.
    pub unmatched: Vec<String>,
    /// Payers (by index) with any contracted rate.
    pub payers: Vec<usize>,
}

/// The rate a line is compared with, and the one before it if the
/// contract changed it.
pub struct Found<'a> {
    pub rate: &'a Rate,
    pub previous: Option<&'a Rate>,
}

/// Why a line couldn't be compared with the contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Miss {
    /// The payer has rates, but not for this code on this date.
    NoRate,
    /// The line has a pricing modifier the contract has no rate for.
    Modifier,
}

impl Index {
    pub fn new(rates: &[Rate], payers: &[(String, String)]) -> Index {
        let mut ix = Index::default();
        let mut unmatched: Vec<String> = Vec::new();
        for r in rates {
            match match_payer(payers, &r.payer_id, &r.payer_name) {
                Some(p) => {
                    ix.by_code
                        .entry((p, r.code.clone()))
                        .or_default()
                        .push(r.clone());
                    if !ix.payers.contains(&p) {
                        ix.payers.push(p);
                    }
                }
                None => {
                    let label = if r.payer_name.is_empty() {
                        r.payer_id.clone()
                    } else {
                        r.payer_name.clone()
                    };
                    if !unmatched.contains(&label) {
                        unmatched.push(label);
                    }
                }
            }
        }
        for v in ix.by_code.values_mut() {
            // Stable, so rows with the same start keep the order they were read.
            v.sort_by_key(|r| r.from);
        }
        ix.payers.sort();
        ix.unmatched = unmatched;
        ix
    }

    pub fn is_empty(&self) -> bool {
        self.by_code.is_empty()
    }

    pub fn has_payer(&self, payer: usize) -> bool {
        self.payers.contains(&payer)
    }

    /// The contracted rate for a line: the rate for its code and date of
    /// service whose pricing modifiers the line has (the most specific one
    /// when several fit).
    pub fn find(
        &self,
        payer: usize,
        code: &str,
        line_mods: &[String],
        dos: NaiveDate,
    ) -> Result<Found<'_>, Miss> {
        let rates = self
            .by_code
            .get(&(payer, code.to_string()))
            .ok_or(Miss::NoRate)?;
        let pricing: Vec<&String> = line_mods
            .iter()
            .filter(|m| is_pricing_modifier(m))
            .collect();
        let fits = |r: &Rate| {
            r.mods.iter().all(|m| line_mods.contains(m))
                && pricing.iter().all(|m| r.mods.contains(m))
        };
        let best = rates
            .iter()
            .filter(|r| r.covers(dos) && fits(r))
            // On a tie the row read last wins: a corrected schedule added
            // after the old one replaces it.
            .max_by_key(|r| (r.mods.len(), r.from));
        let Some(rate) = best else {
            let any_date = rates.iter().any(|r| r.covers(dos));
            return Err(if !pricing.is_empty() && any_date {
                Miss::Modifier
            } else {
                Miss::NoRate
            });
        };
        let previous = rates
            .iter()
            .filter(|r| {
                r.mods == rate.mods
                    && r.from < rate.from
                    && r.to.is_none_or(|t| rate.from.is_none_or(|f| t < f))
            })
            .max_by_key(|r| r.from);
        Ok(Found { rate, previous })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn the_template_reads_and_is_recognized() {
        assert!(is_contract(TEMPLATE));
        let p = parse("t.csv", TEMPLATE).unwrap();
        assert_eq!(p.rates.len(), 5);
        assert!(p.warnings.is_empty(), "{:?}", p.warnings);
        assert_eq!(p.rates[3].mods, vec!["26".to_string()]);
        assert_eq!(p.rates[1].from, Some(d(2026, 7, 1)));
        // Neither a remittance CSV nor a claims CSV is a fee schedule.
        assert!(!is_contract(crate::csv::TEMPLATE));
        assert!(!is_contract(crate::claims::TEMPLATE));
    }

    #[test]
    fn export_headers_and_weak_rate_columns() {
        let text =
            "Insurance;CPT;Modifier 1;Fee;Effective Date\nAurora;99214;;$163.75;01/01/2025\n";
        assert!(is_contract(text));
        let p = parse("x.csv", text).unwrap();
        assert_eq!(p.rates[0].rate, 163.75);
        assert_eq!(p.rates[0].from, Some(d(2025, 1, 1)));
        // A "fee" next to a date of service is a charge: that's claims.
        assert!(!is_contract(
            "payer,cpt,fee,dos\nAurora,99214,230,2026-01-01\n"
        ));
    }

    #[test]
    fn lookups_follow_dates_and_pricing_modifiers() {
        let p = parse("t.csv", TEMPLATE).unwrap();
        let payers = vec![
            ("MRDN1".to_string(), "Meridian Mutual".to_string()),
            ("AURHP".to_string(), "Aurora Health Partners".to_string()),
        ];
        let ix = Index::new(&p.rates, &payers);
        assert_eq!(ix.unmatched, vec!["Summit Shield".to_string()]);
        let gp = vec!["GP".to_string()];
        let old = ix.find(0, "97110", &gp, d(2026, 6, 30)).ok().unwrap();
        assert_eq!(old.rate.rate, 35.40);
        assert!(old.previous.is_none());
        let new = ix.find(0, "97110", &gp, d(2026, 7, 1)).ok().unwrap();
        assert_eq!(new.rate.rate, 37.17);
        assert_eq!(new.previous.map(|r| r.rate), Some(35.40));
        // 73721 has only a professional-component rate.
        let pc = vec!["26".to_string(), "RT".to_string()];
        assert_eq!(
            ix.find(1, "73721", &pc, d(2026, 1, 5))
                .ok()
                .unwrap()
                .rate
                .rate,
            80.63
        );
        assert_eq!(
            ix.find(1, "73721", &[], d(2026, 1, 5)).err(),
            Some(Miss::NoRate)
        );
        // 99214 with modifier 52 (reduced service): the contract doesn't say.
        let reduced = vec!["52".to_string()];
        assert_eq!(
            ix.find(1, "99214", &reduced, d(2026, 1, 5)).err(),
            Some(Miss::Modifier)
        );
        assert_eq!(match_payer(&payers, "", "AURORA HEALTH"), Some(1));
    }
}
