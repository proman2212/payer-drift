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
fn demo_worklist_tracks_outcomes_and_links_drifts() {
    let ds = demo_dataset(835);
    let report = payer_drift::report::build(&ds, &Config::default());
    let wl = &report.worklist;
    assert_eq!(
        report.drifts.len(),
        6,
        "resubmissions must not create drifts"
    );
    assert!(wl.items.len() > 1000, "{} denials", wl.items.len());
    let kind = |k: &str| {
        wl.items
            .iter()
            .filter(|i| i.outcome.as_ref().is_some_and(|o| o.kind == k))
            .count()
    };
    assert!(kind("recovered") > 100, "recovered {}", kind("recovered"));
    assert!(
        kind("denied_again") > 50,
        "denied again {}",
        kind("denied_again")
    );
    let open: Vec<_> = wl.items.iter().filter(|i| i.outcome.is_none()).collect();
    assert!(open.len() > 500);
    assert!(wl.items.iter().any(|i| i.repeat));
    // Every outcome points at a later decision, and keys are unique.
    let mut keys = std::collections::HashSet::new();
    for i in &wl.items {
        assert!(keys.insert(i.key.as_str()), "duplicate key {}", i.key);
        assert!(i.denied > 0.0 && i.denied <= i.billed + 0.01);
        assert!((0.0..=1.0).contains(&i.likely));
        if let Some(o) = &i.outcome {
            assert!(o.on >= i.on);
        }
    }
    // Denials from the planted CO-97 change are linked to that drift.
    let co97 = report
        .drifts
        .iter()
        .find(|d| d.carc.as_deref() == Some("CO-97"))
        .expect("CO-97 drift");
    let linked = wl
        .items
        .iter()
        .filter(|i| i.drift.as_deref() == Some(co97.id.as_str()))
        .count();
    assert!(linked > 10, "{linked} denials linked to the CO-97 drift");

    // Denials that match a mined payer rule point to it.
    let northwind = report
        .rules
        .rules
        .iter()
        .find(|r| r.payer_id == "NWHLT")
        .expect("Northwind rule");
    let matched: Vec<_> = wl
        .items
        .iter()
        .filter(|i| i.rule.as_deref() == Some(northwind.id.as_str()))
        .collect();
    assert!(matched.len() > 30, "{} items match the rule", matched.len());
    assert!(
        matched.iter().all(|i| i.payer_id == "NWHLT"
            && i.lines.iter().any(|l| l.code == "97110" && l.units >= 4.0))
    );
}

#[test]
fn rule_mining_finds_the_steady_payer_rules_on_every_seed() {
    for seed in [835, 1, 2, 3, 4] {
        let ds = demo_dataset(seed);
        let report = payer_drift::report::build(&ds, &Config::default());
        let rules = &report.rules.rules;
        let names: Vec<_> = rules.iter().map(|r| r.headline.as_str()).collect();
        assert_eq!(rules.len(), 5, "seed {seed}: {names:#?}");
        let has = |payer: &str, carc: &str, conds: &[&str]| {
            rules.iter().any(|r| {
                r.payer_id == payer
                    && r.carc == carc
                    && r.conditions.len() == conds.len()
                    && r.conditions
                        .iter()
                        .zip(conds)
                        .all(|(c, want)| format!("{}={}", c.kind, c.value) == *want)
            })
        };
        assert!(
            has("NWHLT", "CO-151", &["code=97110", "units=4"]),
            "seed {seed}: {names:#?}"
        );
        assert!(
            has("AURHP", "CO-97", &["family=em", "with=20610", "lacks=25"]),
            "seed {seed}: {names:#?}"
        );
        assert!(
            has("TDWMC", "CO-96", &["code=J3301"]),
            "seed {seed}: {names:#?}"
        );
        assert!(
            has("MRDN1", "CO-97", &["code=97110", "with=97140", "lacks=59"]),
            "seed {seed}: {names:#?}"
        );
        assert!(
            has("CBLT2", "CO-197", &["code=73721"]),
            "seed {seed}: {names:#?}"
        );
    }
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

fn findings(c: &payer_drift::check::ClaimCheck) -> Vec<&payer_drift::check::Finding> {
    c.findings
        .iter()
        .chain(c.lines.iter().flat_map(|l| &l.findings))
        .collect()
}

#[test]
fn claim_check_flags_each_planted_problem_in_the_sample_batch() {
    use payer_drift::check::Learned;
    use payer_drift::synth::{demo_claims_837, demo_dataset};
    use std::collections::HashSet;

    for seed in [835, 1, 2] {
        let ds = demo_dataset(seed);
        let rep = payer_drift::report::build(&ds, &Config::default());
        let learned = Learned::new(&ds, &rep);
        let sample = demo_claims_837(&ds);
        if seed == 835 {
            assert_eq!(
                sample,
                include_str!("../examples/claims-sample.837"),
                "examples/claims-sample.837 is stale: run `payer-drift demo --claims --out examples/claims-sample.837`"
            );
        }
        // The demo is dated from the end of its data, whatever the day.
        let far = NaiveDate::from_ymd_opt(2031, 5, 1).unwrap();
        let res = learned.check(&[("claims.837", &sample)], far);
        assert_eq!(res.as_of, ds.last_date().unwrap());
        let s = &res.summary;
        assert_eq!(
            (s.claims, s.fix, s.risk, s.review, s.clear),
            (23, 6, 1, 2, 14),
            "seed {seed}: {:#?}",
            s.groups
        );
        assert!(s.at_risk > 0.0 && s.at_risk < s.expected);

        // Every payer rule is tripped by the claim planted for it.
        let hit: HashSet<&str> = res
            .claims
            .iter()
            .flat_map(findings)
            .filter_map(|f| f.rule.as_deref())
            .collect();
        let all: HashSet<&str> = rep.rules.rules.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(hit, all, "seed {seed}");

        let only = |kind: &str| {
            let v: Vec<_> = res
                .claims
                .iter()
                .filter(|c| findings(c).iter().any(|f| f.kind == kind))
                .collect();
            assert_eq!(v.len(), 1, "seed {seed}: claims with {kind}");
            v[0]
        };
        let dup = only("duplicate");
        assert_eq!(
            (dup.payer_id.as_deref(), dup.status),
            (Some("SMMT7"), "fix")
        );
        assert_eq!(dup.at_risk, 0.0, "a paid claim risks no payment");
        // The corrected Meridian bundling denial carries 59 and is clear.
        let fixed = only("replaces");
        assert_eq!(
            (fixed.payer_id.as_deref(), fixed.status),
            (Some("MRDN1"), "clear")
        );
        assert!(
            fixed
                .lines
                .iter()
                .any(|l| l.code == "97110" && l.mods.contains("59"))
        );
        // The authorization denial resent unchanged trips the rule again.
        let resent = only("resubmit");
        assert_eq!(
            (resent.payer_id.as_deref(), resent.status),
            (Some("CBLT2"), "fix")
        );
        assert!(only("unknown_payer").payer_id.is_none());
        assert_eq!(only("new_code").payer_id.as_deref(), Some("SMMT7"));
        // Meridian's change is explained by its rule, so 97110 without
        // 97140 is not flagged.
        assert!(
            res.claims
                .iter()
                .all(|c| findings(c).iter().all(|f| f.kind != "change"))
        );
    }
}

#[test]
fn claim_check_reads_the_csv_template() {
    use payer_drift::check::Learned;
    let ds = payer_drift::synth::demo_dataset(835);
    let rep = payer_drift::report::build(&ds, &Config::default());
    let learned = Learned::new(&ds, &rep);
    let res = learned.check(
        &[("claims.csv", payer_drift::claims::TEMPLATE)],
        NaiveDate::from_ymd_opt(2026, 12, 18).unwrap(),
    );
    let status = |id: &str| res.claims.iter().find(|c| c.id == id).unwrap().status;
    assert_eq!(res.files[0].format, "csv");
    assert_eq!(status("NS26-030101"), "risk");
    assert_eq!(status("NS26-030102"), "fix");
    assert_eq!(status("NS26-030103"), "clear");
    assert_eq!(status("NS26-030104"), "clear");
    // A file that can't be read is reported, not fatal.
    let res = learned.check(
        &[("notes.txt", "hello")],
        NaiveDate::from_ymd_opt(2026, 12, 18).unwrap(),
    );
    assert!(res.claims.is_empty() && !res.files[0].warnings.is_empty());
}

fn underpaid(ds: &payer_drift::model::Dataset) -> payer_drift::underpay::Underpaid {
    payer_drift::report::build(ds, &Config::default()).underpaid
}

#[test]
fn underpayments_find_the_planted_patterns_on_every_seed() {
    for seed in [835, 1, 2] {
        let ds = demo_dataset(seed);
        let u = underpaid(&ds);
        let mut seen: Vec<(String, &str)> = u
            .patterns
            .iter()
            .map(|p| (p.payer_id.clone(), p.cause))
            .collect();
        seen.sort();
        assert_eq!(
            seen,
            vec![
                ("AURHP".to_string(), "rate"),
                ("MRDN1".to_string(), "old_rate"),
                ("SMMT7".to_string(), "units"),
            ],
            "seed {seed}: {:#?}",
            u.patterns.iter().map(|p| &p.title).collect::<Vec<_>>()
        );
        assert_eq!(u.basis, "mixed", "Tidewater has no contract rates");
        assert!(u.summary.usual_lines > 0 && u.summary.contract_lines > 0);
        assert_eq!(u.summary.above_lines, 0);
        // Tidewater has no fee schedule: its lines are gaps, mostly compared
        // with its usual rate instead.
        let tw: Vec<_> = u
            .coverage
            .gaps
            .iter()
            .filter(|g| g.payer_id == "TDWMC")
            .collect();
        assert!(!tw.is_empty() && tw.iter().all(|g| g.reason == "no_contract"));
        assert!(tw.iter().map(|g| g.usual).sum::<usize>() == u.summary.usual_lines);
        assert!(
            u.coverage.gaps.iter().all(|g| g.payer_id == "TDWMC"),
            "the contract covers every other payer's codes"
        );
        let pat = |c: &str| u.patterns.iter().find(|p| p.cause == c).unwrap();

        // Meridian: the renewal's codes, every line from the renewal on.
        let m = pat("old_rate");
        assert_eq!(m.since, Some(planted::meridian_renewal()));
        let mut codes = planted::MERIDIAN_RENEWAL_CODES.to_vec();
        codes.sort();
        assert_eq!(m.codes, codes);
        assert!(m.first_dos >= Some(planted::meridian_renewal()));
        let renewal: Vec<u32> = planted::MERIDIAN_RENEWAL_CODES
            .iter()
            .map(|c| ds.codes.get(c).unwrap())
            .collect();
        let meridian_since: std::collections::HashSet<(String, u32, Option<NaiveDate>)> = ds
            .lines
            .iter()
            .filter(|l| {
                ds.payers[l.payer as usize].key == "MRDN1"
                    && renewal.contains(&l.code)
                    && !l.denied
                    && !l.secondary
                    && l.allowed > 0.0
                    && l.dos >= Some(planted::meridian_renewal())
            })
            .map(|l| (ds.claims[l.claim as usize].pcn.clone(), l.code, l.dos))
            .collect();
        assert_eq!(
            m.lines,
            meridian_since.len(),
            "seed {seed}: every renewal line since July 1"
        );

        // Aurora: 99214 at the cut rate, against the contract, linked to the
        // detected fee-schedule drift, and every paid line since the cut.
        let a = pat("rate");
        assert_eq!(a.codes, vec!["99214".to_string()]);
        assert_eq!((a.expected_rate, a.paid_rate), (Some(163.75), Some(144.92)));
        assert!(
            a.drift
                .as_deref()
                .is_some_and(|d| d.starts_with("allowed-aurora"))
        );
        assert!(a.first_dos >= Some(planted::aurora_fee_cut()));
        let code = ds.codes.get("99214").unwrap();
        let paid_since: std::collections::HashSet<(String, Option<NaiveDate>)> = ds
            .lines
            .iter()
            .filter(|l| {
                ds.payers[l.payer as usize].key == "AURHP"
                    && l.code == code
                    && !l.denied
                    && l.allowed > 0.0
                    && l.dos >= Some(planted::aurora_fee_cut())
            })
            .map(|l| (ds.claims[l.claim as usize].pcn.clone(), l.dos))
            .collect();
        assert_eq!(a.lines, paid_since.len(), "seed {seed}");

        // Summit: one unit short on each line, all through the data.
        let s = pat("units");
        assert!(s.lines >= 30, "seed {seed}: {} lines", s.lines);
        assert!(s.first_dos < Some(NaiveDate::from_ymd_opt(2025, 7, 1).unwrap()));
        let lines: Vec<_> = u
            .claims
            .iter()
            .flat_map(|c| &c.lines)
            .filter(|l| u.patterns[l.pattern].cause == "units")
            .collect();
        assert_eq!(lines.len(), s.lines);
        assert!(lines.iter().all(|l| l.units_paid == Some(l.units - 1.0)));

        // Nothing else: Tidewater, Northwind and Cobalt pay as agreed.
        assert_eq!(u.summary.lines, m.lines + a.lines + s.lines);
        assert!(
            u.claims
                .iter()
                .all(|c| ["MRDN1", "AURHP", "SMMT7"].contains(&c.payer_id.as_str()))
        );
        let owed: f64 = u.claims.iter().map(|c| c.owed).sum();
        assert!((owed - u.summary.owed).abs() < 0.05);
    }
}

#[test]
fn without_a_contract_underpayments_use_each_payers_usual_rate() {
    let mut ds = demo_dataset(835);
    ds.contract.clear();
    ds.files.retain(|f| f.kind != "contract");
    let u = underpaid(&ds);
    assert_eq!(u.basis, "usual");
    let mut seen: Vec<(&str, &str)> = u
        .patterns
        .iter()
        .map(|p| (p.payer_id.as_str(), p.cause))
        .collect();
    seen.sort();
    // Meridian's unloaded renewal can't be seen without the contract.
    assert_eq!(seen, vec![("AURHP", "fee_cut"), ("SMMT7", "units")]);
    let a = u.patterns.iter().find(|p| p.cause == "fee_cut").unwrap();
    assert_eq!(a.expected_rate, Some(163.75), "the rate before the cut");
    assert_eq!(a.since, Some(planted::aurora_fee_cut()));
    assert!(a.drift.is_some());
    // With no contract at all, only lines that couldn't be compared at all
    // are gaps, not every payer for lacking a contract.
    assert!(
        u.coverage
            .gaps
            .iter()
            .all(|g| g.reason == "no_contract" && g.usual == 0)
    );
    assert_eq!(
        u.coverage.gaps.iter().map(|g| g.lines).sum::<usize>(),
        u.summary.not_compared_lines
    );
}

#[test]
fn fee_schedules_are_recognized_and_kept_apart_from_claims() {
    let mut ds = payer_drift::model::Dataset::new("t");
    let text = payer_drift::synth::demo_contract_csv();
    let got = payer_drift::ingest::add_text(&mut ds, "fees.csv", &text);
    assert_eq!(got, Some(payer_drift::ingest::Format::Contract));
    assert_eq!(ds.contract.len(), payer_drift::synth::demo_contract().len());
    assert!(ds.lines.is_empty());
    assert_eq!(ds.files[0].kind, "contract");
    // Dropped on the claim check, it is pointed elsewhere.
    let err = payer_drift::claims::read(&text).unwrap_err();
    assert!(err.contains("fee schedule"), "{err}");
    // The template reads too.
    let mut ds = payer_drift::model::Dataset::new("t");
    payer_drift::ingest::add_text(&mut ds, "t.csv", payer_drift::contract::TEMPLATE);
    assert_eq!(ds.contract.len(), 5);
}
