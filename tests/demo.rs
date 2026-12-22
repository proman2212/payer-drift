//! End-to-end check against the synthetic practice: every planted change
//! must be found, close to its true date, and nothing else may be flagged.

use chrono::NaiveDate;
use payer_drift::detect::{Config, Drift, detect};
use payer_drift::synth::{demo_dataset, planted};

fn find<'a>(drifts: &'a [Drift], payer: &str, kind: &str) -> &'a Drift {
    drifts
        .iter()
        .find(|d| d.payer_id == payer && d.kind == kind)
        .unwrap_or_else(|| {
            let seen: Vec<String> = drifts.iter().map(|d| d.headline.clone()).collect();
            panic!("no {kind} drift for {payer}; found: {seen:#?}")
        })
}

fn near(found: NaiveDate, truth: NaiveDate, early: i64, late: i64) {
    let off = (found - truth).num_days();
    assert!(
        (-early..=late).contains(&off),
        "onset {found} is {off} days from the planted {truth}"
    );
}

fn check_seed(seed: u64) {
    let ds = demo_dataset(seed);
    let drifts = detect(&ds, &Config::default());

    let m = find(&drifts, "MRDN1", "denial_spike");
    assert_eq!(m.code.as_deref(), Some("97110"));
    assert_eq!(m.carc.as_deref(), Some("CO-97"));
    assert_eq!(m.status, "active");
    near(m.onset, planted::meridian_co97(), 7, 14);

    let a = find(&drifts, "AURHP", "payment_cut");
    assert_eq!(a.code.as_deref(), Some("99214"));
    near(a.onset, planted::aurora_fee_cut(), 7, 21);

    let t = find(&drifts, "TDWMC", "improvement");
    assert_eq!(t.code.as_deref(), Some("97530"));
    assert_eq!(t.carc.as_deref(), Some("CO-151"));
    near(t.onset, planted::tidewater_fix(), 14, 21);

    let s = find(&drifts, "SMMT7", "denial_spike");
    assert_eq!(s.carc.as_deref(), Some("CO-16"));
    assert_eq!(s.status, "resolved", "the Summit glitch was fixed");
    let (start, end) = planted::summit_glitch();
    near(s.onset, start, 7, 14);
    near(s.resolved_on.expect("resolved date"), end, 14, 14);

    let n = find(&drifts, "NWHLT", "slowdown");
    near(n.onset, planted::northwind_slowdown(), 0, 28);

    let c = find(&drifts, "CBLT2", "new_code");
    assert_eq!(c.code.as_deref(), Some("73721"));
    assert_eq!(c.carc.as_deref(), Some("CO-197"));
    near(c.onset, planted::cobalt_auth(), 7, 21);

    assert_eq!(
        drifts.len(),
        6,
        "unexpected extra drifts: {:#?}",
        drifts.iter().map(|d| &d.headline).collect::<Vec<_>>()
    );
}

#[test]
fn finds_every_planted_change_default_seed() {
    check_seed(835);
}

#[test]
fn finds_every_planted_change_other_seeds() {
    for seed in [7, 42, 2026] {
        check_seed(seed);
    }
}

#[test]
fn report_serializes() {
    let ds = demo_dataset(835);
    let report = payer_drift::report::build(&ds, &Config::default());
    let json = serde_json::to_string(&report).expect("report serializes");
    assert!(json.contains("\"drifts\""));
    assert_eq!(report.payers.len(), 6);
    // Patient names in the synthetic files must never reach the report.
    assert!(!json.contains("DEMO*PATIENT") && !json.contains("PATIENT1"));
}

#[test]
fn csv_template_finds_the_same_changes_as_835s() {
    use payer_drift::{csv, era, ingest, model::Dataset, synth};
    let remittances: Vec<_> = synth::generate(835)
        .iter()
        .flat_map(|f| {
            era::parse_835(&f.content)
                .expect("demo 835 parses")
                .remittances
        })
        .collect();
    let text = csv::to_csv(&remittances);
    let mut ds = Dataset::new("csv");
    assert_eq!(
        ingest::add_text(&mut ds, "practice.csv", &text),
        Some(ingest::Format::Csv)
    );
    assert!(
        ds.warnings.is_empty(),
        "{:?}",
        &ds.warnings[..ds.warnings.len().min(5)]
    );
    let from_csv: Vec<String> = detect(&ds, &Config::default())
        .into_iter()
        .map(|d| d.headline)
        .collect();
    let from_835: Vec<String> = detect(&demo_dataset(835), &Config::default())
        .into_iter()
        .map(|d| d.headline)
        .collect();
    assert_eq!(from_csv, from_835);
}
