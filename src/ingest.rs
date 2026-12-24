//! Loading 835 files and template CSVs.

use crate::era::parse_835;
use crate::model::Dataset;
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

const EXTENSIONS: &[&str] = &["835", "edi", "era", "txt", "x12", "dat", "csv", "tsv"];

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

/// Parse every 835 and template CSV under the given files or directories.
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
}

impl Format {
    pub fn label(self) -> &'static str {
        match self {
            Format::X12 => "835",
            Format::Csv => "csv",
            Format::Contract => "contract",
        }
    }
}

/// Parse one file's text (an 835 or a template CSV) into the dataset,
/// recording failures as warnings. Returns the format when anything was read.
pub fn add_text(ds: &mut Dataset, name: &str, text: &str) -> Option<Format> {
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
        ds.warnings.push(format!(
            "{name}: this is an 837 of claims to send, not an 835 remittance. Check it on the Check claims page"
        ));
        return None;
    }
    match parse_835(text) {
        Err(_) if crate::claims::looks_like_claims_csv(text) => {
            ds.warnings.push(format!(
                "{name}: these look like claims to send (there is no paid column). Check them on the Check claims page, or add paid amounts to learn from them"
            ));
            None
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
