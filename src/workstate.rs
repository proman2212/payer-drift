//! What people record while they work denials: a status, an assignee and
//! notes per denial, plus appeal-window settings. The local server keeps it
//! in a JSON file; the browser keeps the same shape in local storage.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

pub const STATUSES: &[&str] = &[
    "open",
    "working",
    "appealed",
    "won",
    "lost",
    "written_off",
    "patient",
];

const MAX_ITEMS: usize = 200_000;
const MAX_NOTES: usize = 200;
const MAX_NOTE: usize = 4_000;
const MAX_NAME: usize = 80;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct WorkState {
    #[serde(default = "version")]
    pub version: u32,
    #[serde(default)]
    pub items: BTreeMap<String, ItemState>,
    #[serde(default)]
    pub settings: Settings,
}

fn version() -> u32 {
    1
}

impl Default for WorkState {
    fn default() -> Self {
        Self {
            version: version(),
            items: BTreeMap::new(),
            settings: Settings::default(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct ItemState {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub status: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub assignee: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<Note>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub updated: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Note {
    pub at: String,
    pub text: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Settings {
    /// Days from the denial to the appeal deadline, unless a payer has its own.
    #[serde(default = "default_days")]
    pub appeal_days: u32,
    #[serde(default)]
    pub payer_days: BTreeMap<String, u32>,
    /// Timely filing: days from the date of service to send a claim, unless
    /// a payer has its own limit.
    #[serde(default = "default_days")]
    pub filing_days: u32,
    #[serde(default)]
    pub payer_filing: BTreeMap<String, u32>,
}

fn default_days() -> u32 {
    90
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            appeal_days: default_days(),
            payer_days: BTreeMap::new(),
            filing_days: default_days(),
            payer_filing: BTreeMap::new(),
        }
    }
}

/// A change from the dashboard: items to replace (or remove, with `null`)
/// and optionally new settings.
#[derive(Deserialize, Debug, Default)]
pub struct Patch {
    #[serde(default)]
    pub items: BTreeMap<String, Option<ItemState>>,
    #[serde(default)]
    pub settings: Option<Settings>,
}

fn check_days(d: u32, what: &str) -> Result<(), String> {
    if (1..=3650).contains(&d) {
        Ok(())
    } else {
        Err(format!("{what} of {d} days is out of range"))
    }
}

impl ItemState {
    fn check(&self) -> Result<(), String> {
        if !self.status.is_empty() && !STATUSES.contains(&self.status.as_str()) {
            return Err(format!("unknown status {:?}", self.status));
        }
        if self.assignee.chars().count() > MAX_NAME {
            return Err("assignee is too long".into());
        }
        if self.notes.len() > MAX_NOTES {
            return Err("too many notes on one denial".into());
        }
        if self
            .notes
            .iter()
            .any(|n| n.text.chars().count() > MAX_NOTE || n.at.len() > 40)
        {
            return Err("a note is too long".into());
        }
        Ok(())
    }

    fn is_empty(&self) -> bool {
        (self.status.is_empty() || self.status == "open")
            && self.assignee.is_empty()
            && self.notes.is_empty()
    }
}

impl WorkState {
    /// Apply a patch, all or nothing.
    pub fn apply(&mut self, patch: Patch) -> Result<(), String> {
        for (k, v) in &patch.items {
            if k.is_empty() || k.len() > 300 {
                return Err("invalid denial key".into());
            }
            if let Some(v) = v {
                v.check()?;
            }
        }
        if let Some(s) = &patch.settings {
            check_days(s.appeal_days, "appeal window")?;
            for &d in s.payer_days.values() {
                check_days(d, "appeal window")?;
            }
            check_days(s.filing_days, "filing limit")?;
            for &d in s.payer_filing.values() {
                check_days(d, "filing limit")?;
            }
        }
        let mut next = self.clone();
        for (k, v) in patch.items {
            match v {
                Some(v) if !v.is_empty() => {
                    next.items.insert(k, v);
                }
                _ => {
                    next.items.remove(&k);
                }
            }
        }
        if next.items.len() > MAX_ITEMS {
            return Err("too many saved denials".into());
        }
        if let Some(s) = patch.settings {
            next.settings = s;
        }
        *self = next;
        Ok(())
    }

    /// Read the file, or start empty when it does not exist yet.
    pub fn load(path: &Path) -> anyhow::Result<Self> {
        match std::fs::read_to_string(path) {
            Ok(text) => {
                let mut st: WorkState = serde_json::from_str(&text)?;
                st.items.retain(|_, v| v.check().is_ok());
                Ok(st)
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.into()),
        }
    }

    /// Write atomically: a crash mid-write never leaves a half file.
    pub fn save(&self, path: &Path) -> anyhow::Result<()> {
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        std::fs::rename(&tmp, path)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patches_validate_and_round_trip() {
        let mut st = WorkState::default();
        let patch: Patch = serde_json::from_str(
            r#"{"items":{"P|A1|2026-01-02":{"status":"appealed","assignee":"Dana",
                "notes":[{"at":"2026-01-03T10:00:00Z","text":"Sent appeal"}]}},
                "settings":{"appeal_days":120,"payer_days":{"P":180}}}"#,
        )
        .unwrap();
        st.apply(patch).unwrap();
        assert_eq!(st.items["P|A1|2026-01-02"].status, "appealed");
        assert_eq!(st.settings.payer_days["P"], 180);
        assert_eq!(st.settings.filing_days, 90, "saved before filing limits");

        let filing: Patch = serde_json::from_str(
            r#"{"settings":{"appeal_days":120,"filing_days":365,"payer_filing":{"P":180}}}"#,
        )
        .unwrap();
        st.apply(filing).unwrap();
        assert_eq!(st.settings.payer_filing["P"], 180);
        let too_long: Patch = serde_json::from_str(r#"{"settings":{"filing_days":9000}}"#).unwrap();
        assert!(st.apply(too_long).unwrap_err().contains("filing limit"));
        assert_eq!(st.settings.filing_days, 365);

        let bad: Patch =
            serde_json::from_str(r#"{"items":{"P|B2|2026-01-02":{"status":"maybe"}}}"#).unwrap();
        assert!(st.apply(bad).is_err());
        assert_eq!(st.items.len(), 1, "a rejected patch changes nothing");

        let clear: Patch = serde_json::from_str(r#"{"items":{"P|A1|2026-01-02":null}}"#).unwrap();
        st.apply(clear).unwrap();
        assert!(st.items.is_empty());

        let dir = std::env::temp_dir().join(format!("pd-work-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("w.json");
        st.save(&path).unwrap();
        assert_eq!(WorkState::load(&path).unwrap(), st);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
