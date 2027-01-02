//! Corrections to claims about to be sent, made in the file itself.
//!
//! Claim check suggests fixes: a modifier to add, units to cut, a line to
//! leave off, the frequency code, the payer's claim number, a prior
//! authorization number, a claim to hold back. This applies the ones chosen
//! to the original 837 or CSV, so everything the check doesn't read
//! (patients, diagnoses, providers, notes) goes out exactly as it came in.
//!
//! In an 837 the service lines left are renumbered (LX), the claim total
//! (CLM02) follows its lines, subscriber and provider loops left without a
//! claim are taken out with their HL numbers closed up, and the control
//! counts (SE01, GE01, IEA01) are recounted. Nothing is changed unless every
//! edit can be made where the check found the claim.

use crate::claims::{self, Batch, Col};
use crate::csv::{detect_delimiter, parse_money, records};
use crate::x12;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};

/// One change to a claim. Lines are counted as claim check lists them.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Op {
    /// Add a modifier to a line.
    AddModifier { line: usize, modifier: String },
    /// Bill a line at this many units. Its charge follows, at the same
    /// charge per unit.
    SetUnits { line: usize, units: f64 },
    /// Leave a line off the claim.
    RemoveLine { line: usize },
    /// Set the claim frequency code (CLM05-3): `1` new, `7` replacement,
    /// `8` void. A new claim also loses its payer claim number.
    Frequency { code: String },
    /// Set the payer's claim number a correction refers to (REF*F8).
    PayerRef { value: String },
    /// Set the prior authorization number (REF*G1). Empty in a suggestion:
    /// the person types it in.
    PriorAuth { value: String },
    /// Leave the claim out of the batch.
    Hold,
}

/// Changes to one claim, found by its place among the claims claim check
/// read from the file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Edit {
    pub claim: usize,
    /// The claim number, to be sure the file is the one that was checked.
    #[serde(default)]
    pub id: String,
    pub ops: Vec<Op>,
}

/// A file and the edits to make to it.
#[derive(Debug, Clone, Deserialize)]
pub struct FileEdits {
    pub name: String,
    pub text: String,
    #[serde(default)]
    pub edits: Vec<Edit>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Change {
    pub claim: String,
    pub what: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Held {
    pub claim: String,
    pub payer: String,
    pub billed: f64,
}

/// A corrected file.
#[derive(Debug, Clone, Serialize)]
pub struct Fixed {
    pub name: String,
    /// `837` or `csv`.
    pub format: &'static str,
    /// The corrected file. Empty when every claim was held back.
    pub text: String,
    pub changes: Vec<Change>,
    pub held: Vec<Held>,
    /// Edits not made, and why.
    pub skipped: Vec<String>,
    /// Claims left to send.
    pub claims: usize,
}

/// What to do to one claim.
#[derive(Default)]
struct Plan {
    hold: bool,
    freq: Option<String>,
    payer_ref: Option<String>,
    prior_auth: Option<String>,
    mods: Vec<(usize, String)>,
    units: BTreeMap<usize, f64>,
    remove: HashSet<usize>,
}

/// A value fit for a REF segment or a CSV cell: letters, digits and a few
/// marks, never an X12 delimiter.
fn clean_value(v: &str) -> Option<String> {
    let v = v.trim();
    (!v.is_empty()
        && v.len() <= 50
        && v.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '.' | '/' | ' ')))
    .then(|| v.to_string())
}

fn units_text(u: f64) -> String {
    claims::amount(u)
}

fn money(v: f64) -> String {
    format!("${v:.2}")
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// Apply edits to a file of claims. Errors leave the file as it was.
pub fn apply(name: &str, text: &str, edits: &[Edit]) -> Result<Fixed, String> {
    let batch = claims::read(text)?;
    let mut skipped = Vec::new();
    let mut by_claim: BTreeMap<usize, Vec<Op>> = BTreeMap::new();
    for e in edits {
        match batch.claims.get(e.claim) {
            Some(c) if e.id.is_empty() || e.id == c.id => {
                by_claim
                    .entry(e.claim)
                    .or_default()
                    .extend(e.ops.iter().cloned());
            }
            _ => skipped.push(format!(
                "claim {} isn't where it was checked in {name}: check the file again",
                if e.id.is_empty() {
                    format!("#{}", e.claim + 1)
                } else {
                    e.id.clone()
                }
            )),
        }
    }
    let mut plans: BTreeMap<usize, Plan> = BTreeMap::new();
    let mut changes = Vec::new();
    let mut held = Vec::new();
    for (ci, ops) in by_claim {
        let c = &batch.claims[ci];
        let mut p = Plan::default();
        let line_name = |li: usize| format!("{} (line {})", c.lines[li].code, li + 1);
        let mut notes: Vec<String> = Vec::new();
        for op in ops {
            let line_ok = |li: usize, skipped: &mut Vec<String>| {
                if li < c.lines.len() {
                    true
                } else {
                    skipped.push(format!("claim {}: it has no line {}", c.id, li + 1));
                    false
                }
            };
            match op {
                Op::Hold => p.hold = true,
                Op::Frequency { code } => {
                    let code = code.trim().to_string();
                    if matches!(code.as_str(), "1" | "7" | "8") {
                        p.freq = Some(code);
                    } else {
                        skipped.push(format!(
                            "claim {}: frequency code {code:?} isn't 1, 7 or 8",
                            c.id
                        ));
                    }
                }
                Op::PayerRef { value } => match clean_value(&value) {
                    Some(v) => p.payer_ref = Some(v),
                    None => skipped.push(format!(
                        "claim {}: {value:?} can't be a payer claim number",
                        c.id
                    )),
                },
                Op::PriorAuth { value } => match clean_value(&value) {
                    Some(v) => p.prior_auth = Some(v),
                    None if value.trim().is_empty() => skipped.push(format!(
                        "claim {}: no prior authorization number given",
                        c.id
                    )),
                    None => skipped.push(format!(
                        "claim {}: {value:?} can't be a prior authorization number",
                        c.id
                    )),
                },
                Op::AddModifier { line, modifier } => {
                    if !line_ok(line, &mut skipped) {
                        continue;
                    }
                    let m = modifier.trim().to_ascii_uppercase();
                    let l = &c.lines[line];
                    let pending = p.mods.iter().filter(|(li, _)| *li == line).count();
                    let already =
                        l.mods.contains(&m) || p.mods.iter().any(|(li, x)| *li == line && *x == m);
                    if m.len() != 2 || !m.chars().all(|c| c.is_ascii_alphanumeric()) {
                        skipped.push(format!("claim {}: {m:?} isn't a modifier", c.id));
                    } else if already {
                        // Nothing to change.
                    } else if l.mods.len() + pending >= 4 {
                        skipped.push(format!(
                            "claim {}: {} already has four modifiers",
                            c.id,
                            line_name(line)
                        ));
                    } else {
                        p.mods.push((line, m));
                    }
                }
                Op::SetUnits { line, units } => {
                    if !line_ok(line, &mut skipped) {
                        continue;
                    }
                    if units.is_finite() && units > 0.0 && units < 10_000.0 {
                        if (units - c.lines[line].units).abs() > 1e-9 {
                            p.units.insert(line, units);
                        }
                    } else {
                        skipped.push(format!(
                            "claim {}: {units} units isn't a number to bill",
                            c.id
                        ));
                    }
                }
                Op::RemoveLine { line } => {
                    if line_ok(line, &mut skipped) {
                        p.remove.insert(line);
                    }
                }
            }
        }
        if !p.hold && !c.lines.is_empty() && p.remove.len() == c.lines.len() {
            p.hold = true;
            notes.push("Every line left off, so it was left out of the batch".into());
        }
        if p.hold {
            if notes.is_empty() {
                notes.push("Left out of the batch".into());
            }
            held.push(Held {
                claim: c.id.clone(),
                payer: if c.payer_name.trim().is_empty() {
                    c.payer_id.clone()
                } else {
                    crate::model::display_name(&c.payer_name)
                },
                billed: round2(c.billed()),
            });
        } else {
            if let Some(f) = &p.freq {
                notes.push(match f.as_str() {
                    "1" if !c.original_ref.trim().is_empty() && p.payer_ref.is_none() => {
                        format!(
                            "Sent as a new claim (frequency code 1), without the payer claim number {}",
                            c.original_ref.trim()
                        )
                    }
                    "1" => "Sent as a new claim (frequency code 1)".into(),
                    "7" => "Sent as a replacement (frequency code 7)".into(),
                    _ => "Sent as a void (frequency code 8)".into(),
                });
            }
            if let Some(v) = &p.payer_ref {
                notes.push(if c.original_ref.trim().is_empty() {
                    format!("Payer claim number {v} added")
                } else {
                    format!("Payer claim number {v}, not {}", c.original_ref.trim())
                });
            }
            if let Some(v) = &p.prior_auth {
                notes.push(format!("Prior authorization number {v} added"));
            }
            for (li, m) in &p.mods {
                if !p.remove.contains(li) {
                    notes.push(format!("Modifier {m} added to {}", line_name(*li)));
                }
            }
            for (li, u) in &p.units {
                if p.remove.contains(li) {
                    continue;
                }
                let l = &c.lines[*li];
                let charge = round2(l.billed / l.units * u);
                notes.push(format!(
                    "{} billed at {} units, not {} ({}, not {})",
                    line_name(*li),
                    units_text(*u),
                    units_text(l.units),
                    money(charge),
                    money(l.billed)
                ));
            }
            let mut removed: Vec<usize> = p.remove.iter().copied().collect();
            removed.sort_unstable();
            for li in removed {
                notes.push(format!("{} left off the claim", line_name(li)));
            }
        }
        changes.extend(notes.into_iter().map(|what| Change {
            claim: c.id.clone(),
            what,
        }));
        plans.insert(ci, p);
    }
    let t = text.trim_start_matches('\u{feff}').trim_start();
    let is_x12 = t.starts_with("ISA") || t.starts_with("ST") || t.starts_with("GS");
    let (out, format) = if plans.is_empty() {
        (text.to_string(), if is_x12 { "837" } else { "csv" })
    } else if is_x12 {
        (fix_837(text, &batch, &plans)?, "837")
    } else {
        (fix_csv(text, &batch, &plans)?, "csv")
    };
    Ok(Fixed {
        name: name.to_string(),
        format,
        text: out,
        claims: batch.claims.len() - held.len(),
        changes,
        held,
        skipped,
    })
}

/// One file's result, for JSON: the corrected file, or why it couldn't be.
#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum FileResult {
    Fixed(Fixed),
    Failed { name: String, error: String },
}

/// Apply each file's edits.
pub fn apply_all(files: &[FileEdits]) -> Vec<FileResult> {
    files
        .iter()
        .map(|f| match apply(&f.name, &f.text, &f.edits) {
            Ok(x) => FileResult::Fixed(x),
            Err(error) => FileResult::Failed {
                name: f.name.clone(),
                error,
            },
        })
        .collect()
}

/// The routine fixes a check found in each file: the first routine option
/// of every finding, for applying without choosing claim by claim.
pub fn routine_edits(res: &crate::check::CheckReport) -> BTreeMap<String, Vec<Edit>> {
    let mut out: BTreeMap<String, Vec<Edit>> = BTreeMap::new();
    for c in &res.claims {
        let ops: Vec<Op> = c
            .findings
            .iter()
            .chain(c.lines.iter().flat_map(|l| &l.findings))
            .filter_map(|f| f.fixes.iter().find(|o| o.routine))
            .flat_map(|o| o.ops.iter().cloned())
            .collect();
        if !ops.is_empty() {
            out.entry(c.file.clone()).or_default().push(Edit {
                claim: c.seq,
                id: c.id.clone(),
                ops,
            });
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 837

struct Seg {
    text: String,
    id: String,
    live: bool,
    /// Segments to write just before this one, whether or not it is kept.
    before: Vec<String>,
    touched: bool,
}

struct Doc {
    segs: Vec<Seg>,
    el: char,
    comp: char,
}

impl Doc {
    fn els(&self, i: usize) -> Vec<String> {
        self.segs[i]
            .text
            .split(self.el)
            .map(str::to_string)
            .collect()
    }

    fn get(&self, i: usize, e: usize) -> String {
        self.els(i)
            .get(e)
            .map(|s| s.trim().to_string())
            .unwrap_or_default()
    }

    fn set(&mut self, i: usize, e: usize, v: &str) {
        let mut els = self.els(i);
        while els.len() <= e {
            els.push(String::new());
        }
        els[e] = v.to_string();
        while els.len() > 1 && els.last().is_some_and(|x| x.is_empty()) {
            els.pop();
        }
        self.segs[i].text = els.join(&self.el.to_string());
        self.segs[i].touched = true;
    }

    fn kill(&mut self, from: usize, to: usize) {
        for s in &mut self.segs[from..to] {
            s.live = false;
        }
    }

    fn find(&self, from: usize, to: usize, ids: &[&str]) -> Option<usize> {
        (from..to).find(|&j| ids.contains(&self.segs[j].id.as_str()))
    }
}

/// REF qualifiers in the order the 837 guides put them in the claim loop.
fn ref_rank(q: &str) -> usize {
    const ORDER: [&str; 17] = [
        "4N", "F5", "EW", "9F", "G1", "F8", "X4", "9A", "9C", "LX", "DD", "LU", "D9", "EA", "P4",
        "G4", "1J",
    ];
    ORDER.iter().position(|x| *x == q).unwrap_or(ORDER.len())
}

/// Where a service segment keeps its procedure, charge and units.
fn sv_elements(id: &str) -> (usize, usize, usize, Option<usize>) {
    match id {
        "SV1" => (1, 2, 4, Some(3)),
        "SV2" => (2, 3, 5, Some(4)),
        _ => (1, 2, 6, None),
    }
}

fn fix_837(text: &str, batch: &Batch, plans: &BTreeMap<usize, Plan>) -> Result<String, String> {
    let t = text.trim_start_matches('\u{feff}').trim_start();
    let lead = &text[..text.len() - t.len()];
    let (start, d) = x12::detect_delimiters(t).map_err(|e| e.to_string())?;
    let head = &t[..start];
    let body = &t[start..];
    let style = if matches!(d.segment, '\n' | '\r') {
        ""
    } else if body.contains(&format!("{}\r\n", d.segment)) {
        "\r\n"
    } else if body.contains(&format!("{}\n", d.segment)) {
        "\n"
    } else {
        ""
    };
    let segs: Vec<Seg> = body
        .split(d.segment)
        .map(|raw| raw.trim_matches(|c: char| matches!(c, '\r' | '\n' | ' ' | '\t' | '\u{feff}')))
        .filter(|raw| !raw.is_empty())
        .map(|raw| {
            let id = raw.split(d.element).next().unwrap_or("").trim();
            let ok =
                !id.is_empty() && id.len() <= 3 && id.chars().all(|c| c.is_ascii_alphanumeric());
            Seg {
                text: raw.to_string(),
                id: if ok { id.to_string() } else { String::new() },
                live: true,
                before: Vec::new(),
                touched: false,
            }
        })
        .collect();
    let mut doc = Doc {
        segs,
        el: d.element,
        comp: d.component,
    };
    let n = doc.segs.len();
    let clms: Vec<usize> = (0..n).filter(|&j| doc.segs[j].id == "CLM").collect();
    const CLAIM_END: [&str; 8] = ["CLM", "HL", "SE", "ST", "GE", "GS", "IEA", "ISA"];

    for (&ci, p) in plans {
        let c = &batch.claims[ci];
        let i = *clms
            .get(c.pos)
            .ok_or_else(|| format!("claim {} isn't where it was read", c.id))?;
        if doc.get(i, 1) != c.id {
            return Err(format!("claim {} isn't where it was read", c.id));
        }
        let end = doc.find(i + 1, n, &CLAIM_END).unwrap_or(n);
        if p.hold {
            doc.kill(i, end);
            continue;
        }
        let svs: Vec<usize> = (i + 1..end)
            .filter(|&j| matches!(doc.segs[j].id.as_str(), "SV1" | "SV2" | "SV3"))
            .collect();
        let line_seg = |li: usize| -> Result<usize, String> {
            c.lines
                .get(li)
                .and_then(|l| svs.get(l.pos).copied())
                .ok_or_else(|| format!("claim {}: line {} isn't where it was read", c.id, li + 1))
        };
        // A line's loop: from its LX to the next line.
        let line_loop = |doc: &Doc, s: usize| -> (usize, usize) {
            let mut from = s;
            for j in (i + 1..s).rev() {
                match doc.segs[j].id.as_str() {
                    "LX" => {
                        from = j;
                        break;
                    }
                    "SV1" | "SV2" | "SV3" => break,
                    _ => {}
                }
            }
            let to = doc
                .find(s + 1, end, &["LX", "SV1", "SV2", "SV3"])
                .unwrap_or(end);
            (from, to)
        };
        let mut lines_changed = false;
        for (li, m) in &p.mods {
            if p.remove.contains(li) {
                continue;
            }
            let s = line_seg(*li)?;
            let (proc_el, ..) = sv_elements(&doc.segs[s].id);
            let proc = doc.get(s, proc_el);
            if proc.is_empty() {
                return Err(format!(
                    "claim {}: line {} has no procedure code to add a modifier to",
                    c.id,
                    li + 1
                ));
            }
            let mut comps: Vec<String> = proc.split(doc.comp).map(str::to_string).collect();
            while comps.len() > 2 && comps.last().is_some_and(|x| x.trim().is_empty()) {
                comps.pop();
            }
            if comps.len() < 2 {
                comps.push(String::new());
            }
            // The first empty modifier slot, or the next one.
            match comps.iter().skip(2).position(|x| x.trim().is_empty()) {
                Some(k) => comps[2 + k] = m.clone(),
                None => comps.push(m.clone()),
            }
            let v = comps.join(&doc.comp.to_string());
            doc.set(s, proc_el, &v);
        }
        for (li, u) in &p.units {
            if p.remove.contains(li) {
                continue;
            }
            let s = line_seg(*li)?;
            let (_, charge_el, units_el, basis_el) = sv_elements(&doc.segs[s].id);
            let old_units = claims::number(&doc.get(s, units_el))
                .filter(|&x| x > 0.0)
                .unwrap_or(1.0);
            let old_charge = claims::number(&doc.get(s, charge_el)).unwrap_or(0.0);
            let charge = round2(old_charge / old_units * u);
            doc.set(s, charge_el, &claims::amount(charge));
            if let Some(b) = basis_el
                && doc.get(s, b).is_empty()
            {
                doc.set(s, b, "UN");
            }
            doc.set(s, units_el, &claims::amount(*u));
            lines_changed = true;
        }
        for li in &p.remove {
            let s = line_seg(*li)?;
            let (from, to) = line_loop(&doc, s);
            doc.kill(from, to);
            lines_changed = true;
        }
        if lines_changed {
            let mut total = 0.0;
            let mut lx = 0;
            for j in i + 1..end {
                if !doc.segs[j].live {
                    continue;
                }
                match doc.segs[j].id.as_str() {
                    "LX" if !p.remove.is_empty() => {
                        lx += 1;
                        if doc.get(j, 1) != lx.to_string() {
                            doc.set(j, 1, &lx.to_string());
                        }
                    }
                    id @ ("SV1" | "SV2" | "SV3") => {
                        let (_, charge_el, ..) = sv_elements(id);
                        total += claims::number(&doc.get(j, charge_el)).unwrap_or(0.0);
                    }
                    _ => {}
                }
            }
            doc.set(i, 2, &claims::amount(round2(total)));
        }
        // The claim's own segments end where its provider, other payer and
        // line loops begin.
        let hdr = doc.find(i + 1, end, &["NM1", "SBR", "LX"]).unwrap_or(end);
        if let Some(f) = &p.freq {
            let mut comps: Vec<String> =
                doc.get(i, 5).split(doc.comp).map(str::to_string).collect();
            while comps.len() < 3 {
                comps.push(String::new());
            }
            comps[2] = f.clone();
            let v = comps.join(&doc.comp.to_string());
            doc.set(i, 5, &v);
            if f == "1" && p.payer_ref.is_none() {
                for j in i + 1..hdr {
                    if doc.segs[j].id == "REF" && doc.get(j, 1) == "F8" {
                        doc.segs[j].live = false;
                    }
                }
            }
        }
        let set_ref = |doc: &mut Doc, q: &str, v: &str| {
            if let Some(j) = (i + 1..hdr)
                .find(|&j| doc.segs[j].live && doc.segs[j].id == "REF" && doc.get(j, 1) == q)
            {
                doc.set(j, 2, v);
                return;
            }
            let text = format!("REF{e}{q}{e}{v}", e = doc.el);
            let at = (i + 1..hdr)
                .find(|&j| {
                    doc.segs[j].live
                        && doc.segs[j].id == "REF"
                        && ref_rank(&doc.get(j, 1)) > ref_rank(q)
                })
                .or_else(|| {
                    (i..hdr)
                        .rev()
                        .find(|&j| {
                            doc.segs[j].live
                                && matches!(
                                    doc.segs[j].id.as_str(),
                                    "CLM" | "DTP" | "CL1" | "PWK" | "CN1" | "AMT" | "REF"
                                )
                        })
                        .map(|j| j + 1)
                })
                .unwrap_or(i + 1);
            doc.segs[at.min(n - 1)].before.push(text);
            doc.segs[i].touched = true;
        };
        if let Some(v) = &p.prior_auth {
            set_ref(&mut doc, "G1", v);
        }
        if let Some(v) = &p.payer_ref {
            set_ref(&mut doc, "F8", v);
        }
    }

    // Loops left without a claim, and the counts.
    let changed = |doc: &Doc, from: usize, to: usize| {
        doc.segs[from..to]
            .iter()
            .any(|s| !s.live || s.touched || !s.before.is_empty())
    };
    let mut k = 0;
    while k < n {
        if doc.segs[k].id != "ST" {
            k += 1;
            continue;
        }
        let st = k;
        let se = doc.find(st + 1, n, &["SE", "ST", "GE", "GS", "IEA", "ISA"]);
        let (last, has_se) = match se {
            Some(j) if doc.segs[j].id == "SE" => (j, true),
            Some(j) => (j - 1, false),
            None => (n - 1, false),
        };
        k = last + 1;
        if !changed(&doc, st, last + 1) {
            continue;
        }
        let had = (st..=last).any(|j| doc.segs[j].id == "CLM");
        let live = (st..=last).any(|j| doc.segs[j].id == "CLM" && doc.segs[j].live);
        if had && !live {
            doc.kill(st, last + 1);
            continue;
        }
        let hls: Vec<usize> = (st..=last)
            .filter(|&j| doc.segs[j].id == "HL" && doc.segs[j].live)
            .collect();
        if !hls.is_empty() {
            let end_of = |x: usize| -> usize {
                hls.iter().find(|&&h| h > x).copied().unwrap_or(if has_se {
                    last
                } else {
                    last + 1
                })
            };
            let ids: Vec<String> = hls.iter().map(|&h| doc.get(h, 1)).collect();
            let parents: Vec<Option<usize>> = hls
                .iter()
                .map(|&h| {
                    let p = doc.get(h, 2);
                    ids.iter().position(|x| !p.is_empty() && *x == p)
                })
                .collect();
            let mut had_c = vec![false; hls.len()];
            let mut live_c = vec![false; hls.len()];
            for (x, &h) in hls.iter().enumerate() {
                for j in h..end_of(h) {
                    if doc.segs[j].id == "CLM" {
                        had_c[x] = true;
                        live_c[x] |= doc.segs[j].live;
                    }
                }
            }
            for x in (0..hls.len()).rev() {
                if let Some(px) = parents[x]
                    && px < x
                {
                    had_c[px] |= had_c[x];
                    live_c[px] |= live_c[x];
                }
            }
            let mut removed = false;
            for (x, &h) in hls.iter().enumerate() {
                if had_c[x] && !live_c[x] {
                    doc.kill(h, end_of(h));
                    removed = true;
                }
            }
            if removed {
                let kept: Vec<usize> = (0..hls.len()).filter(|&x| doc.segs[hls[x]].live).collect();
                let new_id: HashMap<usize, String> = kept
                    .iter()
                    .enumerate()
                    .map(|(n, &x)| (x, (n + 1).to_string()))
                    .collect();
                for &x in &kept {
                    let h = hls[x];
                    let id = new_id[&x].clone();
                    if doc.get(h, 1) != id {
                        doc.set(h, 1, &id);
                    }
                    if let Some(px) = parents[x]
                        && let Some(pid) = new_id.get(&px)
                        && doc.get(h, 2) != *pid
                    {
                        let pid = pid.clone();
                        doc.set(h, 2, &pid);
                    }
                    if !doc.get(h, 4).is_empty() {
                        let kids = kept.iter().any(|&y| parents[y] == Some(x));
                        let v = if kids { "1" } else { "0" };
                        if doc.get(h, 4) != v {
                            doc.set(h, 4, v);
                        }
                    }
                }
            }
        }
        if has_se {
            let count: usize = (st..=last)
                .map(|j| doc.segs[j].before.len() + usize::from(doc.segs[j].live))
                .sum();
            if doc.get(last, 1) != count.to_string() {
                doc.set(last, 1, &count.to_string());
            }
        }
    }
    // Groups and interchanges: recount, or drop when emptied.
    for (open, close, inner) in [("GS", "GE", "ST"), ("ISA", "IEA", "GS")] {
        let mut k = 0;
        while k < n {
            if doc.segs[k].id != open {
                k += 1;
                continue;
            }
            let from = k;
            let Some(to) = doc.find(from + 1, n, &[close]) else {
                break;
            };
            k = to + 1;
            if !changed(&doc, from, to + 1) {
                continue;
            }
            let had = (from..to).filter(|&j| doc.segs[j].id == inner).count();
            let live = (from..to)
                .filter(|&j| doc.segs[j].id == inner && doc.segs[j].live)
                .count();
            if had > 0 && live == 0 {
                doc.kill(from, to + 1);
            } else if doc.get(to, 1) != live.to_string() {
                doc.set(to, 1, &live.to_string());
            }
        }
    }

    if !doc.segs.iter().any(|s| s.live && s.id == "CLM") {
        return Ok(String::new());
    }
    let mut out = String::with_capacity(text.len() + 64);
    out.push_str(lead);
    out.push_str(head);
    for s in &doc.segs {
        for b in &s.before {
            out.push_str(b);
            out.push(d.segment);
            out.push_str(style);
        }
        if s.live {
            out.push_str(&s.text);
            out.push(d.segment);
            out.push_str(style);
        }
    }
    if style.is_empty() && text.ends_with('\n') && !out.ends_with('\n') {
        out.push('\n');
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// CSV

fn csv_field(v: &str, delim: char) -> String {
    if v.contains(delim) || v.contains(['"', '\n', '\r']) {
        format!("\"{}\"", v.replace('"', "\"\""))
    } else {
        v.to_string()
    }
}

fn fix_csv(text: &str, batch: &Batch, plans: &BTreeMap<usize, Plan>) -> Result<String, String> {
    let t = text.trim_start_matches('\u{feff}').trim_start();
    let first = t.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    let delim = detect_delimiter(first);
    let mut rows: Vec<Vec<String>> = records(t, delim)
        .into_iter()
        .filter(|r| r.iter().any(|f| !f.trim().is_empty()))
        .collect();
    if rows.is_empty() {
        return Err("the file is empty".into());
    }
    let mut cols: HashMap<Col, Vec<usize>> = HashMap::new();
    for (i, h) in rows[0].iter().enumerate() {
        if let Some(c) = claims::column_for(h) {
            cols.entry(c).or_default().push(i);
        }
    }
    let mut live = vec![true; rows.len()];
    // A column's index, added at the end when the file has none.
    fn col(
        rows: &mut [Vec<String>],
        cols: &mut HashMap<Col, Vec<usize>>,
        c: Col,
        name: &str,
    ) -> usize {
        if let Some(ix) = cols.get(&c) {
            return ix[0];
        }
        rows[0].push(name.to_string());
        let i = rows[0].len() - 1;
        cols.insert(c, vec![i]);
        i
    }
    fn set(row: &mut Vec<String>, i: usize, v: &str) {
        while row.len() <= i {
            row.push(String::new());
        }
        row[i] = v.to_string();
    }
    for (&ci, p) in plans {
        let c = &batch.claims[ci];
        let rix: Vec<usize> = c.lines.iter().map(|l| l.pos + 1).collect();
        if rix.iter().any(|&r| r >= rows.len()) {
            return Err(format!("claim {} isn't where it was read", c.id));
        }
        if p.hold {
            for &r in &rix {
                live[r] = false;
            }
            continue;
        }
        let row_of = |li: usize| rix[li];
        for (li, m) in &p.mods {
            if p.remove.contains(li) {
                continue;
            }
            let r = row_of(*li);
            let mod_cols = cols.get(&Col::Mods).cloned().unwrap_or_default();
            if mod_cols.len() > 1 {
                match mod_cols
                    .iter()
                    .find(|&&i| rows[r].get(i).is_none_or(|v| v.trim().is_empty()))
                {
                    Some(&i) => set(&mut rows[r], i, m),
                    None => {
                        return Err(format!(
                            "claim {}: line {} has no empty modifier column",
                            c.id,
                            li + 1
                        ));
                    }
                }
            } else {
                let i = col(&mut rows, &mut cols, Col::Mods, "modifiers");
                let cur = rows[r].get(i).cloned().unwrap_or_default();
                let cur = cur.trim();
                let v = if cur.is_empty() {
                    m.clone()
                } else {
                    let sep = [':', ',', ' ', '-', ';', '/', '|']
                        .into_iter()
                        .find(|s| cur.contains(*s))
                        .unwrap_or(':');
                    format!("{cur}{sep}{m}")
                };
                set(&mut rows[r], i, &v);
            }
        }
        for (li, u) in &p.units {
            if p.remove.contains(li) {
                continue;
            }
            let r = row_of(*li);
            let l = &c.lines[*li];
            let ui = col(&mut rows, &mut cols, Col::Units, "units");
            set(&mut rows[r], ui, &claims::amount(*u));
            if let Some(bi) = cols.get(&Col::Billed).map(|ix| ix[0]) {
                let old = rows[r]
                    .get(bi)
                    .and_then(|v| parse_money(v))
                    .unwrap_or(l.billed);
                set(
                    &mut rows[r],
                    bi,
                    &format!("{:.2}", round2(old / l.units * u)),
                );
            }
        }
        for li in &p.remove {
            live[row_of(*li)] = false;
        }
        if let Some(f) = &p.freq {
            let fi = col(&mut rows, &mut cols, Col::Frequency, "frequency");
            for &r in &rix {
                set(&mut rows[r], fi, f);
            }
            if f == "1"
                && p.payer_ref.is_none()
                && let Some(ix) = cols.get(&Col::OriginalRef).cloned()
            {
                for &r in &rix {
                    for &i in &ix {
                        set(&mut rows[r], i, "");
                    }
                }
            }
        }
        if let Some(v) = &p.payer_ref {
            let i = col(&mut rows, &mut cols, Col::OriginalRef, "payer_claim_number");
            for &r in &rix {
                set(&mut rows[r], i, v);
            }
        }
        if let Some(v) = &p.prior_auth {
            let i = col(&mut rows, &mut cols, Col::PriorAuth, "prior_auth");
            for &r in &rix {
                set(&mut rows[r], i, v);
            }
        }
    }
    if live.iter().skip(1).all(|l| !l) {
        return Ok(String::new());
    }
    let width = rows[0].len();
    let eol = if t.contains("\r\n") { "\r\n" } else { "\n" };
    let mut out = String::with_capacity(text.len() + 64);
    for (r, row) in rows.iter_mut().enumerate() {
        if !live[r] {
            continue;
        }
        while row.len() < width {
            row.push(String::new());
        }
        let line: Vec<String> = row.iter().map(|v| csv_field(v, delim)).collect();
        out.push_str(&line.join(&delim.to_string()));
        out.push_str(eol);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::claims::{ClaimIn, LineIn};
    use chrono::NaiveDate;

    fn d(day: u32) -> Option<NaiveDate> {
        NaiveDate::from_ymd_opt(2026, 12, day)
    }

    fn line(code: &str, mods: &[&str], units: f64, billed: f64) -> LineIn {
        LineIn {
            code: code.into(),
            mods: mods.iter().map(|m| m.to_string()).collect(),
            units,
            billed,
            dos: d(15),
            ..Default::default()
        }
    }

    fn batch() -> Vec<ClaimIn> {
        let claim = |id: &str, payer: &str, pid: &str, lines: Vec<LineIn>| ClaimIn {
            id: id.into(),
            payer_name: payer.into(),
            payer_id: pid.into(),
            frequency: "1".into(),
            lines,
            ..Default::default()
        };
        let mut c3 = claim(
            "C3",
            "Meridian Mutual",
            "MRDN1",
            vec![line("97110", &["GP"], 2.0, 124.0)],
        );
        c3.frequency = "7".into();
        c3.original_ref = "OLD123".into();
        vec![
            claim(
                "C1",
                "Northwind Health",
                "NWHLT",
                vec![
                    line("97110", &["GP"], 4.0, 248.0),
                    line("97112", &["GP"], 1.0, 66.0),
                ],
            ),
            claim(
                "C2",
                "Aurora Health Partners",
                "AURHP",
                vec![
                    line("99213", &[], 1.0, 165.0),
                    line("20610", &["RT"], 1.0, 180.0),
                    line("J3301", &[], 4.0, 43.0),
                ],
            ),
            c3,
            claim(
                "C4",
                "Summit Shield",
                "SMMT7",
                vec![line("99213", &[], 1.0, 165.0)],
            ),
        ]
    }

    /// The structure a clearinghouse checks: counts, numbering and totals.
    fn well_formed(text: &str) {
        let (_, segs) = x12::segments(text).unwrap();
        let mut st = None;
        let mut hl = 0;
        let mut lx = 0;
        let mut clm: Option<(f64, f64)> = None;
        let close = |clm: &mut Option<(f64, f64)>| {
            if let Some((want, got)) = clm.take() {
                assert!(
                    (want - got).abs() < 0.005,
                    "CLM02 {want} but lines add to {got}"
                );
            }
        };
        let (mut gs_sts, mut isa_gss) = (0, 0);
        for (i, s) in segs.iter().enumerate() {
            match s.id {
                "ISA" => isa_gss = 0,
                "GS" => {
                    gs_sts = 0;
                    isa_gss += 1;
                }
                "ST" => {
                    st = Some(i);
                    hl = 0;
                    gs_sts += 1;
                }
                "HL" => {
                    close(&mut clm);
                    hl += 1;
                    assert_eq!(s.el(1), hl.to_string(), "HL numbering");
                }
                "CLM" => {
                    close(&mut clm);
                    lx = 0;
                    clm = Some((s.el(2).parse().unwrap(), 0.0));
                }
                "LX" => {
                    lx += 1;
                    assert_eq!(s.el(1), lx.to_string(), "LX numbering");
                }
                "SV1" => clm.as_mut().unwrap().1 += s.el(2).parse::<f64>().unwrap(),
                "SE" => {
                    close(&mut clm);
                    assert_eq!(s.el(1), (i - st.unwrap() + 1).to_string(), "SE01");
                }
                "GE" => assert_eq!(s.el(1), gs_sts.to_string(), "GE01"),
                "IEA" => assert_eq!(s.el(1), isa_gss.to_string(), "IEA01"),
                _ => {}
            }
        }
    }

    fn at(id: &str) -> usize {
        ["C1", "C2", "C3", "C4"]
            .iter()
            .position(|x| *x == id)
            .unwrap()
    }

    fn edit(id: &str, ops: Vec<Op>) -> Edit {
        Edit {
            claim: at(id),
            id: id.into(),
            ops,
        }
    }

    #[test]
    fn an_837_is_corrected_in_place() {
        let text = claims::to_837(
            &batch(),
            "NORTHSTAR",
            NaiveDate::from_ymd_opt(2026, 12, 18).unwrap(),
            7,
        );
        well_formed(&text);
        let edits = vec![
            edit(
                "C1",
                vec![Op::SetUnits {
                    line: 0,
                    units: 3.0,
                }],
            ),
            edit(
                "C2",
                vec![
                    Op::AddModifier {
                        line: 0,
                        modifier: "25".into(),
                    },
                    Op::RemoveLine { line: 2 },
                    Op::PriorAuth {
                        value: "AUTH-42".into(),
                    },
                ],
            ),
            edit("C3", vec![Op::Frequency { code: "1".into() }]),
            edit("C4", vec![Op::Hold]),
        ];
        let fixed = apply("batch.837", &text, &edits).unwrap();
        assert!(fixed.skipped.is_empty(), "{:?}", fixed.skipped);
        assert_eq!(fixed.claims, 3);
        assert_eq!(fixed.held.len(), 1);
        well_formed(&fixed.text);
        // Everything else is kept as it was.
        for seg in [
            "NM1*IL*1*PATIENT*DEMO****MI*DEMO00002",
            "HI*ABK:M25561",
            "REF*EI*999999999",
        ] {
            assert!(fixed.text.contains(seg), "{seg}");
        }
        let back = claims::read(&fixed.text).unwrap().claims;
        assert_eq!(back.len(), 3);
        assert_eq!(
            (back[0].lines[0].units, back[0].lines[0].billed),
            (3.0, 186.0)
        );
        assert_eq!(back[1].lines.len(), 2);
        assert_eq!(back[1].lines[0].mods, vec!["25"]);
        assert_eq!(back[1].prior_auth, "AUTH-42");
        assert_eq!(
            (back[2].frequency.as_str(), back[2].original_ref.as_str()),
            ("1", "")
        );
        assert!(!fixed.text.contains("C4*"));
        let what: Vec<&str> = fixed.changes.iter().map(|c| c.what.as_str()).collect();
        assert_eq!(
            what,
            [
                "97110 (line 1) billed at 3 units, not 4 ($186.00, not $248.00)",
                "Prior authorization number AUTH-42 added",
                "Modifier 25 added to 99213 (line 1)",
                "J3301 (line 3) left off the claim",
                "Sent as a new claim (frequency code 1), without the payer claim number OLD123",
                "Left out of the batch",
            ]
        );
        // The prior authorization number goes before the diagnoses.
        let g1 = fixed.text.find("REF*G1*AUTH-42~").unwrap();
        let clm = fixed.text.find("CLM*C2*").unwrap();
        assert!(clm < g1 && g1 < fixed.text[clm..].find("HI*").unwrap() + clm);
    }

    #[test]
    fn holding_every_claim_empties_the_file() {
        let text = claims::to_837(
            &batch(),
            "NORTHSTAR",
            NaiveDate::from_ymd_opt(2026, 12, 18).unwrap(),
            7,
        );
        let edits: Vec<Edit> = ["C1", "C2", "C3", "C4"]
            .iter()
            .map(|id| edit(id, vec![Op::Hold]))
            .collect();
        let fixed = apply("batch.837", &text, &edits).unwrap();
        assert_eq!((fixed.claims, fixed.text.as_str()), (0, ""));
        // Leaving off every line holds the claim back.
        let fixed = apply(
            "batch.837",
            &text,
            &[edit("C4", vec![Op::RemoveLine { line: 0 }])],
        )
        .unwrap();
        assert_eq!(fixed.held.len(), 1);
        well_formed(&fixed.text);
    }

    #[test]
    fn other_delimiters_and_shared_subscribers() {
        // One subscriber with two claims, `|` and `^` delimiters, no line
        // breaks, and a payer claim number to replace.
        let isa = "ISA|00|          |00|          |ZZ|SENDER         |ZZ|RECEIVER       |261218|0900|^|00501|000000009|0|P|>~";
        let body = [
            "GS|HC|S|R|20261218|0900|9|X|005010X222A1",
            "ST|837|0001|005010X222A1",
            "BHT|0019|00|9|20261218|0900|CH",
            "HL|1||20|1",
            "NM1|85|2|PRACTICE|||||XX|1999999984",
            "HL|2|1|22|0",
            "SBR|P|18|||||||CI",
            "NM1|PR|2|MERIDIAN MUTUAL|||||PI|MRDN1",
            "CLM|A1|100|||11>B>7|Y|A|Y|Y",
            "DTP|434|RD8|20261201-20261201",
            "REF|F8|WRONG1",
            "HI|ABK>M25561",
            "LX|1",
            "SV1|HC>97110>GP|100|UN|2|||1",
            "DTP|472|D8|20261201",
            "CLM|A2|50|||11>B>1|Y|A|Y|Y",
            "HI|ABK>M25561",
            "LX|1",
            "SV1|HC>97140>GP>59>XU>KX|50|UN|1|||1",
            "LX|2",
            "SV1|HC>97530|60|UN|1|||1",
            "SE|21|0001",
            "GE|1|9",
            "IEA|1|000000009",
        ];
        let text = format!("{isa}{}~", body.join("~"));
        let fixed = apply(
            "x.837",
            &text,
            &[
                Edit {
                    claim: 0,
                    id: "A1".into(),
                    ops: vec![Op::PayerRef {
                        value: "MRD2026001".into(),
                    }],
                },
                Edit {
                    claim: 1,
                    id: "A2".into(),
                    ops: vec![
                        Op::AddModifier {
                            line: 0,
                            modifier: "GO".into(),
                        },
                        Op::RemoveLine { line: 1 },
                    ],
                },
            ],
        )
        .unwrap();
        assert!(fixed.text.contains("REF|F8|MRD2026001~"));
        assert!(!fixed.text.contains('\n'));
        assert!(
            fixed.text.contains("CLM|A2|50|"),
            "the total follows the lines"
        );
        assert!(fixed.text.contains("SE|19|0001"));
        assert!(
            fixed.text.contains("SV1|HC>97140>GP>59>XU>KX|50"),
            "a line with four modifiers keeps them"
        );
        assert_eq!(
            fixed.skipped,
            ["claim A2: 97140 (line 1) already has four modifiers"]
        );
        // A wrong claim number is refused, and a file checked since changed.
        let stale = apply(
            "x.837",
            &text,
            &[Edit {
                claim: 0,
                id: "A2".into(),
                ops: vec![Op::Hold],
            }],
        )
        .unwrap();
        assert_eq!(stale.text, text);
        assert_eq!(stale.skipped.len(), 1);
        // Holding one of a subscriber's two claims keeps the subscriber.
        let one = apply(
            "x.837",
            &text,
            &[Edit {
                claim: 0,
                id: "A1".into(),
                ops: vec![Op::Hold],
            }],
        )
        .unwrap();
        assert!(one.text.contains("HL|2|1|22|0") && one.text.contains("SE|14|0001"));
    }

    #[test]
    fn a_csv_is_corrected_in_place() {
        let text = "claim_id,payer_name,payer_id,date_of_service,procedure_code,modifiers,units,billed,notes\n\
                    C1,Northwind Health,NWHLT,2026-12-15,97110,GP,4,248.00,\"seen twice, see chart\"\n\
                    C1,Northwind Health,NWHLT,2026-12-15,97112,GP,1,66.00,\n\
                    C2,Aurora Health Partners,AURHP,2026-12-16,99213,,1,165.00,\n\
                    C2,Aurora Health Partners,AURHP,2026-12-16,J3301,,4,43.00,\n\
                    C3,Summit Shield,SMMT7,2026-12-16,99213,,1,165.00,\n";
        let fixed = apply(
            "claims.csv",
            text,
            &[
                Edit {
                    claim: 0,
                    id: "C1".into(),
                    ops: vec![
                        Op::SetUnits {
                            line: 0,
                            units: 3.0,
                        },
                        Op::AddModifier {
                            line: 1,
                            modifier: "59".into(),
                        },
                    ],
                },
                Edit {
                    claim: 1,
                    id: "C2".into(),
                    ops: vec![
                        Op::AddModifier {
                            line: 0,
                            modifier: "25".into(),
                        },
                        Op::RemoveLine { line: 1 },
                        Op::PriorAuth {
                            value: "PA 7781".into(),
                        },
                    ],
                },
                Edit {
                    claim: 2,
                    id: "C3".into(),
                    ops: vec![Op::Hold],
                },
            ],
        )
        .unwrap();
        assert_eq!(
            fixed.text,
            "claim_id,payer_name,payer_id,date_of_service,procedure_code,modifiers,units,billed,notes,prior_auth\n\
             C1,Northwind Health,NWHLT,2026-12-15,97110,GP,3,186.00,\"seen twice, see chart\",\n\
             C1,Northwind Health,NWHLT,2026-12-15,97112,GP:59,1,66.00,,\n\
             C2,Aurora Health Partners,AURHP,2026-12-16,99213,25,1,165.00,,PA 7781\n"
        );
        let back = claims::read(&fixed.text).unwrap().claims;
        assert_eq!(back[1].lines[0].prior_auth, "PA 7781");
        assert_eq!(fixed.claims, 2);
    }
}
