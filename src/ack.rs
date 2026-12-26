//! Acknowledgments of claims sent: the 999 a clearinghouse returns for each
//! 837 it receives, and the 277CA (or a 277 status response) that says, claim
//! by claim, whether the clearinghouse or the payer accepted or rejected it.
//!
//! Patient and subscriber names (NM1*QC, NM1*IL) are never read.

use crate::x12;
use chrono::NaiveDate;
use serde::Serialize;

/// What was read from one file of acknowledgments.
#[derive(Debug, Clone, Default)]
pub struct AckFile {
    /// `999`, `277CA`, `277` (a status response), or `999 + 277CA`.
    pub format: &'static str,
    /// Who sent the acknowledgments: the 999's sender, or the 277's
    /// information sources.
    pub sources: Vec<String>,
    pub batches: Vec<BatchAck>,
    pub claims: Vec<ClaimAck>,
    pub warnings: Vec<String>,
}

impl AckFile {
    pub fn latest(&self) -> Option<NaiveDate> {
        let b = self.batches.iter().filter_map(|b| b.date);
        let c = self.claims.iter().filter_map(|c| c.date);
        b.chain(c).max()
    }
}

/// A 999's answer for one 837 transaction set (or, without AK2, for its
/// whole functional group).
#[derive(Debug, Clone, Default)]
pub struct BatchAck {
    /// AK102: the group control number of the 837 (its GS06).
    pub group: String,
    /// AK202: the transaction set control number (the 837's ST02).
    pub set: Option<String>,
    /// IK501 (or AK901 without AK2): A accepted, E accepted with errors,
    /// R, M, W or X rejected, P partly accepted.
    pub code: String,
    pub date: Option<NaiveDate>,
    pub sender: String,
    pub errors: Vec<SyntaxError>,
    /// Index of the file in `Dataset::files`, once added.
    pub file: u32,
}

impl BatchAck {
    pub fn rejected(&self) -> bool {
        matches!(self.code.as_str(), "R" | "M" | "W" | "X")
    }
}

/// One error a 999 reports (IK3 with its IK4 and CTX).
#[derive(Debug, Clone, Default, Serialize)]
pub struct SyntaxError {
    pub segment: String,
    pub position: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub loop_id: String,
    pub code: String,
    /// The element in error, as `NM109`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub element: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub element_code: String,
    /// The claim the error is in, from CTX*CLM01.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub claim: String,
    pub text: String,
}

/// One status of a claim or line: a category (A2, A7, P1, F1...), a status
/// code and the entity it is about.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Status {
    pub category: String,
    pub code: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub entity: String,
}

impl Status {
    /// `A7:164:IL`, as the 277 writes it.
    pub fn key(&self) -> String {
        let mut s = format!("{}:{}", self.category, self.code);
        if !self.entity.is_empty() {
            s.push(':');
            s.push_str(&self.entity);
        }
        s
    }

    /// What the status means, in a sentence fragment.
    pub fn text(&self) -> String {
        let cat = category_text(&self.category);
        let status = status_text(&self.code);
        let entity = entity_text(&self.entity);
        // "Forwarded to another entity: forwarded to the entity (payer)"
        // reads better as "Forwarded to the payer".
        if let (Some(s), Some(e)) = (status, entity)
            && s.starts_with("forwarded to the entity")
        {
            return format!("Forwarded to the {e}");
        }
        let mut out = cat.to_string();
        match status {
            // A2:20 is "accepted for processing" twice.
            Some(c) if c.eq_ignore_ascii_case(cat) => {}
            Some(c) => out = format!("{out}: {c}"),
            None if !self.code.is_empty() => out = format!("{out}: status code {}", self.code),
            None => {}
        }
        if let Some(e) = entity {
            out = format!("{out} ({e})");
        }
        out
    }
}

/// Where a claim stood in an acknowledgment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    /// Received or forwarded, not yet accepted for processing (A0, A1).
    Received,
    /// Accepted into adjudication (A2, A5), or a status that shows the payer
    /// has the claim (pending, finalized, information requested).
    Accepted,
    /// Rejected, never entered for processing (A3, A6, A7, A8).
    Rejected,
    /// Not found by the payer (A4).
    NotFound,
    /// No answer possible (E0 to E4).
    Error,
}

pub fn stage_of(category: &str) -> Option<Stage> {
    let c = category.trim().to_ascii_uppercase();
    // The claim status category codes (x12.org/codes): DR are the same
    // acknowledgments for data reporting; X0 is only a supplemental message.
    Some(match c.as_str() {
        "A0" | "A1" | "DR01" => Stage::Received,
        "A2" | "A5" | "DR02" | "DR08" => Stage::Accepted,
        "A3" | "A6" | "A7" | "A8" | "DR03" | "DR05" | "DR06" | "DR07" => Stage::Rejected,
        // Finalized, but the payer cannot process it: not on file to be paid.
        "F5" => Stage::Rejected,
        "A4" | "DR04" | "D0" => Stage::NotFound,
        _ if c.starts_with('E') => Stage::Error,
        _ if c.starts_with('P') || c.starts_with('F') || c.starts_with('R') => Stage::Accepted,
        _ => return None,
    })
}

/// A 277's statuses for one claim.
#[derive(Debug, Clone, Default)]
pub struct ClaimAck {
    /// The practice's claim number: REF*EJ when present (status
    /// responses), else the claim's TRN02 (the 277CA echoes CLM01 there).
    pub claim_id: String,
    /// Who sent it: the 277's information source (2100A).
    pub source: String,
    pub source_id: String,
    /// The information source is a payer (NM1*PR), not a clearinghouse.
    pub by_payer: bool,
    /// The 837 batch it acknowledges: 2200B TRN02, the 837's BHT03.
    pub batch: String,
    pub date: Option<NaiveDate>,
    pub statuses: Vec<Status>,
    /// STC04: the total charge acknowledged.
    pub charge: Option<f64>,
    /// REF*1K: the payer's claim number.
    pub payer_claim_id: String,
    /// REF*D9: the clearinghouse's trace number.
    pub trace: String,
    pub dos: Option<NaiveDate>,
    pub lines: Vec<LineAck>,
    pub file: u32,
}

impl ClaimAck {
    /// The claim's stage: the first status that has one.
    pub fn stage(&self) -> Option<Stage> {
        self.statuses.iter().find_map(|s| stage_of(&s.category))
    }

    /// Rejected or not found, at claim level or on any line.
    pub fn refused(&self) -> bool {
        matches!(self.stage(), Some(Stage::Rejected | Stage::NotFound))
    }
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct LineAck {
    pub code: String,
    pub charge: f64,
    pub statuses: Vec<Status>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dos: Option<NaiveDate>,
}

/// Whether the text is an X12 999 or 277.
pub fn is_ack(text: &str) -> bool {
    let t = text.trim_start_matches('\u{feff}').trim_start();
    if !(t.starts_with("ISA") || t.starts_with("ST") || t.starts_with("GS")) {
        return false;
    }
    let head: String = t.chars().take(4000).collect();
    let cut = head
        .rfind(['~', '\n'])
        .map_or(head.as_str(), |i| &head[..i]);
    x12::segments(cut).is_ok_and(|(_, segs)| {
        segs.iter()
            .any(|s| s.id == "ST" && matches!(s.el(1), "999" | "277"))
    })
}

fn ymd(v: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(v.trim(), "%Y%m%d").ok()
}

/// D8 or the start of an RD8.
fn period(qualifier: &str, v: &str) -> Option<NaiveDate> {
    match qualifier {
        "RD8" => ymd(v.split('-').next().unwrap_or("")),
        _ => ymd(v),
    }
}

fn status_at(s: &x12::Segment<'_>, el: usize) -> Option<Status> {
    let c = s.comps(el);
    let category = c.first().copied().unwrap_or("").trim().to_ascii_uppercase();
    if category.is_empty() {
        return None;
    }
    Some(Status {
        category,
        code: c.get(1).copied().unwrap_or("").trim().to_string(),
        entity: c.get(2).copied().unwrap_or("").trim().to_ascii_uppercase(),
    })
}

/// Every status on an STC: STC01, STC10 and STC11.
fn statuses(s: &x12::Segment<'_>) -> Vec<Status> {
    [1, 10, 11]
        .into_iter()
        .filter_map(|i| status_at(s, i))
        .collect()
}

pub fn parse(text: &str) -> Result<AckFile, String> {
    let (_, segs) = x12::segments(text).map_err(|e| e.to_string())?;
    let mut out = AckFile::default();
    let mut has_999 = false;
    let mut has_277ca = false;
    let mut has_277 = false;

    // 999 state.
    let mut sender = String::new();
    let mut group_date: Option<NaiveDate> = None;
    let mut group: Option<String> = None;
    let mut sets_in_group = 0usize;
    let mut cur_set: Option<BatchAck> = None;
    let mut cur_err: Option<SyntaxError> = None;

    // 277 state.
    let mut in_277 = false;
    let mut level = String::new();
    let mut source = (String::new(), String::new(), false);
    let mut batch = String::new();
    let mut bht_date: Option<NaiveDate> = None;
    let mut claim: Option<ClaimAck> = None;
    let mut line: Option<LineAck> = None;

    fn end_error(set: &mut Option<BatchAck>, err: &mut Option<SyntaxError>) {
        if let (Some(s), Some(mut e)) = (set.as_mut(), err.take()) {
            e.text = error_text(&e);
            s.errors.push(e);
        }
    }
    fn end_line(claim: &mut Option<ClaimAck>, line: &mut Option<LineAck>) {
        if let (Some(c), Some(l)) = (claim.as_mut(), line.take()) {
            c.lines.push(l);
        }
    }
    let end_claim =
        |out: &mut AckFile, claim: &mut Option<ClaimAck>, line: &mut Option<LineAck>| {
            end_line(claim, line);
            if let Some(c) = claim.take()
                && !c.claim_id.is_empty()
            {
                out.claims.push(c);
            }
        };

    for s in &segs {
        match s.id {
            "ISA" => sender = s.el(6).trim().to_string(),
            "GS" => {
                group_date = ymd(s.el(4));
                if !s.el(2).trim().is_empty() {
                    sender = s.el(2).trim().to_string();
                }
            }
            "ST" => {
                end_claim(&mut out, &mut claim, &mut line);
                in_277 = s.el(1) == "277";
                if s.el(1) == "999" {
                    has_999 = true;
                } else if in_277 {
                    if s.el(3).contains("X214") {
                        has_277ca = true;
                    } else {
                        has_277 = true;
                    }
                }
                level.clear();
                batch.clear();
                bht_date = group_date;
                source = (String::new(), String::new(), false);
            }
            // 999
            "AK1" if !in_277 => {
                group = (s.el(1) == "HC" || s.el(1).is_empty()).then(|| s.el(2).trim().to_string());
                sets_in_group = 0;
            }
            "AK2" if !in_277 => {
                end_error(&mut cur_set, &mut cur_err);
                if let Some(b) = cur_set.take() {
                    out.batches.push(b);
                }
                if let Some(g) = &group {
                    sets_in_group += 1;
                    cur_set = Some(BatchAck {
                        group: g.clone(),
                        set: Some(s.el(2).trim().to_string()),
                        date: group_date,
                        sender: sender.clone(),
                        ..Default::default()
                    });
                }
            }
            "IK3" if !in_277 => {
                end_error(&mut cur_set, &mut cur_err);
                cur_err = Some(SyntaxError {
                    segment: s.el(1).to_string(),
                    position: s.el(2).to_string(),
                    loop_id: s.el(3).to_string(),
                    code: s.el(4).to_string(),
                    ..Default::default()
                });
            }
            "CTX" if !in_277 => {
                if s.comp(1, 1) == "CLM01"
                    && let Some(e) = cur_err.as_mut()
                {
                    e.claim = s.comp(1, 2).trim().to_string();
                }
            }
            "IK4" if !in_277 => {
                // Each element error gets its own entry, with its segment's
                // place and claim.
                if cur_err.as_ref().is_some_and(|e| !e.element.is_empty()) {
                    let mut next = cur_err.clone().unwrap_or_default();
                    end_error(&mut cur_set, &mut cur_err);
                    next.element.clear();
                    next.element_code.clear();
                    next.text.clear();
                    cur_err = Some(next);
                }
                let e = cur_err.get_or_insert_with(SyntaxError::default);
                let pos = s.comp(1, 1);
                e.element = if pos.is_empty() {
                    String::new()
                } else {
                    format!("{}{:0>2}", e.segment, pos)
                };
                e.element_code = s.el(3).to_string();
            }
            "IK5" if !in_277 => {
                end_error(&mut cur_set, &mut cur_err);
                if let Some(b) = cur_set.as_mut() {
                    b.code = s.el(1).trim().to_string();
                }
            }
            "AK9" if !in_277 => {
                end_error(&mut cur_set, &mut cur_err);
                if let Some(b) = cur_set.take() {
                    out.batches.push(b);
                }
                if let (Some(g), 0) = (&group, sets_in_group) {
                    out.batches.push(BatchAck {
                        group: g.clone(),
                        set: None,
                        code: s.el(1).trim().to_string(),
                        date: group_date,
                        sender: sender.clone(),
                        ..Default::default()
                    });
                }
                group = None;
            }
            // 277
            "BHT" if in_277 => bht_date = ymd(s.el(4)).or(group_date),
            "HL" if in_277 => {
                end_claim(&mut out, &mut claim, &mut line);
                level = s.el(3).trim().to_string();
            }
            "NM1" if in_277 && level == "20" => {
                let name = s.el(3).trim();
                source = (
                    crate::model::display_name(name),
                    s.el(9).trim().to_string(),
                    s.el(1) == "PR",
                );
                if !name.is_empty() && !out.sources.contains(&source.0) {
                    out.sources.push(source.0.clone());
                }
            }
            "TRN" if in_277 && level == "21" => batch = s.el(2).trim().to_string(),
            "TRN" if in_277 && matches!(level.as_str(), "PT" | "22" | "23") => {
                end_claim(&mut out, &mut claim, &mut line);
                claim = Some(ClaimAck {
                    claim_id: s.el(2).trim().to_string(),
                    source: source.0.clone(),
                    source_id: source.1.clone(),
                    by_payer: source.2,
                    batch: batch.clone(),
                    date: bht_date,
                    ..Default::default()
                });
            }
            "STC" if in_277 => {
                let st = statuses(s);
                if let Some(l) = line.as_mut() {
                    l.statuses.extend(st);
                } else if let Some(c) = claim.as_mut() {
                    if c.statuses.is_empty() {
                        c.date = ymd(s.el(2)).or(c.date);
                        c.charge = s.el(4).trim().parse().ok();
                    }
                    c.statuses.extend(st);
                }
            }
            "REF" if in_277 && line.is_none() => {
                if let Some(c) = claim.as_mut() {
                    let v = s.el(2).trim().to_string();
                    match s.el(1) {
                        "1K" => c.payer_claim_id = v,
                        "D9" => c.trace = v,
                        "EJ" if !v.is_empty() => c.claim_id = v,
                        _ => {}
                    }
                }
            }
            "DTP" if in_277 && s.el(1) == "472" => {
                let d = period(s.el(2), s.el(3));
                if let Some(l) = line.as_mut() {
                    l.dos = d.or(l.dos);
                } else if let Some(c) = claim.as_mut() {
                    c.dos = d.or(c.dos);
                }
            }
            "SVC" if in_277 && claim.is_some() => {
                end_line(&mut claim, &mut line);
                let comps = s.comps(1);
                let code = if comps.len() > 1 {
                    comps[1]
                } else {
                    comps.first().copied().unwrap_or("")
                };
                line = Some(LineAck {
                    code: code.trim().to_ascii_uppercase(),
                    charge: s.el(2).trim().parse().unwrap_or(0.0),
                    ..Default::default()
                });
            }
            "SE" => {
                end_claim(&mut out, &mut claim, &mut line);
                end_error(&mut cur_set, &mut cur_err);
                if let Some(b) = cur_set.take() {
                    out.batches.push(b);
                }
                in_277 = false;
            }
            _ => {}
        }
    }
    end_claim(&mut out, &mut claim, &mut line);
    end_error(&mut cur_set, &mut cur_err);
    if let Some(b) = cur_set.take() {
        out.batches.push(b);
    }
    if has_999 && !sender.is_empty() && out.sources.is_empty() {
        out.sources.push(sender_name(&sender));
    }
    out.format = match (has_999, has_277ca, has_277) {
        (true, false, false) => "999",
        (false, true, false) => "277CA",
        (false, false, true) => "277",
        (true, _, _) => "999 + 277",
        _ => "277",
    };
    if !has_999 && !has_277ca && !has_277 {
        return Err("no 999 or 277 transaction set found".into());
    }
    if out.batches.is_empty() && out.claims.is_empty() {
        return Err(if has_999 {
            "no acknowledgment of an 837 (AK1*HC) found".into()
        } else {
            "no claim statuses found".into()
        });
    }
    Ok(out)
}

fn sender_name(id: &str) -> String {
    id.trim().to_string()
}

/// A 999 error in words: where it is and what is wrong.
pub fn error_text(e: &SyntaxError) -> String {
    let mut place = format!("{} segment {}", e.segment, e.position);
    if !e.loop_id.is_empty() {
        place = match loop_text(&e.loop_id) {
            Some(l) => format!("{place} in loop {} ({l})", e.loop_id),
            None => format!("{place} in loop {}", e.loop_id),
        };
    }
    let what = if e.element.is_empty() {
        segment_error_text(&e.code)
            .map(str::to_string)
            .unwrap_or_else(|| format!("segment error {}", e.code))
    } else {
        let why = element_error_text(&e.element_code)
            .map(str::to_string)
            .unwrap_or_else(|| format!("element error {}", e.element_code));
        format!("{} {}", e.element, why.to_lowercase())
    };
    let mut out = format!("{place}: {what}");
    if !e.claim.is_empty() {
        out.push_str(&format!(" (claim {})", e.claim));
    }
    out
}

/// 837P and 837I loops a 999 names.
pub fn loop_text(id: &str) -> Option<&'static str> {
    Some(match id {
        "1000A" => "submitter",
        "1000B" => "receiver",
        "2000A" => "billing provider level",
        "2010AA" => "billing provider",
        "2010AB" => "pay-to address",
        "2010AC" => "pay-to plan",
        "2000B" => "subscriber level",
        "2010BA" => "subscriber",
        "2010BB" => "payer",
        "2000C" => "patient level",
        "2010CA" => "patient",
        "2300" => "claim",
        "2310A" => "referring provider",
        "2310B" => "rendering provider",
        "2310C" => "service facility",
        "2320" => "other subscriber",
        "2330A" => "other subscriber name",
        "2330B" => "other payer",
        "2400" => "service line",
        "2410" => "drug",
        "2420A" => "line rendering provider",
        "2430" => "line adjudication",
        _ => return None,
    })
}

/// IK304: segment syntax errors.
pub fn segment_error_text(code: &str) -> Option<&'static str> {
    Some(match code {
        "1" => "Unrecognized segment ID",
        "2" => "Unexpected segment",
        "3" => "Required segment missing",
        "4" => "Loop occurs over maximum times",
        "5" => "Segment exceeds maximum use",
        "6" => "Segment not in defined transaction set",
        "7" => "Segment not in proper sequence",
        "8" => "Segment has data element errors",
        "I4" => "Implementation \"not used\" segment present",
        "I6" => "Implementation dependent segment missing",
        "I7" => "Implementation loop occurs under minimum times",
        "I8" => "Implementation segment below minimum use",
        "I9" => "Implementation dependent \"not used\" segment present",
        _ => return None,
    })
}

/// IK403: element syntax errors.
pub fn element_error_text(code: &str) -> Option<&'static str> {
    Some(match code {
        "1" => "Required data element missing",
        "2" => "Conditional required data element missing",
        "3" => "Too many data elements",
        "4" => "Data element too short",
        "5" => "Data element too long",
        "6" => "Invalid character in data element",
        "7" => "Invalid code value",
        "8" => "Invalid date",
        "9" => "Invalid time",
        "10" => "Exclusion condition violated",
        "12" => "Too many repetitions",
        "13" => "Too many components",
        "I6" => "Code value not used in implementation",
        "I9" => "Implementation dependent data element missing",
        "I10" => "Implementation \"not used\" data element present",
        "I11" => "Implementation too few repetitions",
        "I12" => "Implementation pattern match failure",
        "I13" => "Implementation dependent \"not used\" data element present",
        _ => return None,
    })
}

/// IK501 and AK901.
pub fn ack_code_text(code: &str) -> &'static str {
    match code {
        "A" => "Accepted",
        "E" => "Accepted with errors noted",
        "P" => "Partially accepted",
        "R" => "Rejected",
        "M" => "Rejected: message authentication code failed",
        "W" => "Rejected: failed validity tests",
        "X" => "Rejected: content could not be analyzed after decryption",
        _ => "Unknown acknowledgment code",
    }
}

/// Claim status category codes, in plain words.
pub fn category_text(code: &str) -> &'static str {
    match code {
        "A0" => "Forwarded to another entity",
        "A1" => "Received, not yet accepted for processing",
        "A2" => "Accepted for processing",
        "A3" => "Rejected as unprocessable",
        "A4" => "Not found",
        "A5" => "Split on acceptance",
        "A6" => "Rejected for missing information",
        "A7" => "Rejected for invalid information",
        "A8" => "Rejected for a relational field in error",
        "DR01" => "Received for data reporting, not yet accepted",
        "DR02" => "Accepted for data reporting",
        "DR03" => "Rejected for data reporting as unprocessable",
        "DR04" => "Not found in data reporting",
        "DR05" => "Rejected for data reporting for missing information",
        "DR06" => "Rejected for data reporting for invalid information",
        "DR07" => "Rejected for data reporting for a relational field in error",
        "DR08" => "Accepted for data reporting with a warning",
        "D0" => "Data search unsuccessful",
        "P0" | "P1" => "Pending",
        "P2" => "Pending payer review",
        "P3" => "Pending information requested from the provider",
        "P4" => "Pending information requested from the patient",
        "P5" => "Pending: payer administrative or system hold",
        "F0" => "Finalized",
        "F1" => "Finalized: paid",
        "F2" => "Finalized: denied",
        "F3" => "Finalized: revised",
        "F3F" => "Finalized: forwarded to the next payer",
        "F3N" => "Finalized: not forwarded",
        "F4" => "Finalized: no payment forthcoming",
        "F5" => "Finalized: cannot process",
        "RQ" => "General question",
        c if c.starts_with('R') => "Additional information requested",
        "E0" => "Response not possible: error in the submitted data",
        "E1" => "Response not possible: system status",
        "E2" => "Information holder not responding; resubmit later",
        "E3" => "Correction required: relational fields in error",
        "E4" => "Trading partner requirement not met: data correction required",
        c if c.starts_with('E') => "Response not possible",
        "X0" => "Supplemental message",
        _ => "Status",
    }
}

/// Claim status codes most often seen on acknowledgments.
pub fn status_text(code: &str) -> Option<&'static str> {
    Some(match code {
        "0" => "cannot provide further status electronically",
        "1" => "see the remittance advice",
        "3" => "adjudicated, awaiting the payment cycle",
        "16" => "forwarded to the entity",
        "17" => "forwarded by a third party to the entity",
        "19" => "entity acknowledges receipt",
        "20" => "accepted for processing",
        "21" => "missing or invalid information",
        "23" => "returned to the entity",
        "24" => "entity not approved as an electronic submitter",
        "26" => "entity not found",
        "29" => "subscriber and policy number mismatched",
        "30" => "subscriber and subscriber ID mismatched",
        "31" => "subscriber and policyholder name mismatched",
        "32" => "subscriber and policy number not found",
        "33" => "subscriber and subscriber ID not found",
        "35" => "claim not found",
        "54" => "duplicate of a claim already processed",
        "116" => "claim submitted to the wrong payer",
        "128" => "tax ID",
        "145" => "specialty or taxonomy code",
        "153" => "ID number",
        "158" => "date of birth",
        "164" => "contract or member number",
        "187" => "dates of service",
        "400" => "claim is out of balance",
        "454" => "procedure code",
        "562" => "National Provider Identifier (NPI)",
        _ => return None,
    })
}

/// Entities a status is about.
pub fn entity_text(code: &str) -> Option<&'static str> {
    Some(match code {
        "03" => "dependent",
        "1P" => "provider",
        "40" => "receiver",
        "41" => "submitter",
        "77" => "service location",
        "82" => "rendering provider",
        "85" => "billing provider",
        "87" => "pay-to provider",
        "AY" => "clearinghouse",
        "DK" => "ordering provider",
        "DN" => "referring provider",
        "DQ" => "supervising provider",
        "FA" => "facility",
        "GB" => "other insured",
        "IL" => "subscriber",
        "PE" => "payee",
        "PR" => "payer",
        "QC" => "patient",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const ACK_999: &str = "ISA*00*          *00*          *ZZ*DEMOCH         *ZZ*NORTHSTARORTHO *261215*1100*^*00501*000000901*0*P*:~\
GS*FA*DEMOCH*NORTHSTARORTHO*20261215*1100*901*X*005010X231A1~\
ST*999*0001*005010X231A1~AK1*HC*300610*005010X222A1~AK2*837*0001*005010X222A1~\
IK3*NM1*7*2010AA*8~IK4*8*66*1~IK4*9*67*1~IK5*R*5~AK9*R*1*1*0~SE*9*0001~\
ST*999*0002*005010X231A1~AK1*HC*300611*005010X222A1~AK2*837*0001*005010X222A1~IK5*A~AK9*A*1*1*1~SE*6*0002~\
GE*2*901~IEA*1*000000901~";

    const ACK_277: &str = "ISA*00*          *00*          *ZZ*MRDN1          *ZZ*NORTHSTARORTHO *261103*0800*^*00501*000000777*0*P*:~\
GS*HN*MRDN1*NORTHSTARORTHO*20261103*0800*777*X*005010X214~ST*277*0001*005010X214~\
BHT*0085*08*777*20261103*0800*TH~HL*1**20*1~NM1*PR*2*MERIDIAN MUTUAL*****PI*MRDN1~TRN*1*777~DTP*050*D8*20261103~DTP*009*D8*20261103~\
HL*2*1*21*1~NM1*41*2*NORTHSTAR*****46*NSOPT~TRN*2*000300540~STC*A1:19:PR*20261103*WQ*560~\
HL*3*2*19*1~NM1*85*2*NORTHSTAR*****XX*1999999984~TRN*1*0~\
HL*4*3*PT~NM1*QC*1*PATIENT*DEMO~TRN*2*NS26-018001~STC*A2:20*20261103*WQ*230~REF*1K*MR2630700012~DTP*472*D8*20261030~\
HL*5*3*PT~NM1*QC*1*PATIENT*DEMO~TRN*2*NS26-018002~STC*A7:164:IL*20261103*U*330~DTP*472*RD8*20261030-20261030~\
SVC*HC:97110*330****3~STC*A7:164:IL*20261103*U*330~DTP*472*D8*20261030~\
SE*20*0001~GE*1*777~IEA*1*000000777~";

    #[test]
    fn reads_a_999() {
        assert!(is_ack(ACK_999));
        let a = parse(ACK_999).unwrap();
        assert_eq!(a.format, "999");
        assert_eq!(a.batches.len(), 2);
        let r = &a.batches[0];
        assert_eq!(
            (r.group.as_str(), r.set.as_deref()),
            ("300610", Some("0001"))
        );
        assert!(r.rejected());
        assert_eq!(r.date, NaiveDate::from_ymd_opt(2026, 12, 15));
        assert_eq!(r.errors.len(), 2);
        assert_eq!(
            r.errors[1].text,
            "NM1 segment 7 in loop 2010AA (billing provider): NM109 required data element missing"
        );
        assert_eq!(r.errors[0].element, "NM108");
        assert!(!a.batches[1].rejected());
        assert_eq!(a.sources, ["DEMOCH"]);
    }

    #[test]
    fn reads_a_277ca() {
        assert!(is_ack(ACK_277));
        let a = parse(ACK_277).unwrap();
        assert_eq!(a.format, "277CA");
        assert_eq!(a.sources, ["Meridian Mutual"]);
        assert_eq!(a.claims.len(), 2);
        let ok = &a.claims[0];
        assert_eq!(ok.claim_id, "NS26-018001");
        assert_eq!(ok.batch, "000300540");
        assert!(ok.by_payer);
        assert_eq!(ok.stage(), Some(Stage::Accepted));
        assert_eq!(ok.payer_claim_id, "MR2630700012");
        assert_eq!(ok.charge, Some(230.0));
        let bad = &a.claims[1];
        assert_eq!(bad.stage(), Some(Stage::Rejected));
        assert!(bad.refused());
        assert_eq!(bad.statuses[0].key(), "A7:164:IL");
        assert_eq!(
            bad.statuses[0].text(),
            "Rejected for invalid information: contract or member number (subscriber)"
        );
        assert_eq!(bad.lines.len(), 1);
        assert_eq!(bad.lines[0].code, "97110");
        assert_eq!(bad.dos, NaiveDate::from_ymd_opt(2026, 10, 30));
        // An 837 isn't an acknowledgment.
        assert!(!is_ack(include_str!("../examples/claims-sample.837")));
    }

    #[test]
    fn categories_follow_the_x12_code_list() {
        use Stage::*;
        for (code, stage) in [
            ("A0", Some(Received)),
            ("A1", Some(Received)),
            ("A2", Some(Accepted)),
            ("A3", Some(Rejected)),
            ("A4", Some(NotFound)),
            ("A5", Some(Accepted)),
            ("A6", Some(Rejected)),
            ("A7", Some(Rejected)),
            ("A8", Some(Rejected)),
            ("DR01", Some(Received)),
            ("DR02", Some(Accepted)),
            ("DR04", Some(NotFound)),
            ("DR06", Some(Rejected)),
            ("DR08", Some(Accepted)),
            ("D0", Some(NotFound)),
            ("P2", Some(Accepted)),
            ("F3F", Some(Accepted)),
            ("F5", Some(Rejected)),
            ("R1", Some(Accepted)),
            ("E2", Some(Error)),
            ("X0", None),
        ] {
            assert_eq!(stage_of(code), stage, "{code}");
        }
        assert_eq!(category_text("F3N"), "Finalized: not forwarded");
        assert_eq!(
            category_text("E0"),
            "Response not possible: error in the submitted data"
        );
    }
}
