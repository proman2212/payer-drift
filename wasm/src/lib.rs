//! Payer Drift's detection engine compiled to WebAssembly, so the static
//! dashboard can learn from files the viewer drops in without uploading
//! them anywhere.
//!
//! There is no wasm-bindgen: the page drives a small C ABI directly.
//!
//! 1. `pd_alloc` a buffer, copy a file's bytes in, `pd_add` it, `pd_free`.
//! 2. `pd_build` runs detection and returns the report JSON's length.
//! 3. Read that many bytes from `pd_out_ptr`.
//!
//! Files accumulate until `pd_reset`.
//!
//! Claims about to be sent are checked the same way: `pd_check_add` each
//! file, then `pd_check` returns the results JSON's length. `pd_demo` loads
//! the synthetic demo practice, so its claims can be checked too.
//! `pd_check_filing` sets the filing limits they are checked against, as
//! the worklist settings' JSON (`{"filing_days": 90, "payer_filing": {}}`).
//! `pd_fix` makes the fixes chosen in the files, from JSON
//! (`[{"name", "text", "edits": [{"claim", "id", "ops"}]}]`), and returns the
//! length of the corrected files' JSON.

use chrono::{DateTime, FixedOffset};
use payer_drift::check::{Filing, Learned};
use payer_drift::detect::Config;
use payer_drift::ingest::{self, Format};
use payer_drift::model::Dataset;
use payer_drift::{report, synth};
use std::cell::RefCell;

struct Engine {
    ds: Dataset,
    out: Vec<u8>,
    /// What claims are checked against, from the last build.
    learned: Option<Learned>,
    /// Claim files waiting for `pd_check`.
    claims: Vec<(String, String)>,
    /// The filing limits claims are checked against.
    filing: Filing,
}

fn empty() -> Dataset {
    Dataset::new("Files read in this browser")
}

thread_local! {
    static ENGINE: RefCell<Engine> = RefCell::new(Engine {
        ds: empty(),
        out: Vec::new(),
        learned: None,
        claims: Vec::new(),
        filing: Filing::default(),
    });
}

/// Reserve `len` bytes in the module's memory for the page to write into.
#[unsafe(no_mangle)]
pub extern "C" fn pd_alloc(len: usize) -> *mut u8 {
    let mut buf = Vec::<u8>::with_capacity(len.max(1));
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

/// Release a buffer from `pd_alloc`.
///
/// # Safety
/// `ptr` and `len` must be exactly those of one earlier `pd_alloc` call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pd_free(ptr: *mut u8, len: usize) {
    drop(unsafe { Vec::from_raw_parts(ptr, 0, len.max(1)) });
}

/// Forget every file read so far.
#[unsafe(no_mangle)]
pub extern "C" fn pd_reset() {
    ENGINE.with_borrow_mut(|e| {
        e.ds = empty();
        e.out = Vec::new();
        e.learned = None;
        e.claims.clear();
    });
}

/// Load the synthetic demo practice in place of any files read. Returns the
/// number of remittance files it has.
#[unsafe(no_mangle)]
pub extern "C" fn pd_demo() -> usize {
    ENGINE.with_borrow_mut(|e| {
        e.ds = synth::demo_dataset(835);
        e.out = Vec::new();
        e.learned = None;
        e.claims.clear();
        e.ds.files.len()
    })
}

/// Read one file. Returns 1 for an 835, 2 for a template CSV, 3 for a fee
/// schedule, 4 for claims sent (an 837 or a claims CSV), 5 for their
/// acknowledgments (a 999 or 277CA) and 0 when nothing could be read (the
/// reason is in the report's warnings).
///
/// # Safety
/// Both pointer and length pairs must describe initialized buffers from
/// `pd_alloc`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pd_add(
    name: *const u8,
    name_len: usize,
    data: *const u8,
    data_len: usize,
) -> u32 {
    let name =
        String::from_utf8_lossy(unsafe { std::slice::from_raw_parts(name, name_len) }).into_owned();
    let text = String::from_utf8_lossy(unsafe { std::slice::from_raw_parts(data, data_len) });
    ENGINE.with_borrow_mut(|e| {
        e.learned = None;
        match ingest::add_text(&mut e.ds, &name, &text) {
            Some(Format::X12) => 1,
            Some(Format::Csv) => 2,
            Some(Format::Contract) => 3,
            Some(Format::Sent) => 4,
            Some(Format::Ack) => 5,
            None => 0,
        }
    })
}

fn clock(unix_seconds: f64, utc_offset_minutes: i32) -> DateTime<FixedOffset> {
    let utc = FixedOffset::east_opt(0).expect("zero offset");
    let offset = FixedOffset::east_opt(utc_offset_minutes.saturating_mul(60)).unwrap_or(utc);
    DateTime::from_timestamp(unix_seconds as i64, 0)
        .unwrap_or_default()
        .with_timezone(&offset)
}

/// Learn from every file read so far and keep the report as JSON. `now` is
/// the viewer's clock, since WebAssembly has none. Returns the JSON length.
#[unsafe(no_mangle)]
pub extern "C" fn pd_build(unix_seconds: f64, utc_offset_minutes: i32) -> usize {
    let now = clock(unix_seconds, utc_offset_minutes);
    ENGINE.with_borrow_mut(|e| {
        if !e.ds.synthetic {
            let n = e.ds.files.len();
            e.ds.source = format!(
                "{n} file{} read in this browser",
                if n == 1 { "" } else { "s" }
            );
        }
        let rep = report::build_at(&e.ds, &Config::default(), now);
        e.learned = Some(Learned::new(&e.ds, &rep));
        e.out = serde_json::to_vec(&rep).unwrap_or_default();
        e.out.len()
    })
}

/// Queue one file of claims to check: an 837 or a claims CSV.
///
/// # Safety
/// Both pointer and length pairs must describe initialized buffers from
/// `pd_alloc`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pd_check_add(
    name: *const u8,
    name_len: usize,
    data: *const u8,
    data_len: usize,
) {
    let name =
        String::from_utf8_lossy(unsafe { std::slice::from_raw_parts(name, name_len) }).into_owned();
    let text =
        String::from_utf8_lossy(unsafe { std::slice::from_raw_parts(data, data_len) }).into_owned();
    ENGINE.with_borrow_mut(|e| e.claims.push((name, text)));
}

/// Make fixes in files of claims: JSON in, the corrected files' JSON in the
/// output buffer, its length returned. Nothing learned is needed.
///
/// # Safety
/// The pointer and length must describe an initialized buffer from
/// `pd_alloc`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pd_fix(data: *const u8, data_len: usize) -> usize {
    let bytes = unsafe { std::slice::from_raw_parts(data, data_len) };
    let json = match serde_json::from_slice::<Vec<payer_drift::fix::FileEdits>>(bytes) {
        Ok(files) => serde_json::to_vec(&payer_drift::fix::apply_all(&files)),
        Err(e) => serde_json::to_vec(&serde_json::json!({ "error": e.to_string() })),
    }
    .unwrap_or_default();
    ENGINE.with_borrow_mut(|e| {
        e.out = json;
        e.out.len()
    })
}

/// Set the filing limits claims are checked against, from the worklist
/// settings' JSON (other fields are ignored). Returns 1, or 0 when the JSON
/// can't be read or a limit is out of range, leaving the limits as they were.
///
/// # Safety
/// The pointer and length must describe an initialized buffer from
/// `pd_alloc`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pd_check_filing(data: *const u8, data_len: usize) -> u32 {
    let bytes = unsafe { std::slice::from_raw_parts(data, data_len) };
    match serde_json::from_slice::<Filing>(bytes) {
        Ok(f)
            if (1..=3650).contains(&f.filing_days)
                && f.payer_filing.values().all(|d| (1..=3650).contains(d)) =>
        {
            ENGINE.with_borrow_mut(|e| e.filing = f);
            1
        }
        _ => 0,
    }
}

/// Check the queued claims against what was learned, learning first if
/// nothing was built yet. Returns the results JSON's length; read it from
/// `pd_out_ptr`. The queue is emptied.
#[unsafe(no_mangle)]
pub extern "C" fn pd_check(unix_seconds: f64, utc_offset_minutes: i32) -> usize {
    let now = clock(unix_seconds, utc_offset_minutes);
    ENGINE.with_borrow_mut(|e| {
        if e.learned.is_none() {
            let rep = report::build_at(&e.ds, &Config::default(), now);
            e.learned = Some(Learned::new(&e.ds, &rep));
        }
        let files = std::mem::take(&mut e.claims);
        let refs: Vec<(&str, &str)> = files
            .iter()
            .map(|(n, t)| (n.as_str(), t.as_str()))
            .collect();
        let res = e
            .learned
            .as_ref()
            .map(|l| l.check_with(&refs, now.date_naive(), &e.filing));
        e.out = serde_json::to_vec(&res).unwrap_or_default();
        e.out.len()
    })
}

/// Where the last `pd_build` report JSON starts.
#[unsafe(no_mangle)]
pub extern "C" fn pd_out_ptr() -> *const u8 {
    ENGINE.with_borrow(|e| e.out.as_ptr())
}
