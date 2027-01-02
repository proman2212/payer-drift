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
            (29, 9, 1, 4, 15),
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
        // What the 999s and 277CAs said about claims already sent.
        let ack = |kind: &str| -> (
            &payer_drift::check::ClaimCheck,
            &payer_drift::check::Finding,
        ) {
            let c = only(kind);
            let f = findings(c).into_iter().find(|f| f.kind == kind).unwrap();
            let row = rep
                .matching
                .claims
                .iter()
                .find(|r| Some(&r.key) == f.sent.as_ref())
                .unwrap_or_else(|| panic!("seed {seed}: {kind} links to its claim sent"));
            assert_eq!(row.id, c.id);
            (c, f)
        };
        // A claim Meridian rejected, corrected as a replacement: nothing is
        // on file to replace, so it must go as a new claim.
        let (c, f) = ack("replaces_rejected");
        assert_eq!(
            (
                c.payer_id.as_deref(),
                c.frequency.as_str(),
                c.status,
                f.severity
            ),
            (Some("MRDN1"), "7", "fix", "fix")
        );
        assert!(f.detail.contains("A7:164:IL"), "{}", f.detail);
        assert!(f.action.contains("frequency code 1"));
        // From the batch the 999 rejected, sent again: right, once fixed.
        let (c, f) = ack("was_rejected");
        assert_eq!(
            (c.frequency.as_str(), c.status, f.severity),
            ("1", "review", "note")
        );
        assert!(f.detail.contains("NM108 and NM109"), "{}", f.detail);
        // Accepted by Tidewater and still being decided: a duplicate.
        let (c, f) = ack("in_process");
        assert_eq!(
            (
                c.payer_id.as_deref(),
                c.status,
                f.severity,
                f.carc.as_deref()
            ),
            (Some("TDWMC"), "fix", "fix", Some("CO-18"))
        );
        // From Aurora's lost batch, never acknowledged: sending it again is
        // right.
        let (c, f) = ack("unacknowledged");
        assert_eq!(
            (c.payer_id.as_deref(), c.status, f.severity),
            (Some("AURHP"), "clear", "info")
        );
        // Timely filing at the default 90 days: a September visit from a
        // backlog is past the limit, one from late September close to it.
        let filing = |key: &str| -> Vec<&payer_drift::check::ClaimCheck> {
            res.claims
                .iter()
                .filter(|c| findings(c).iter().any(|f| f.key == key))
                .collect()
        };
        let past = filing("filing_past");
        assert_eq!(past.len(), 1, "seed {seed}");
        assert_eq!(
            (past[0].payer_id.as_deref(), past[0].status),
            (Some("SMMT7"), "fix")
        );
        assert!(
            past[0].at_risk > 0.0,
            "a claim past the limit risks its payment"
        );
        let soon = filing("filing_soon");
        assert_eq!(soon.len(), 1, "seed {seed}");
        assert_eq!(
            (soon[0].payer_id.as_deref(), soon[0].status),
            (Some("TDWMC"), "review")
        );
        assert_eq!(res.filing, payer_drift::check::Filing::default());
        // The Meridian correction names the payer's claim number.
        assert!(
            res.claims
                .iter()
                .all(|c| findings(c).iter().all(|f| f.kind != "payer_ref"))
        );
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

#[test]
fn claim_check_reads_the_acknowledgments_of_claims_sent() {
    use payer_drift::check::Learned;
    use payer_drift::matching::ClaimRow;
    let ds = payer_drift::synth::demo_dataset(835);
    let rep = payer_drift::report::build(&ds, &Config::default());
    let learned = Learned::new(&ds, &rep);
    let rows = &rep.matching.claims;
    let icn = |r: &ClaimRow| {
        r.ack
            .as_ref()
            .map_or(String::new(), |a| a.payer_claim_id.clone())
    };
    let payer_ok = |r: &ClaimRow| {
        r.ack
            .as_ref()
            .is_some_and(|a| a.by_payer && a.stage == "accepted")
    };
    let accepted = rows
        .iter()
        .find(|r| r.status == "waiting" && r.submissions == 1 && payer_ok(r) && !icn(r).is_empty())
        .expect("a claim the payer accepted and is deciding");
    let unconfirmed = rows
        .iter()
        .find(|r| {
            r.status == "overdue"
                && r.submissions == 1
                && r.ack.as_ref().is_none_or(|a| !a.by_payer)
        })
        .expect("a claim the payer never acknowledged");
    let rejected = rows
        .iter()
        .find(|r| r.status == "rejected")
        .expect("a claim rejected");
    // A claim sent again as itself: its first line, with a frequency code
    // and a payer claim number.
    let line = |r: &ClaimRow, freq: &str, icn: &str| {
        let l = &r.lines[0];
        format!(
            "{},{},{},{},{},{},{},{:.2},{freq},{icn}\n",
            r.id,
            r.payer,
            r.payer_id,
            l.dos.map(|d| d.to_string()).unwrap_or_default(),
            l.code,
            l.mods.replace(':', " "),
            l.units,
            l.billed
        )
    };
    let check = |r: &ClaimRow, freq: &str, icn: &str| {
        let csv = format!(
            "claim_id,payer_name,payer_id,date_of_service,procedure_code,modifiers,units,billed,frequency,payer_claim_number\n{}",
            line(r, freq, icn)
        );
        let res = learned.check(
            &[("claims.csv", &csv)],
            NaiveDate::from_ymd_opt(2026, 12, 18).unwrap(),
        );
        let c = res.claims.into_iter().next().unwrap();
        let fs: Vec<(String, &'static str, String)> = c
            .findings
            .iter()
            .filter(|f| f.sent.is_some())
            .map(|f| (f.kind.to_string(), f.severity, f.key.clone()))
            .collect();
        fs
    };
    let has = |fs: &[(String, &str, String)], key: &str, sev: &str| {
        fs.iter().any(|(_, s, k)| k == key && *s == sev)
    };

    // Accepted and still being decided.
    let fs = check(accepted, "1", "");
    assert!(has(&fs, "in_process", "fix"), "{fs:?}");
    let fs = check(accepted, "7", &icn(accepted));
    assert!(
        fs.iter().any(|(k, s, _)| k == "replaces" && *s == "info"),
        "{fs:?}"
    );
    assert!(!fs.iter().any(|(k, ..)| k == "payer_ref"), "{fs:?}");
    let fs = check(accepted, "7", "XX000000");
    assert!(has(&fs, "payer_ref_mismatch", "fix"), "{fs:?}");
    let fs = check(accepted, "7", "");
    assert!(has(&fs, "payer_ref", "risk"), "{fs:?}");

    // Sent, and never acknowledged by the payer: sending it again is right,
    // correcting it isn't.
    let fs = check(unconfirmed, "1", "");
    assert!(has(&fs, "unacknowledged", "info"), "{fs:?}");
    let fs = check(unconfirmed, "7", "");
    assert!(has(&fs, "replaces_unconfirmed", "risk"), "{fs:?}");

    // Rejected: a void has nothing to cancel either.
    let fs = check(rejected, "8", "");
    assert!(has(&fs, "replaces_rejected", "fix"), "{fs:?}");
    assert!(!fs.iter().any(|(k, ..)| k == "payer_ref"), "{fs:?}");
    let fs = check(rejected, "1", "");
    assert!(has(&fs, "was_rejected", "note"), "{fs:?}");

    // Without acknowledgments, a claim sent and still on time.
    let mut bare = ds.clone();
    bare.acks.clear();
    bare.batch_acks.clear();
    let rep2 = payer_drift::report::build(&bare, &Config::default());
    let learned2 = Learned::new(&bare, &rep2);
    let w = rep2
        .matching
        .claims
        .iter()
        .find(|r| r.status == "waiting" && r.submissions == 1)
        .expect("a claim waiting");
    let csv = format!(
        "claim_id,payer_name,payer_id,date_of_service,procedure_code,modifiers,units,billed,frequency,payer_claim_number\n{}",
        line(w, "1", "")
    );
    let res = learned2.check(
        &[("claims.csv", &csv)],
        NaiveDate::from_ymd_opt(2026, 12, 18).unwrap(),
    );
    assert!(
        res.claims[0]
            .findings
            .iter()
            .any(|f| f.key == "in_process_waiting" && f.severity == "risk"),
        "{:?}",
        res.claims[0].findings
    );
    assert!(!res.learned.acks);

    // Another visit under the same claim number is another claim.
    let csv = format!(
        "claim_id,payer_name,payer_id,date_of_service,procedure_code,units,billed\n{},{},{},2026-12-17,99499,1,10.00\n",
        rejected.id, rejected.payer, rejected.payer_id
    );
    let res = learned.check(
        &[("claims.csv", &csv)],
        NaiveDate::from_ymd_opt(2026, 12, 18).unwrap(),
    );
    assert!(res.claims[0].findings.iter().all(|f| f.sent.is_none()));
}

#[test]
fn claim_check_holds_claims_to_filing_limits() {
    use payer_drift::check::{Filing, Learned};
    let ds = payer_drift::synth::demo_dataset(835);
    let rep = payer_drift::report::build(&ds, &Config::default());
    let learned = Learned::new(&ds, &rep);
    let sample = payer_drift::synth::demo_claims_837(&ds);
    let day = NaiveDate::from_ymd_opt(2026, 12, 18).unwrap();
    let run = |f: &Filing| learned.check_with(&[("claims.837", &sample)], day, f);
    let filing_findings = |res: &payer_drift::check::CheckReport| -> Vec<(String, String, String)> {
        res.claims
            .iter()
            .flat_map(|c| {
                c.lines
                    .iter()
                    .flat_map(|l| &l.findings)
                    .filter(|f| f.kind == "filing")
                    .map(|f| (c.id.clone(), f.key.clone(), f.action.clone()))
                    .collect::<Vec<_>>()
            })
            .collect()
    };

    // A longer limit for everyone clears both.
    let res = run(&Filing {
        filing_days: 120,
        ..Filing::default()
    });
    assert!(filing_findings(&res).is_empty());
    assert_eq!(res.summary.fix, 8);

    // A payer's own limit wins over the default.
    let mut f = Filing::default();
    f.payer_filing.insert("SMMT7".into(), 60);
    f.payer_filing.insert("tdwmc".into(), 365);
    let res = run(&f);
    let got = filing_findings(&res);
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].1, "filing_past");
    let line = res
        .claims
        .iter()
        .flat_map(|c| c.lines.iter().flat_map(|l| &l.findings))
        .find(|f| f.key == "filing_past")
        .unwrap();
    assert_eq!(line.title, "Past the filing limit by 41 days");
    assert_eq!(line.carc.as_deref(), Some("CO-29"));

    // With a 30-day limit, Aurora's lost batch (served and sent October 13)
    // is past it, but was first sent in time. Claims on file, decided or
    // accepted by the payer, aren't held to it: the Meridian replacement,
    // Tidewater's claim being decided, Summit's paid one.
    let res = run(&Filing {
        filing_days: 30,
        ..Filing::default()
    });
    let got = filing_findings(&res);
    let lost = res
        .claims
        .iter()
        .find(|c| c.findings.iter().any(|f| f.kind == "unacknowledged"))
        .unwrap();
    let (_, key, action) = got.iter().find(|(id, ..)| *id == lost.id).unwrap();
    assert_eq!(key, "filing_past");
    assert!(
        action.contains("first sent on October 13, 2026, in time"),
        "{action}"
    );
    for kind in ["replaces", "in_process", "duplicate"] {
        let c = res
            .claims
            .iter()
            .find(|c| c.findings.iter().any(|f| f.kind == kind))
            .unwrap();
        assert!(
            got.iter().all(|(id, ..)| *id != c.id),
            "{kind}: a claim on file has no filing limit to meet"
        );
    }
    // A rejected claim was never on file: its limit keeps running (it was
    // served December 8).
    let res = run(&Filing {
        filing_days: 5,
        ..Filing::default()
    });
    let got = filing_findings(&res);
    let rejected = res
        .claims
        .iter()
        .find(|c| c.findings.iter().any(|f| f.kind == "replaces_rejected"))
        .unwrap();
    assert!(
        got.iter()
            .any(|(id, key, _)| *id == rejected.id && key == "filing_past")
    );

    // The last day.
    let res = run(&Filing {
        filing_days: 84,
        ..Filing::default()
    });
    assert!(
        res.claims
            .iter()
            .flat_map(|c| c.lines.iter().flat_map(|l| &l.findings))
            .any(|f| f.title == "Last day to file"),
        "the Tidewater claim served September 25 is due December 18"
    );
}

/// What a clearinghouse checks in an 837 before anything else: the control
/// counts, HL and LX numbering, and claim totals that add up.
fn assert_well_formed_837(text: &str) {
    let segs: Vec<Vec<&str>> = text
        .split('~')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.split('*').collect())
        .collect();
    let (mut st, mut hl, mut lx) = (0, 0, 0);
    let mut clm: Option<(f64, f64)> = None;
    let close = |clm: &mut Option<(f64, f64)>| {
        if let Some((want, got)) = clm.take() {
            assert!((want - got).abs() < 0.005, "CLM02 {want}, lines {got}");
        }
    };
    for (i, s) in segs.iter().enumerate() {
        match s[0] {
            "ST" => {
                st = i;
                hl = 0;
            }
            "HL" => {
                close(&mut clm);
                hl += 1;
                assert_eq!(s[1], hl.to_string());
            }
            "CLM" => {
                close(&mut clm);
                lx = 0;
                clm = Some((s[2].parse().unwrap(), 0.0));
            }
            "LX" => {
                lx += 1;
                assert_eq!(s[1], lx.to_string());
            }
            "SV1" => clm.as_mut().unwrap().1 += s[2].parse::<f64>().unwrap(),
            "SE" => {
                close(&mut clm);
                assert_eq!(s[1], (i - st + 1).to_string());
            }
            _ => {}
        }
    }
}

#[test]
fn claim_check_fixes_are_made_in_the_file() {
    use payer_drift::check::Learned;
    use payer_drift::fix::{self, Edit, Op};
    let ds = demo_dataset(835);
    let rep = payer_drift::report::build(&ds, &Config::default());
    let learned = Learned::new(&ds, &rep);
    let day = NaiveDate::from_ymd_opt(2026, 12, 18).unwrap();
    let sample = payer_drift::synth::demo_claims_837(&ds);
    let res = learned.check(&[("demo-claims.837", &sample)], day);

    // The routine fixes alone: the two duplicates held back, the
    // correction of a rejected claim sent as new, the resend of a denied
    // claim made a replacement with the payer's claim number.
    let routine = fix::routine_edits(&res);
    let fixed = fix::apply("demo-claims.837", &sample, &routine["demo-claims.837"]).unwrap();
    assert_eq!(
        (fixed.held.len(), fixed.changes.len(), fixed.claims),
        (2, 5, 27)
    );
    assert_well_formed_837(&fixed.text);
    let after = learned.check(&[("demo-claims.837", &fixed.text)], day);
    let s = &after.summary;
    assert_eq!(
        (s.claims, s.fix, s.risk, s.review, s.clear),
        (27, 6, 1, 5, 15)
    );

    // Every suggested fix, the first of each finding's, with a prior
    // authorization number typed in.
    let edits: Vec<Edit> = res
        .claims
        .iter()
        .filter_map(|c| {
            let ops: Vec<Op> = c
                .findings
                .iter()
                .chain(c.lines.iter().flat_map(|l| &l.findings))
                .filter_map(|f| f.fixes.first())
                .flat_map(|o| o.ops.iter().cloned())
                .map(|op| match op {
                    Op::PriorAuth { .. } => Op::PriorAuth {
                        value: "AUTH-55821".into(),
                    },
                    op => op,
                })
                .collect();
            (!ops.is_empty()).then(|| Edit {
                claim: c.seq,
                id: c.id.clone(),
                ops,
            })
        })
        .collect();
    assert_eq!(edits.len(), 10);
    let fixed = fix::apply("demo-claims.837", &sample, &edits).unwrap();
    assert!(fixed.skipped.is_empty(), "{:?}", fixed.skipped);
    assert_eq!(
        fixed.held.len(),
        3,
        "the duplicates and the claim past its filing limit"
    );
    assert_well_formed_837(&fixed.text);
    let after = learned.check(&[("demo-claims.837", &fixed.text)], day);
    let s = &after.summary;
    assert_eq!(
        (s.claims, s.fix, s.risk, s.review, s.clear),
        (26, 0, 0, 5, 21),
        "nothing left to fix; the Meridian claim sent as new is worth a look"
    );
    // The prior authorization number is read back and credited.
    let cobalt = after.claims.iter().find(|c| c.id == "NS26-030210").unwrap();
    assert_eq!(cobalt.status, "clear");
    assert!(
        cobalt.lines[0]
            .findings
            .iter()
            .any(|f| f.key == "prior_auth_on_claim")
    );
    // Only what was fixed changed: every other segment is one of the
    // original's, as it was.
    for seg in fixed
        .text
        .split('~')
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let tag = seg.split('*').next().unwrap();
        if !matches!(tag, "CLM" | "SV1" | "REF" | "LX" | "HL" | "SE") {
            assert!(sample.contains(&format!("{seg}~")), "{seg}");
        }
    }

    // A claims CSV is fixed the same way.
    let csv = payer_drift::claims::to_csv(&payer_drift::claims::read(&sample).unwrap().claims);
    let res = learned.check(&[("claims.csv", &csv)], day);
    let routine = fix::routine_edits(&res);
    let fixed = fix::apply("claims.csv", &csv, &routine["claims.csv"]).unwrap();
    assert_eq!(fixed.format, "csv");
    let after = learned.check(&[("claims.csv", &fixed.text)], day);
    assert_eq!(after.summary.claims, res.summary.claims - fixed.held.len());
    assert!(after.summary.fix < res.summary.fix);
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
                ("CBLT2".to_string(), "recoded"),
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

        // Cobalt's downcodes, from the 835 alone: every line it reported as
        // paid under another code, compared with the code billed, and the
        // same amount claim matching finds.
        let r = pat("recoded");
        assert_eq!(r.codes, vec!["99214".to_string()]);
        assert_eq!(
            r.since
                .map(|d| d >= planted::cobalt_downcode() - chrono::Duration::days(60)),
            Some(true)
        );
        let reported = ds.lines.iter().filter(|l| l.billed_code.is_some()).count();
        assert_eq!(r.lines, reported, "seed {seed}");
        let rep = payer_drift::report::build(&ds, &Config::default());
        let mp = rep
            .matching
            .patterns
            .iter()
            .find(|p| p.kind == "recoded")
            .unwrap();
        // Matching sees only claims sent, not ones sent on paper.
        assert!(mp.lines <= r.lines);
        if mp.lines == r.lines {
            assert!((mp.amount - r.owed).abs() < 0.01, "seed {seed}");
        }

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

        // Nothing else: Tidewater and Northwind pay as agreed, and Cobalt
        // only recodes.
        assert_eq!(u.summary.lines, m.lines + a.lines + s.lines + r.lines);
        assert!(
            u.claims
                .iter()
                .all(|c| ["MRDN1", "AURHP", "SMMT7", "CBLT2"].contains(&c.payer_id.as_str()))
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
    assert_eq!(
        seen,
        vec![
            ("AURHP", "fee_cut"),
            ("CBLT2", "recoded"),
            ("SMMT7", "units")
        ]
    );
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

#[test]
fn claims_sent_are_matched_and_every_planted_problem_found_on_every_seed() {
    use std::collections::HashSet;
    for seed in [835, 1, 2] {
        let ds = demo_dataset(seed);
        let rep = payer_drift::report::build(&ds, &Config::default());
        let m = &rep.matching;
        assert!(m.ready, "seed {seed}");
        let as_of = m.as_of.unwrap();
        let kinds: HashSet<(&str, &str)> = m
            .patterns
            .iter()
            .map(|p| (p.kind, p.payer_id.as_str()))
            .collect();

        // The lost batch: every Aurora claim sent that day, and nothing else.
        let (lost_payer, lost_day) = planted::lost_batch();
        let batch: Vec<_> = m
            .patterns
            .iter()
            .filter(|p| p.kind == "lost_batch")
            .collect();
        assert_eq!(batch.len(), 1, "seed {seed}: {kinds:?}");
        let b = batch[0];
        assert_eq!(b.payer_id, lost_payer);
        assert_eq!(b.since, Some(lost_day));
        let sent_that_day = ds
            .sent
            .iter()
            .filter(|s| s.claim.payer_id == lost_payer && s.claim.submitted == Some(lost_day))
            .count();
        assert!(sent_that_day >= 3, "seed {seed}: {sent_that_day}");
        assert_eq!(b.claims, sent_that_day, "seed {seed}");
        // The clearinghouse passed it on; Aurora never acknowledged it.
        assert!(b.detail.contains("never acknowledged"), "{}", b.detail);
        for c in m
            .claims
            .iter()
            .filter(|c| c.pattern == Some(0) || c.batch == b.batch.clone().unwrap())
        {
            if c.payer_id == lost_payer && c.sent_on == Some(lost_day) {
                let a = c.ack.as_ref().unwrap();
                assert_eq!((a.stage, a.by_payer), ("received", false), "seed {seed}");
            }
        }

        // The batch the clearinghouse rejected: every claim sent that day,
        // with the 999's errors, and nothing on file with any payer.
        let acks = m.acks.as_ref().expect("the demo has acknowledgments");
        let day = planted::rejected_batch();
        let in_batch: HashSet<&str> = ds
            .sent
            .iter()
            .filter(|s| s.claim.submitted == Some(day))
            .map(|s| s.claim.id.as_str())
            .collect();
        assert!(in_batch.len() >= 20, "seed {seed}: {}", in_batch.len());
        let rb: Vec<_> = m
            .patterns
            .iter()
            .filter(|p| p.kind == "batch_rejected")
            .collect();
        assert_eq!(rb.len(), 1, "seed {seed}");
        assert_eq!(rb[0].since, Some(day));
        assert_eq!(rb[0].claims, in_batch.len());
        assert!(rb[0].detail.contains("NM108 and NM109"), "{}", rb[0].detail);
        let batch_rows: HashSet<&str> = m
            .claims
            .iter()
            .filter(|c| c.ack.as_ref().is_some_and(|a| a.stage == "batch_rejected"))
            .map(|c| {
                assert_eq!(c.status, "rejected");
                assert!(c.answered_on.is_none());
                c.id.as_str()
            })
            .collect();
        assert_eq!(batch_rows, in_batch, "seed {seed}");
        assert_eq!(acks.batch_rejected, in_batch.len());

        // Meridian's member ID rejections: those not sent again are listed,
        // with the reason; those sent again were answered as usual.
        let mut subs: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
        for s in &ds.sent {
            *subs.entry(s.claim.id.as_str()).or_default() += 1;
        }
        // Claims whose first submission Meridian rejected.
        let mut first_sent: std::collections::HashMap<&str, chrono::NaiveDate> =
            std::collections::HashMap::new();
        for s in ds.sent.iter().filter(|s| !s.claim.is_replacement()) {
            let d = first_sent
                .entry(s.claim.id.as_str())
                .or_insert(s.claim.submitted.unwrap());
            *d = (*d).min(s.claim.submitted.unwrap());
        }
        let rejected_ids: HashSet<&str> = ds
            .sent
            .iter()
            .filter(|s| {
                !s.claim.is_replacement()
                    && s.claim.submitted == first_sent.get(s.claim.id.as_str()).copied()
                    && planted::id_rejected(
                        &s.claim.payer_id,
                        &s.claim.id,
                        s.claim.submitted.unwrap(),
                    )
            })
            .map(|s| s.claim.id.as_str())
            .collect();
        let open: HashSet<&str> = rejected_ids
            .iter()
            .copied()
            .filter(|id| subs[id] == 1)
            .collect();
        let resent = rejected_ids.len() - open.len();
        assert!(resent >= 5, "seed {seed}: {resent}");
        assert_eq!(acks.resent, resent, "seed {seed}");
        let listed: HashSet<&str> = m
            .claims
            .iter()
            .filter(|c| {
                c.status == "rejected" && c.ack.as_ref().is_some_and(|a| a.stage == "rejected")
            })
            .map(|c| {
                let a = c.ack.as_ref().unwrap();
                assert_eq!(a.codes, [planted::MERIDIAN_ID_STATUS]);
                assert!(a.by_payer);
                assert_eq!(c.payer_id, "MRDN1");
                assert!(c.history.iter().any(|h| h.kind == "rejected"));
                c.id.as_str()
            })
            .collect();
        assert_eq!(listed, open, "seed {seed}");
        assert_eq!(acks.rejected, in_batch.len() + open.len());
        let rp: Vec<_> = m.patterns.iter().filter(|p| p.kind == "rejected").collect();
        assert_eq!(rp.len(), usize::from(!open.is_empty()), "seed {seed}");
        if let Some(p) = rp.first() {
            assert_eq!(p.payer_id, "MRDN1");
            assert_eq!(p.claims, open.len());
            assert!(p.title.contains("member ID"), "{}", p.title);
        }
        // Every claim was acknowledged, and only the planted ones rejected
        // the first time.
        assert_eq!(acks.unacknowledged, 0, "seed {seed}");
        assert!(m.claims.iter().all(|c| !c.issues.contains(&"no_ack")));
        assert_eq!(
            acks.claims - acks.accepted_first,
            rejected_ids.len() + in_batch.len(),
            "seed {seed}"
        );

        // Overdue claims are exactly the planted lost claims old enough to be
        // overdue.
        let after: std::collections::HashMap<&str, i64> = m
            .payers
            .iter()
            .map(|p| (p.payer_id.as_str(), p.overdue_after))
            .collect();
        let lost: HashSet<&str> = ds
            .sent
            .iter()
            .filter(|s| {
                let c = &s.claim;
                !c.is_replacement()
                    && planted::lost(&c.payer_id, &c.id, c.submitted.unwrap())
                    && (as_of - c.submitted.unwrap()).num_days() > after[c.payer_id.as_str()]
            })
            .map(|s| s.claim.id.as_str())
            .collect();
        let overdue: HashSet<&str> = m
            .claims
            .iter()
            .filter(|c| c.status == "overdue")
            .map(|c| c.id.as_str())
            .collect();
        assert_eq!(overdue, lost, "seed {seed}");
        assert_eq!(m.totals.overdue, lost.len());
        // The payers accepted every one of them, except Aurora's lost batch.
        for c in m.claims.iter().filter(|c| c.status == "overdue") {
            let a = c.ack.as_ref().unwrap();
            let in_lost_batch = c.payer_id == lost_payer && c.sent_on == Some(lost_day);
            assert_eq!(
                (a.stage, a.by_payer),
                if in_lost_batch {
                    ("received", false)
                } else {
                    ("accepted", true)
                },
                "seed {seed}: {}",
                c.id
            );
            if !in_lost_batch {
                assert!(!a.payer_claim_id.is_empty());
            }
        }
        assert!(
            m.patterns
                .iter()
                .filter(|p| matches!(p.kind, "lost_batch" | "no_response"))
                .map(|p| p.claims)
                .sum::<usize>()
                == lost.len()
        );

        // Lines left off: only Tidewater's, each the last line of a claim
        // answered since the change.
        let missing: Vec<_> = m
            .claims
            .iter()
            .filter(|c| c.issues.contains(&"missing_lines"))
            .collect();
        assert!(missing.len() >= 20, "seed {seed}: {}", missing.len());
        for c in &missing {
            assert_eq!(c.payer_id, "TDWMC", "seed {seed}: {}", c.id);
            let n = c.lines.len();
            let gone: Vec<usize> = (0..n).filter(|&k| c.lines[k].status == "missing").collect();
            assert_eq!(gone, vec![n - 1], "seed {seed}: {}", c.id);
            let answered = c.answered_on.unwrap();
            assert!(answered >= planted::tidewater_missing());
            assert!(planted::missing_line("TDWMC", &c.id, n, n - 1, answered));
        }

        // Paid under another code: Cobalt's 99214s as 99213, every one the
        // remittances report, on claims sent.
        let sent_ids: HashSet<&str> = ds.sent.iter().map(|s| s.claim.id.as_str()).collect();
        let reported = ds
            .lines
            .iter()
            .filter(|l| {
                l.billed_code.is_some()
                    && sent_ids.contains(ds.claims[l.claim as usize].pcn.as_str())
            })
            .count();
        let recoded: Vec<_> = m
            .claims
            .iter()
            .flat_map(|c| c.lines.iter().map(move |l| (c, l)))
            .filter(|(_, l)| l.paid_as.is_some())
            .collect();
        assert!(recoded.len() >= 10, "seed {seed}: {}", recoded.len());
        assert_eq!(recoded.len(), reported, "seed {seed}");
        for (c, l) in &recoded {
            assert_eq!(c.payer_id, "CBLT2");
            assert_eq!(
                (l.code.as_str(), l.paid_as.as_deref()),
                ("99214", Some("99213"))
            );
            assert!(l.reported);
            assert!(l.expected.unwrap() > l.allowed.unwrap());
        }
        let rp: Vec<_> = m.patterns.iter().filter(|p| p.kind == "recoded").collect();
        assert_eq!(rp.len(), 1);
        assert_eq!(rp[0].lines, recoded.len());
        assert!(rp[0].amount > 0.0);

        // Northwind's slowdown: claims past its old time but not overdue.
        let slowdown = rep
            .drifts
            .iter()
            .find(|d| d.payer_id == "NWHLT" && d.kind == "slowdown")
            .unwrap();
        let nw = m.payers.iter().find(|p| p.payer_id == "NWHLT").unwrap();
        let slowed = nw
            .slowed
            .as_ref()
            .expect("Northwind's slowdown is allowed for");
        assert_eq!(slowed.drift, slowdown.id);
        assert!(slowed.before_after < nw.overdue_after);
        for p in m.patterns.iter().filter(|p| p.kind == "slow") {
            assert_eq!(p.payer_id, "NWHLT");
            assert_eq!(p.drift.as_deref(), Some(slowdown.id.as_str()));
        }

        // Nothing else.
        for p in &m.patterns {
            match p.kind {
                "lost_batch" | "no_response" | "slow" | "batch_rejected" => {}
                "rejected" => assert_eq!(p.payer_id, "MRDN1"),
                "missing_lines" => assert_eq!(p.payer_id, "TDWMC"),
                "recoded" => assert_eq!(p.payer_id, "CBLT2"),
                k => panic!("seed {seed}: unexpected {k}: {}", p.title),
            }
        }

        // Paid claims with no claim on file are the ones sent on paper.
        assert!(m.unmatched.claims >= 10, "seed {seed}");
        assert!(m.unmatched.rows.iter().all(|r| planted::on_paper(&r.id)));

        // Every claim sent is answered, waiting, overdue or rejected.
        let t = &m.totals;
        assert_eq!(
            t.answered + t.waiting + t.overdue + acks.rejected,
            t.sent,
            "seed {seed}"
        );
        assert_eq!(t.paid + t.denied + t.partial, t.answered);
        assert_eq!(
            m.aging.iter().map(|a| a.claims).sum::<usize>(),
            t.waiting + t.overdue
        );
    }
}

#[test]
fn analytics_add_up_to_the_remittances() {
    let ds = demo_dataset(835);
    let rep = payer_drift::report::build(&ds, &Config::default());
    let a = &rep.analytics;
    assert!(a.ready);
    assert_eq!(a.payers.len(), ds.payers.len());
    let f = |name: &str| a.fields.iter().position(|x| *x == name).unwrap();
    let sum = |name: &str| -> f64 {
        a.cells
            .iter()
            .flat_map(|p| p.iter().map(|m| m[f(name)]))
            .sum()
    };
    let paid: f64 = ds.claims.iter().map(|c| c.paid).sum();
    assert!((sum("paid") - paid).abs() < 1.0);
    let readj = ds.readjudicated().iter().filter(|&&r| r).count();
    assert_eq!(sum("claims") as usize + readj, ds.claims.len());
    assert_eq!(sum("clean") + sum("denied_claims"), sum("claims"));
    assert_eq!(
        sum("days_n"),
        sum("claims"),
        "every demo claim has a date of service"
    );
    // Breakdowns add up to the totals.
    let denied_lines: f64 = a.causes.iter().map(|c| c[3]).sum();
    assert_eq!(denied_lines, sum("denied_lines"));
    let by_reason: f64 = a.reason_cells.iter().map(|c| c[4]).sum();
    assert!((by_reason - sum("denied")).abs() < 1.0);
    let code_lines: f64 = a.code_cells.iter().map(|c| c[3]).sum();
    assert_eq!(code_lines, sum("lines"));
    let in_buckets: u32 = a.days.iter().flatten().flatten().sum();
    assert_eq!(in_buckets as f64, sum("days_n"));
    // Payers by paid, most first; the planted auth denials show as such.
    let by_payer: Vec<f64> = a
        .cells
        .iter()
        .map(|p| p.iter().map(|m| m[f("paid")]).sum())
        .collect();
    assert!(by_payer.windows(2).all(|w| w[0] >= w[1]));
    let auth = a.categories.iter().position(|c| c.id == "auth").unwrap();
    let cobalt = a.payers.iter().position(|p| p.id == "CBLT2").unwrap();
    assert!(
        a.causes
            .iter()
            .any(|c| c[0] as usize == cobalt && c[2] as usize == auth && c[3] >= 5.0)
    );
    // Claims sent, by month sent, all with known payers.
    let sent = a.sent.as_ref().unwrap();
    assert!(sent.extra_payers.is_empty());
    let n: f64 = sent.cells.iter().flatten().map(|c| c[0]).sum();
    let voids = ds.sent.iter().filter(|s| s.claim.frequency == "8").count();
    assert_eq!(n as usize, ds.sent.len() - voids);
}
