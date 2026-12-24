//! Loading 835 files and template CSVs.

use crate::era::parse_835;
use crate::model::Dataset;
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

const EXTENSIONS: &[&str] = &[
    "835", "837", "999", "277", "ack", "edi", "era", "txt", "x12", "dat", "csv", "tsv",
];

fn collect(path: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    if path.is_file() {
        out.push(path.to_path_buf());
        return Ok(());
    }
    for entry in std::fs::read_dir(path).with_context(|| format!("reading {}", path.display()))? {
        let p = entry?.path();
        if p.is_dir() {
            collect(&p, out)?;
        } else if p
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
            .unwrap_or(false)
        {
            out.push(p);
        }
    }
    Ok(())
}

/// Every readable file under the given files or directories, sorted.
pub fn list_files(paths: &[PathBuf]) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for p in paths {
        collect(p, &mut files)?;
    }
    files.sort();
    Ok(files)
}

/// Parse every 835, template CSV, fee schedule and file of claims sent under
/// the given files or directories.
pub fn load_paths(paths: &[PathBuf]) -> Result<Dataset> {
    let label = paths
        .iter()
        .map(|p| p.display().to_string())
        .collect::<Vec<_>>()
        .join(", ");
    let mut ds = Dataset::new(label);
    for f in list_files(paths)? {
        let bytes = std::fs::read(&f).with_context(|| format!("reading {}", f.display()))?;
        let text = String::from_utf8_lossy(&bytes);
        let name = f
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("file")
            .to_string();
        add_text(&mut ds, &name, &text);
    }
    Ok(ds)
}

/// What a file turned out to be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    X12,
    Csv,
    Contract,
    /// Claims the practice sent: an 837 or a claims CSV.
    Sent,
    /// Acknowledgments of claims sent: a 999, 277CA or 277.
    Ack,
}

impl Format {
    pub fn label(self) -> &'static str {
        match self {
            Format::X12 => "835",
            Format::Csv => "csv",
            Format::Contract => "contract",
            Format::Sent => "sent",
            Format::Ack => "ack",
        }
    }
}

/// What a file is when it only adds to remittances: a fee schedule or claims
/// sent. Remittance files (835s and template CSVs) return `None`.
pub fn companion(text: &str) -> Option<Format> {
    if crate::csv::is_template(text) {
        return None;
    }
    if crate::contract::is_contract(text) {
        return Some(Format::Contract);
    }
    let t = text.trim_start_matches('\u{feff}').trim_start();
    let x12 = t.starts_with("ISA") || t.starts_with("ST") || t.starts_with("GS");
    if crate::claims::is_837(text) || (!x12 && crate::claims::looks_like_claims_csv(text)) {
        return Some(Format::Sent);
    }
    if crate::ack::is_ack(text) {
        return Some(Format::Ack);
    }
    None
}

/// Parse one file's text (an 835, a template CSV, a fee schedule, claims
/// sent as an 837 or claims CSV, or their 999 and 277CA acknowledgments) into the dataset, recording failures as
/// warnings. Returns the format when anything was read. A file with the same
/// contents as one already read is skipped, with a warning, so its payments
/// or claims aren't counted twice.
pub fn add_text(ds: &mut Dataset, name: &str, text: &str) -> Option<Format> {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut h);
    let key = h.finish();
    if let Some((first, format)) = ds.seen.get(&key) {
        let format = *format;
        ds.warnings.push(if first == name {
            format!("{name}: already added; skipped")
        } else {
            format!("{name}: the same as {first}, already added; skipped")
        });
        return Some(format);
    }
    let format = read_text(ds, name, text);
    if let Some(f) = format {
        ds.seen.insert(key, (name.to_string(), f));
    }
    format
}

fn read_text(ds: &mut Dataset, name: &str, text: &str) -> Option<Format> {
    if crate::csv::is_template(text) {
        return match crate::csv::parse(text) {
            Ok(parsed) => {
                let payers: std::collections::HashSet<String> =
                    parsed.remittances.iter().map(|r| r.payer_key()).collect();
                ds.add_file(name, text.len(), parsed);
                if let Some(f) = ds.files.last_mut().filter(|_| payers.len() > 1) {
                    f.payer = format!("{} payers", payers.len());
                }
                Some(Format::Csv)
            }
            Err(e) => {
                ds.warnings.push(format!("{name}: {e}"));
                None
            }
        };
    }
    if crate::contract::is_contract(text) {
        return match crate::contract::parse(name, text) {
            Ok(parsed) => {
                ds.add_contract(name, text.len(), parsed);
                Some(Format::Contract)
            }
            Err(e) => {
                ds.warnings.push(format!("{name}: {e}"));
                None
            }
        };
    }
    if crate::claims::is_837(text) {
        return add_sent(ds, name, text, crate::claims::parse_837(text));
    }
    if crate::ack::is_ack(text) {
        return match crate::ack::parse(text) {
            Ok(a) => {
                ds.add_acks(name, text.len(), a);
                Some(Format::Ack)
            }
            Err(e) => {
                ds.warnings.push(format!("{name}: {e}"));
                None
            }
        };
    }
    match parse_835(text) {
        Err(_) if crate::claims::looks_like_claims_csv(text) => {
            let t = text.trim_start_matches('\u{feff}').trim_start();
            add_sent(ds, name, text, crate::claims::parse_csv(t))
        }
        Ok(parsed) => {
            let ok = !parsed.remittances.is_empty();
            ds.add_file(name, text.len(), parsed);
            ok.then_some(Format::X12)
        }
        Err(e) => {
            ds.warnings.push(format!("{name}: {e}"));
            None
        }
    }
}

/// Claims sent are kept to match with the remittances that answer them.
fn add_sent(
    ds: &mut Dataset,
    name: &str,
    text: &str,
    batch: Result<crate::claims::Batch, String>,
) -> Option<Format> {
    match batch {
        Ok(b) => {
            ds.add_sent(name, text.len(), b);
            Some(Format::Sent)
        }
        Err(e) => {
            ds.warnings.push(format!("{name}: {e}"));
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_file_twice_is_read_once() {
        let text = include_str!("../examples/meridian-2026-03-10.835");
        let mut ds = Dataset::new("test");
        assert_eq!(add_text(&mut ds, "a.835", text), Some(Format::X12));
        let (claims, lines, files) = (ds.claims.len(), ds.lines.len(), ds.files.len());
        assert!(claims > 0);
        // Again under another name, and again under the same one.
        assert_eq!(add_text(&mut ds, "a (1).835", text), Some(Format::X12));
        assert_eq!(add_text(&mut ds, "a.835", text), Some(Format::X12));
        assert_eq!(
            (ds.claims.len(), ds.lines.len(), ds.files.len()),
            (claims, lines, files)
        );
        assert_eq!(
            ds.warnings,
            [
                "a (1).835: the same as a.835, already added; skipped",
                "a.835: already added; skipped"
            ]
        );
        // A different file is still read.
        let sent = include_str!("../examples/claims-sample.837");
        assert_eq!(add_text(&mut ds, "sent.837", sent), Some(Format::Sent));
        assert!(!ds.sent.is_empty());
    }
}
