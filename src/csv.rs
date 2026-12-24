//! The Payer Drift CSV template: one row per service line.
//!
//! For practices that can export payment detail from their billing system
//! but cannot get 835 files. Rows are grouped back into remittances (payer ×
//! paid date) and claims, then learned exactly like parsed 835s.
//!
//! The reader is forgiving on purpose: it recognizes common column names
//! from billing-system exports, comma, semicolon or tab delimiters, several
//! date formats (including Excel serial dates) and amounts like `$1,234.56`.

use crate::era::{Adjustment, Claim, ParseOutcome, Remittance, Service};
use chrono::{Duration, NaiveDate};
use serde::Serialize;
use std::collections::HashMap;
use std::fmt::Write as _;

/// The downloadable template: the header and a few example rows.
pub const TEMPLATE: &str = include_str!("../examples/template.csv");

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Col {
    PayerName,
    PayerId,
    PaidDate,
    PaymentMethod,
    ClaimId,
    PayerClaimId,
    ClaimStatus,
    ServiceDate,
    Code,
    Modifiers,
    Units,
    Billed,
    Allowed,
    Paid,
    Adjustments,
    Remarks,
}

/// How a column is documented in the dashboard's template guide.
#[derive(Serialize)]
pub struct Column {
    pub name: &'static str,
    /// `required`, `recommended` or `optional`.
    pub need: &'static str,
    pub example: &'static str,
    pub help: &'static str,
    /// Other header names that are read as this column.
    pub aliases: &'static [&'static str],
    #[serde(skip)]
    col: Col,
}

pub const COLUMNS: &[Column] = &[
    Column {
        name: "payer_name",
        need: "required",
        example: "Meridian Mutual",
        help: "The insurer as it appears on the remittance. Rows with the same payer are learned together.",
        aliases: &[
            "payer",
            "insurance",
            "insurance_name",
            "insurer",
            "carrier",
            "plan",
            "plan_name",
            "payor",
            "payor_name",
        ],
        col: Col::PayerName,
    },
    Column {
        name: "payer_id",
        need: "optional",
        example: "MRDN1",
        help: "Payer ID from the ERA or your billing system. Keeps payers apart when names vary.",
        aliases: &[
            "payerid",
            "payer_code",
            "payor_id",
            "plan_id",
            "insurance_id",
        ],
        col: Col::PayerId,
    },
    Column {
        name: "paid_date",
        need: "required",
        example: "2026-03-10",
        help: "Check or EFT date, when the payer made its decision. Changes are dated by it.",
        aliases: &[
            "payment_date",
            "paid_on",
            "remit_date",
            "remittance_date",
            "check_date",
            "eft_date",
            "era_date",
            "adjudication_date",
            "processed_date",
            "process_date",
            "deposit_date",
        ],
        col: Col::PaidDate,
    },
    Column {
        name: "payment_method",
        need: "optional",
        example: "ACH",
        help: "ACH (EFT), CHK, VCC or NON. Used to describe how the payer pays.",
        aliases: &["method", "payment_type", "pay_method"],
        col: Col::PaymentMethod,
    },
    Column {
        name: "claim_id",
        need: "recommended",
        example: "NS26-010825",
        help: "Your claim or account number. Lines with the same claim_id and paid_date form one claim.",
        aliases: &[
            "claim",
            "claim_number",
            "claim_no",
            "patient_control_number",
            "pcn",
            "account_number",
            "account",
            "encounter_id",
            "encounter",
            "invoice",
            "invoice_number",
        ],
        col: Col::ClaimId,
    },
    Column {
        name: "payer_claim_id",
        need: "optional",
        example: "MR260412065402",
        help: "The payer's claim number (ICN). Shown on evidence rows so your team can look claims up.",
        aliases: &[
            "payer_claim_number",
            "icn",
            "tcn",
            "dcn",
            "claim_control_number",
            "payer_icn",
        ],
        col: Col::PayerClaimId,
    },
    Column {
        name: "claim_status",
        need: "optional",
        example: "1",
        help: "835 claim status: 1 processed, 4 denied, 22 reversal. Words such as paid, denied or reversed also work. Blank means processed.",
        aliases: &["status", "clp02"],
        col: Col::ClaimStatus,
    },
    Column {
        name: "date_of_service",
        need: "recommended",
        example: "2026-02-10",
        help: "Needed for days to pay and for fee schedule changes, which apply by date of service.",
        aliases: &[
            "dos",
            "service_date",
            "from_date",
            "dos_from",
            "service_from",
            "date_of_service_from",
            "svc_date",
        ],
        col: Col::ServiceDate,
    },
    Column {
        name: "procedure_code",
        need: "required",
        example: "97110",
        help: "CPT or HCPCS code. Leave blank for a claim-level row.",
        aliases: &[
            "procedure",
            "cpt",
            "cpt_code",
            "hcpcs",
            "hcpcs_code",
            "cpt_hcpcs",
            "code",
            "service_code",
            "proc_code",
        ],
        col: Col::Code,
    },
    Column {
        name: "modifiers",
        need: "optional",
        example: "GP",
        help: "Separate several with spaces or semicolons. Columns named modifier_1 to modifier_4 are combined.",
        aliases: &["modifier", "mods", "mod"],
        col: Col::Modifiers,
    },
    Column {
        name: "units",
        need: "optional",
        example: "2",
        help: "Units billed. Blank means 1. Allowed amounts are compared per unit.",
        aliases: &["unit", "qty", "quantity", "units_billed", "service_units"],
        col: Col::Units,
    },
    Column {
        name: "billed",
        need: "required",
        example: "186.00",
        help: "Charge for the line.",
        aliases: &[
            "billed_amount",
            "charge",
            "charges",
            "charge_amount",
            "submitted",
            "submitted_amount",
            "billed_charge",
            "amount_billed",
        ],
        col: Col::Billed,
    },
    Column {
        name: "allowed",
        need: "optional",
        example: "132.06",
        help: "Allowed amount. If blank, it is worked out as paid plus deductible, coinsurance and copay.",
        aliases: &[
            "allowed_amount",
            "allowable",
            "amount_allowed",
            "contracted_amount",
        ],
        col: Col::Allowed,
    },
    Column {
        name: "paid",
        need: "required",
        example: "105.65",
        help: "What the payer paid for the line: 0 for a denial.",
        aliases: &[
            "paid_amount",
            "payment",
            "payment_amount",
            "insurance_paid",
            "ins_paid",
            "payer_paid",
            "amount_paid",
        ],
        col: Col::Paid,
    },
    Column {
        name: "adjustments",
        need: "recommended",
        example: "CO-45 99.94; PR-2 26.41",
        help: "Adjustment group and reason codes with amounts, separated by semicolons. A code without an amount gets the unpaid balance. This is what denial alerts are built from.",
        aliases: &[
            "adjustment_codes",
            "adjustment_reasons",
            "adjustment_reason_codes",
            "carc",
            "carcs",
            "reason_codes",
            "denial_codes",
            "denial_reason",
            "denial_reasons",
            "cas",
            "adj_codes",
        ],
        col: Col::Adjustments,
    },
    Column {
        name: "remarks",
        need: "optional",
        example: "M15",
        help: "Remark codes (RARC), separated by semicolons.",
        aliases: &["remark_codes", "rarc", "rarcs", "remark", "remark_code"],
        col: Col::Remarks,
    },
];

/// Lowercase, with every run of other characters turned into one `_`.
pub(crate) fn normalize_header(h: &str) -> String {
    let mut out = String::new();
    for c in h.trim_start_matches('\u{feff}').trim().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('_') {
            out.push('_');
        }
    }
    out.trim_matches('_').to_string()
}

fn column_for(header: &str) -> Option<Col> {
    let h = normalize_header(header);
    if h.is_empty() {
        return None;
    }
    if let Some(c) = COLUMNS
        .iter()
        .find(|c| c.name == h || c.aliases.contains(&h.as_str()))
    {
        return Some(c.col);
    }
    // modifier_1, modifier1, mod_2 ...
    let stem = h
        .trim_end_matches(|c: char| c.is_ascii_digit())
        .trim_end_matches('_');
    if stem == "modifier" || stem == "mod" {
        return Some(Col::Modifiers);
    }
    None
}

pub(crate) fn detect_delimiter(first_line: &str) -> char {
    let mut best = (',', 0usize);
    for d in [',', ';', '\t', '|'] {
        let mut n = 0;
        let mut quoted = false;
        for c in first_line.chars() {
            if c == '"' {
                quoted = !quoted;
            } else if c == d && !quoted {
                n += 1;
            }
        }
        if n > best.1 {
            best = (d, n);
        }
    }
    best.0
}

/// RFC 4180 records: quoted fields, doubled quotes, CRLF or LF.
pub(crate) fn records(text: &str, delim: char) -> Vec<Vec<String>> {
    let mut out = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    field.push('"');
                    chars.next();
                } else {
                    quoted = false;
                }
            } else {
                field.push(c);
            }
        } else if c == '"' && field.trim().is_empty() {
            field.clear();
            quoted = true;
        } else if c == delim {
            row.push(std::mem::take(&mut field));
        } else if c == '\n' || c == '\r' {
            if c == '\r' && chars.peek() == Some(&'\n') {
                chars.next();
            }
            row.push(std::mem::take(&mut field));
            out.push(std::mem::take(&mut row));
        } else {
            field.push(c);
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        out.push(row);
    }
    out
}

fn header_map(header: &[String]) -> HashMap<Col, Vec<usize>> {
    let mut map: HashMap<Col, Vec<usize>> = HashMap::new();
    for (i, h) in header.iter().enumerate() {
        if let Some(c) = column_for(h) {
            map.entry(c).or_default().push(i);
        }
    }
    map
}

/// Whether `text` looks like a CSV in this template (or a close export).
pub fn is_template(text: &str) -> bool {
    let text = text.trim_start_matches('\u{feff}').trim_start();
    if text.starts_with("ISA") || text.starts_with("ST*") {
        return false;
    }
    let first = text.lines().next().unwrap_or("");
    let delim = detect_delimiter(first);
    let header = records(first, delim).into_iter().next().unwrap_or_default();
    let map = header_map(&header);
    map.contains_key(&Col::PayerName) && map.contains_key(&Col::Paid)
}

/// Amounts like `1234.5`, `$1,234.50`, `(12.00)` or `12.00-`.
pub fn parse_money(s: &str) -> Option<f64> {
    let t = s.trim();
    if t.is_empty() || t == "-" {
        return None;
    }
    if t.chars().any(|c| c.is_alphabetic()) {
        return None;
    }
    let neg = (t.starts_with('(') && t.ends_with(')')) || t.ends_with('-') || t.starts_with('-');
    let digits: String = t
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    let v: f64 = digits.parse().ok()?;
    Some(if neg { -v } else { v })
}

/// Dates as billing systems export them: ISO, US, compact, month names,
/// timestamps and Excel serial numbers.
pub fn parse_date(s: &str) -> Option<NaiveDate> {
    let mut t = s.trim();
    if t.is_empty() {
        return None;
    }
    // Drop a time part: 2026-03-10T00:00:00, 03/10/2026 12:00 AM.
    if let Some(i) = t
        .find('T')
        .filter(|&i| i >= 8 && t[..i].contains(['-', '/']))
    {
        t = &t[..i];
    }
    if let Some((d, _)) = t
        .split_once(' ')
        .filter(|(d, _)| d.contains(['-', '/', '.']))
    {
        t = d;
    }
    let ok = |d: NaiveDate| {
        (1990..=2100)
            .contains(&chrono::Datelike::year(&d))
            .then_some(d)
    };
    if t.len() == 5 && t.chars().all(|c| c.is_ascii_digit()) {
        let n: i64 = t.parse().ok()?;
        if (20_000..=80_000).contains(&n) {
            return ok(NaiveDate::from_ymd_opt(1899, 12, 30)? + Duration::days(n));
        }
    }
    // Day-first formats last: only when the first part cannot be a month.
    [
        "%Y-%m-%d",
        "%Y/%m/%d",
        "%Y%m%d",
        "%m/%d/%Y",
        "%m-%d-%Y",
        "%m/%d/%y",
        "%d-%b-%Y",
        "%d %b %Y",
        "%b %d %Y",
        "%b %d, %Y",
        "%B %d, %Y",
        "%d.%m.%Y",
        "%d/%m/%Y",
        "%d/%m/%y",
    ]
    .iter()
    .find_map(|f| NaiveDate::parse_from_str(t, f).ok().and_then(ok))
}

fn is_group(t: &str) -> bool {
    matches!(t, "CO" | "PR" | "OA" | "PI" | "CR")
}

fn is_reason(t: &str) -> bool {
    !t.is_empty() && t.len() <= 4 && t.chars().all(|c| c.is_ascii_alphanumeric())
}

/// `CO-45 89.03; PR-2 25.00`, `CO45=89.03`, `CO 97`, `PR-3: $30.00` ...
/// Returns adjustments whose amount may be missing.
pub fn parse_adjustments(s: &str) -> Vec<(String, String, Option<f64>)> {
    // Commas between digits are thousands separators, not list separators.
    let b = s.as_bytes();
    let mut clean = String::with_capacity(s.len());
    for (i, c) in s.char_indices() {
        let between_digits = c == ','
            && i > 0
            && b[i - 1].is_ascii_digit()
            && b.get(i + 1).is_some_and(|d| d.is_ascii_digit());
        if !between_digits {
            clean.push(c);
        }
    }
    let tokens: Vec<String> = clean
        .split(|c: char| c.is_whitespace() || ";|,=:".contains(c))
        .filter(|t| !t.is_empty())
        .map(|t| t.to_ascii_uppercase())
        .collect();
    let mut out: Vec<(String, String, Option<f64>)> = Vec::new();
    let mut pending_group: Option<String> = None;
    for tok in tokens {
        let t = tok.trim_matches(|c: char| c == '-' || c == '_');
        if let (Some(g), Some(rest)) = (t.get(..2), t.get(2..)) {
            let reason = rest.trim_start_matches(['-', '_']);
            if is_group(g) && is_reason(reason) {
                out.push((g.to_string(), reason.to_string(), None));
                pending_group = None;
                continue;
            }
        }
        if is_group(t) {
            pending_group = Some(t.to_string());
            continue;
        }
        if let Some(g) = pending_group.take() {
            if is_reason(t) {
                out.push((g, t.to_string(), None));
                continue;
            }
        }
        if let Some(v) = parse_money(&tok) {
            if let Some(last) = out.last_mut().filter(|a| a.2.is_none()) {
                last.2 = Some(v);
            }
        }
    }
    out
}

fn split_codes(s: &str) -> Vec<String> {
    s.split(|c: char| c.is_whitespace() || ",;|:".contains(c))
        .map(|t| t.trim().to_ascii_uppercase())
        .filter(|t| !t.is_empty())
        .collect()
}

fn claim_status(s: &str) -> u16 {
    let t = s.trim().to_ascii_lowercase();
    if let Ok(n) = t.parse::<u16>() {
        return n;
    }
    match t.as_str() {
        "" | "paid" | "processed" | "primary" | "processed as primary" => 1,
        "secondary" | "processed as secondary" => 2,
        "tertiary" | "processed as tertiary" => 3,
        "denied" | "denial" | "rejected" => 4,
        "reversal" | "reversed" | "void" | "voided" => 22,
        _ => 1,
    }
}

fn payment_method(s: &str) -> String {
    let t = s.trim().to_ascii_uppercase();
    match t.as_str() {
        "ACH" | "EFT" | "DIRECT DEPOSIT" | "CCP" => "ACH".into(),
        "CHK" | "CHECK" | "CHEQUE" | "PAPER" | "PAPER CHECK" => "CHK".into(),
        "VCC" | "VIRTUAL CARD" | "CARD" => "VCC".into(),
        "NON" | "NONE" | "NO PAYMENT" => "NON".into(),
        "FWT" | "WIRE" => "FWT".into(),
        _ => t,
    }
}

const MAX_ROW_WARNINGS: usize = 20;

/// Read a CSV in the template into remittances.
pub fn parse(text: &str) -> Result<ParseOutcome, String> {
    let text = text.trim_start_matches('\u{feff}');
    let first = text.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    let delim = detect_delimiter(first);
    let mut rows = records(text, delim)
        .into_iter()
        .filter(|r| r.iter().any(|f| !f.trim().is_empty()));
    let header = rows.next().ok_or("the file is empty")?;
    let map = header_map(&header);

    let missing: Vec<String> = COLUMNS
        .iter()
        .filter(|c| c.need == "required" && !map.contains_key(&c.col))
        .map(|c| {
            format!(
                "{} (or {})",
                c.name,
                c.aliases
                    .iter()
                    .take(3)
                    .copied()
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })
        .collect();
    if !missing.is_empty() {
        return Err(format!("missing column {}", missing.join("; ")));
    }

    let mut out = ParseOutcome::default();
    if !map.contains_key(&Col::ClaimId) {
        out.warnings
            .push("no claim_id column: each row is treated as its own claim".into());
    }
    if !map.contains_key(&Col::ServiceDate) {
        out.warnings.push(
            "no date_of_service column: days to pay and fee schedule changes cannot be learned"
                .into(),
        );
    }
    if !map.contains_key(&Col::Adjustments) {
        out.warnings
            .push("no adjustments column: denial reasons cannot be learned".into());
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

    let mut remit_ix: HashMap<(String, NaiveDate, String), usize> = HashMap::new();
    let mut claim_ix: HashMap<(usize, String, String, u16), usize> = HashMap::new();
    let mut skipped = 0usize;
    let mut skip = |out: &mut ParseOutcome, line: usize, why: String| {
        skipped += 1;
        if skipped <= MAX_ROW_WARNINGS {
            out.warnings.push(format!("row {line}: {why}; skipped"));
        }
    };

    for (n, row) in rows.enumerate() {
        let line = n + 2;
        let payer_name = get(&row, Col::PayerName);
        if payer_name.is_empty() {
            skip(&mut out, line, "no payer_name".into());
            continue;
        }
        let paid_raw = get(&row, Col::PaidDate);
        let Some(paid_date) = parse_date(&paid_raw) else {
            skip(
                &mut out,
                line,
                format!("can't read paid_date \u{201c}{paid_raw}\u{201d}"),
            );
            continue;
        };
        let billed_raw = get(&row, Col::Billed);
        let paid_raw_amt = get(&row, Col::Paid);
        let Some(billed) = parse_money(&billed_raw) else {
            skip(
                &mut out,
                line,
                format!("can't read billed \u{201c}{billed_raw}\u{201d}"),
            );
            continue;
        };
        let paid = if paid_raw_amt.is_empty() {
            Some(0.0)
        } else {
            parse_money(&paid_raw_amt)
        };
        let Some(paid) = paid else {
            skip(
                &mut out,
                line,
                format!("can't read paid \u{201c}{paid_raw_amt}\u{201d}"),
            );
            continue;
        };
        let dos_raw = get(&row, Col::ServiceDate);
        let dos = parse_date(&dos_raw);
        if dos.is_none() && !dos_raw.is_empty() {
            skip(
                &mut out,
                line,
                format!("can't read date_of_service \u{201c}{dos_raw}\u{201d}"),
            );
            continue;
        }

        // Adjustments: a code without an amount takes the unpaid balance.
        let mut parsed = parse_adjustments(&get(&row, Col::Adjustments));
        let known: f64 = parsed.iter().filter_map(|a| a.2).sum();
        let blanks = parsed.iter().filter(|a| a.2.is_none()).count();
        let rest = ((billed - paid - known) / blanks.max(1) as f64).max(0.0);
        let adjustments: Vec<Adjustment> = parsed
            .drain(..)
            .map(|(group, reason, amt)| Adjustment {
                group,
                reason,
                amount: amt.unwrap_or(rest),
            })
            .collect();

        let code = get(&row, Col::Code).to_ascii_uppercase();
        let units = parse_money(&get(&row, Col::Units))
            .filter(|u| *u > 0.0)
            .unwrap_or(1.0);
        let svc = Service {
            qualifier: "HC".into(),
            code: if code.is_empty() {
                "(CLAIM)".into()
            } else {
                code
            },
            modifiers: split_codes(&get(&row, Col::Modifiers)),
            charge: billed,
            paid,
            units,
            billed_code: None,
            service_date: dos,
            allowed: parse_money(&get(&row, Col::Allowed)),
            adjustments,
            remarks: split_codes(&get(&row, Col::Remarks)),
        };

        let payer_id = get(&row, Col::PayerId);
        let method = payment_method(&get(&row, Col::PaymentMethod));
        let key = if payer_id.is_empty() {
            payer_name.to_uppercase()
        } else {
            payer_id.clone()
        };
        let r = *remit_ix
            .entry((key, paid_date, method.clone()))
            .or_insert_with(|| {
                out.remittances.push(Remittance {
                    payer_name: payer_name.clone(),
                    payer_id: payer_id.clone(),
                    payment_date: Some(paid_date),
                    payment_method: method.clone(),
                    ..Default::default()
                });
                out.remittances.len() - 1
            });
        let mut claim_id = get(&row, Col::ClaimId);
        if claim_id.is_empty() {
            claim_id = format!("ROW-{line}");
        }
        let payer_claim_id = get(&row, Col::PayerClaimId);
        let status = claim_status(&get(&row, Col::ClaimStatus));
        let rem = &mut out.remittances[r];
        rem.total_paid += paid;
        let c = *claim_ix
            .entry((r, claim_id.clone(), payer_claim_id.clone(), status))
            .or_insert_with(|| {
                rem.claims.push(Claim {
                    pcn: claim_id,
                    status,
                    payer_claim_id,
                    ..Default::default()
                });
                rem.claims.len() - 1
            });
        let claim = &mut rem.claims[c];
        claim.charge += svc.charge;
        claim.paid += svc.paid;
        claim.patient_resp += svc
            .adjustments
            .iter()
            .filter(|a| a.group == "PR")
            .map(|a| a.amount)
            .sum::<f64>();
        claim.services.push(svc);
    }
    if skipped > MAX_ROW_WARNINGS {
        out.warnings
            .push(format!("{} more rows skipped", skipped - MAX_ROW_WARNINGS));
    }
    if out.remittances.is_empty() {
        return Err("no usable rows".into());
    }
    Ok(out)
}

fn field(s: &str) -> String {
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn money(v: f64) -> String {
    let v = (v * 100.0).round() / 100.0;
    format!("{v:.2}")
}

/// Write parsed 835 remittances as template rows. Claim-level adjustments
/// and remarks are spread over the claim's lines, as the model does.
pub fn to_csv(remittances: &[Remittance]) -> String {
    let mut out = COLUMNS.iter().map(|c| c.name).collect::<Vec<_>>().join(",");
    out.push('\n');
    for rem in remittances {
        let Some(paid_date) = rem.effective_date() else {
            continue;
        };
        for claim in &rem.claims {
            let first_dos = claim
                .services
                .iter()
                .filter_map(|s| s.service_date)
                .min()
                .or(claim.statement_start);
            let claim_only;
            let services: &[Service] = if claim.services.is_empty() {
                claim_only = [Service {
                    charge: claim.charge,
                    paid: claim.paid,
                    units: 1.0,
                    service_date: claim.statement_start,
                    ..Default::default()
                }];
                &claim_only
            } else {
                &claim.services
            };
            let n = services.len() as f64;
            for svc in services {
                let adjustments = svc
                    .adjustments
                    .iter()
                    .map(|a| (a, a.amount))
                    .chain(claim.adjustments.iter().map(|a| (a, a.amount / n)))
                    .map(|(a, amt)| format!("{}-{} {}", a.group, a.reason, money(amt)))
                    .collect::<Vec<_>>()
                    .join("; ");
                let mut remarks = svc.remarks.clone();
                remarks.extend(claim.remarks.iter().cloned());
                let cells = [
                    field(&rem.payer_name),
                    field(&rem.payer_id),
                    paid_date.format("%Y-%m-%d").to_string(),
                    field(&rem.payment_method),
                    field(&claim.pcn),
                    field(&claim.payer_claim_id),
                    claim.status.to_string(),
                    svc.service_date
                        .or(first_dos)
                        .map(|d| d.format("%Y-%m-%d").to_string())
                        .unwrap_or_default(),
                    field(&svc.code),
                    field(&svc.modifiers.join(" ")),
                    if svc.units > 0.0 {
                        format!("{}", svc.units)
                    } else {
                        "1".into()
                    },
                    money(svc.charge),
                    svc.allowed.map(money).unwrap_or_default(),
                    money(svc.paid),
                    field(&adjustments),
                    field(&remarks.join("; ")),
                ];
                let _ = writeln!(out, "{}", cells.join(","));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn template_parses() {
        let out = parse(TEMPLATE).expect("template parses");
        assert!(out.warnings.is_empty(), "{:?}", out.warnings);
        assert_eq!(
            out.remittances.len(),
            4,
            "one remittance per payer and paid date"
        );
        let meridian = &out.remittances[0];
        assert_eq!(meridian.payer_id, "MRDN1");
        assert_eq!(meridian.claims.len(), 2);
        let denied = &meridian.claims[1].services[1];
        assert_eq!(denied.code, "97110");
        assert_eq!(denied.adjustments[0].key(), "CO-97");
        assert_eq!(denied.remarks, vec!["M15"]);
        // A code without an amount takes the unpaid balance.
        let summit = out
            .remittances
            .iter()
            .find(|r| r.payer_id == "SMMT7")
            .unwrap();
        assert_eq!(summit.claims[0].status, 4);
        assert!((summit.claims[0].services[0].adjustments[0].amount - 240.0).abs() < 1e-9);
    }

    #[test]
    fn reads_billing_system_exports() {
        let text = "\u{feff}Insurance;Check Date;Account #;DOS;CPT Code;Modifier 1;Modifier 2;Charge;Ins Paid;Denial Codes\n\
                    \"Aurora Health Partners\";03/12/2026;A-1;2/26/26;99214;25;;\"$1,240.00\";$0.00;\"CO 50\"\n\
                    Aurora Health Partners;46093;A-2;2026-02-27;97110;GP;59;186;(10.00);PR-204: 186\n";
        let out = parse(text).expect("parses");
        assert_eq!(
            out.remittances.len(),
            1,
            "{:?}",
            out.remittances
                .iter()
                .map(|r| r.payment_date)
                .collect::<Vec<_>>()
        );
        let svc = &out.remittances[0].claims[0].services[0];
        assert_eq!(svc.charge, 1240.0);
        assert_eq!(svc.modifiers, vec!["25"]);
        assert_eq!(svc.service_date, NaiveDate::from_ymd_opt(2026, 2, 26));
        assert_eq!(svc.adjustments[0].key(), "CO-50");
        assert_eq!(svc.adjustments[0].amount, 1240.0);
        let second = &out.remittances[0].claims[1].services[0];
        assert_eq!(second.modifiers, vec!["GP", "59"]);
        assert_eq!(second.paid, -10.0);
        assert_eq!(second.adjustments[0].key(), "PR-204");
    }

    #[test]
    fn adjustments_and_dates() {
        let a = parse_adjustments("CO-45 1,089.03; PR2=25.00 | OA 23: $4.10, CO-97");
        let keys: Vec<String> = a
            .iter()
            .map(|x| format!("{}-{} {:?}", x.0, x.1, x.2))
            .collect();
        assert_eq!(
            keys,
            vec![
                "CO-45 Some(1089.03)",
                "PR-2 Some(25.0)",
                "OA-23 Some(4.1)",
                "CO-97 None"
            ]
        );
        let d = |y, m, dd| NaiveDate::from_ymd_opt(y, m, dd);
        assert_eq!(parse_date("2026-03-10T00:00:00"), d(2026, 3, 10));
        assert_eq!(parse_date("03/10/2026 12:00 AM"), d(2026, 3, 10));
        assert_eq!(parse_date("20260310"), d(2026, 3, 10));
        assert_eq!(parse_date("10-Mar-2026"), d(2026, 3, 10));
        assert_eq!(parse_date("25/03/2026"), d(2026, 3, 25));
        assert_eq!(parse_date("46091"), d(2026, 3, 10));
        assert_eq!(parse_date("not a date"), None);
        assert_eq!(parse_money("(12.50)"), Some(-12.5));
        assert_eq!(parse_money("$1,234.56"), Some(1234.56));
    }

    #[test]
    fn rejects_other_csvs() {
        assert!(!is_template("name,email\na,b\n"));
        assert!(is_template(TEMPLATE));
        let err = parse("payer,paid\nX,1\n").unwrap_err();
        assert!(err.contains("paid_date"), "{err}");
    }
}
