//! Loading 835 files from disk.

use crate::era::parse_835;
use crate::model::Dataset;
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

const EXTENSIONS: &[&str] = &["835", "edi", "era", "txt", "x12", "dat"];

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

/// Parse every 835 under the given files or directories.
pub fn load_paths(paths: &[PathBuf]) -> Result<Dataset> {
    let label = paths
        .iter()
        .map(|p| p.display().to_string())
        .collect::<Vec<_>>()
        .join(", ");
    let mut ds = Dataset::new(label);
    let mut files = Vec::new();
    for p in paths {
        collect(p, &mut files)?;
    }
    files.sort();
    for f in files {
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

/// Parse one file's text into the dataset, recording failures as warnings.
pub fn add_text(ds: &mut Dataset, name: &str, text: &str) -> bool {
    match parse_835(text) {
        Ok(parsed) => {
            let ok = !parsed.remittances.is_empty();
            ds.add_file(name, text.len(), parsed);
            ok
        }
        Err(e) => {
            ds.warnings.push(format!("{name}: {e}"));
            false
        }
    }
}
