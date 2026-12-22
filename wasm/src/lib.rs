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

use chrono::{DateTime, FixedOffset};
use payer_drift::detect::Config;
use payer_drift::ingest::{self, Format};
use payer_drift::model::Dataset;
use payer_drift::report;
use std::cell::RefCell;

struct Engine {
    ds: Dataset,
    out: Vec<u8>,
}

fn empty() -> Dataset {
    Dataset::new("Files read in this browser")
}

thread_local! {
    static ENGINE: RefCell<Engine> = RefCell::new(Engine { ds: empty(), out: Vec::new() });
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
    });
}

/// Read one file. Returns 1 for an 835, 2 for a template CSV and 0 when
/// nothing could be read (the reason is in the report's warnings).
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
    ENGINE.with_borrow_mut(|e| match ingest::add_text(&mut e.ds, &name, &text) {
        Some(Format::X12) => 1,
        Some(Format::Csv) => 2,
        None => 0,
    })
}

/// Learn from every file read so far and keep the report as JSON. `now` is
/// the viewer's clock, since WebAssembly has none. Returns the JSON length.
#[unsafe(no_mangle)]
pub extern "C" fn pd_build(unix_seconds: f64, utc_offset_minutes: i32) -> usize {
    let utc = FixedOffset::east_opt(0).expect("zero offset");
    let offset = FixedOffset::east_opt(utc_offset_minutes.saturating_mul(60)).unwrap_or(utc);
    let now = DateTime::from_timestamp(unix_seconds as i64, 0)
        .unwrap_or_default()
        .with_timezone(&offset);
    ENGINE.with_borrow_mut(|e| {
        let n = e.ds.files.len();
        e.ds.source = format!(
            "{n} file{} read in this browser",
            if n == 1 { "" } else { "s" }
        );
        let rep = report::build_at(&e.ds, &Config::default(), now);
        e.out = serde_json::to_vec(&rep).unwrap_or_default();
        e.out.len()
    })
}

/// Where the last `pd_build` report JSON starts.
#[unsafe(no_mangle)]
pub extern "C" fn pd_out_ptr() -> *const u8 {
    ENGINE.with_borrow(|e| e.out.as_ptr())
}
