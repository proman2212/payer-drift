//! Deterministic synthetic 835 generator for demos and tests.
//!
//! It simulates a fictional orthopedics and physical-therapy group paid by six
//! fictional payers over about 20 months, writes genuine X12 835 text (and the
//! 837s the practice sent), and plants known behavior changes on top of
//! realistic noise. Every payer name, identifier and patient here is invented.

use crate::era::parse_835;
use crate::model::{Dataset, Line};
use chrono::{Datelike, Duration, NaiveDate, Weekday};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;

/// (group, CARC, optional RARC) for a planted or background denial.
type DenialPick = (&'static str, &'static str, Option<&'static str>);

pub struct SynthFile {
    pub name: String,
    pub content: String,
}

struct PayerSpec {
    name: &'static str,
    id: &'static str,
    tax: &'static str,
    weight: f64,
    fee: f64,
    days: &'static [Weekday],
    biweekly_anchor: Option<NaiveDate>,
    lag: f64,
    method: &'static str,
    filing: &'static str,
    copay: f64,
    coins_share: f64,
    deductible: bool,
}

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).expect("valid date")
}

const START: (i32, u32, u32) = (2025, 4, 1);
const LAST_DOS: (i32, u32, u32) = (2026, 12, 11);
const LAST_REMIT: (i32, u32, u32) = (2026, 12, 18);

/// The planted behavior changes, documented so tests can assert on them.
pub mod planted {
    use super::d;
    use chrono::NaiveDate;
    /// Meridian Mutual starts bundling 97110 into 97140 (CO-97).
    pub fn meridian_co97() -> NaiveDate {
        d(2026, 3, 3)
    }
    /// Aurora Health Partners' fee schedule cut on 99214, by date of service.
    pub fn aurora_fee_cut() -> NaiveDate {
        d(2026, 7, 1)
    }
    /// Tidewater stops frequency denials (CO-151) on 97530.
    pub fn tidewater_fix() -> NaiveDate {
        d(2026, 7, 10)
    }
    /// Summit Shield front-end glitch: CO-16 on whole claims, then fixed.
    pub fn summit_glitch() -> (NaiveDate, NaiveDate) {
        (d(2026, 9, 22), d(2026, 10, 27))
    }
    /// Northwind Health payment slowdown begins for claims due after this date.
    pub fn northwind_slowdown() -> NaiveDate {
        d(2026, 10, 14)
    }
    /// Cobalt adds 73721 to its prior-authorization list (CO-197).
    pub fn cobalt_auth() -> NaiveDate {
        d(2026, 10, 7)
    }
    /// The practice's renewed contract with Meridian Mutual raises its
    /// therapy rates 5% for dates of service from this day. Meridian never
    /// loads it and keeps paying the old rates. This is planted in the demo
    /// contract only: the remittances don't change.
    pub fn meridian_renewal() -> NaiveDate {
        d(2026, 7, 1)
    }
    /// Codes the Meridian renewal raises.
    pub const MERIDIAN_RENEWAL_CODES: &[&str] = &["97110", "97112", "97140", "97161", "97530"];
    /// The renewal's increase.
    pub const MERIDIAN_RENEWAL_RAISE: f64 = 1.05;
    /// Summit Shield pays some multi-unit therapy lines for one unit less
    /// than billed, writing the rest off as contractual (CO-45), all through
    /// the data. One in this many eligible lines.
    pub const SUMMIT_SHORT_EVERY: u64 = 23;
    /// Whether Summit pays this line one unit short.
    pub fn summit_short(payer: &str, code: &str, units: f64, pcn: &str, line: usize) -> bool {
        payer == "SMMT7"
            && super::is_therapy(code)
            && units >= 2.0
            && super::mix(pcn, line as u64).is_multiple_of(SUMMIT_SHORT_EVERY)
    }
    /// Aurora Health Partners never answers the claims the practice sent it
    /// on this day, and answers every batch after it.
    pub fn lost_batch() -> (&'static str, NaiveDate) {
        ("AURHP", d(2026, 10, 13))
    }
    /// Besides that batch, about one claim in this many is never answered.
    pub const LOST_EVERY: u64 = 900;
    /// Whether a payer never answers this claim.
    pub fn lost(payer: &str, pcn: &str, sent: NaiveDate) -> bool {
        (payer, sent) == lost_batch() || super::mix(pcn, 0x1057).is_multiple_of(LOST_EVERY)
    }
    /// From this remittance date, Tidewater leaves the last line off some
    /// claims of two or more lines: no decision on it at all.
    pub fn tidewater_missing() -> NaiveDate {
        d(2026, 8, 3)
    }
    /// One in this many of those claims.
    pub const TIDEWATER_MISSING_EVERY: u64 = 8;
    pub fn missing_line(
        payer: &str,
        pcn: &str,
        lines: usize,
        line: usize,
        remit: NaiveDate,
    ) -> bool {
        payer == "TDWMC"
            && remit >= tidewater_missing()
            && lines >= 2
            && line == lines - 1
            && super::mix(pcn, 0x0FF).is_multiple_of(TIDEWATER_MISSING_EVERY)
    }
    /// From this remittance date, Cobalt pays some 99214 visits as 99213,
    /// saying so on the remittance (SVC06).
    pub fn cobalt_downcode() -> NaiveDate {
        d(2026, 8, 3)
    }
    /// One in this many of Cobalt's paid 99214 lines.
    pub const COBALT_DOWNCODE_EVERY: u64 = 3;
    pub fn downcoded(payer: &str, code: &str, pcn: &str, line: usize, remit: NaiveDate) -> bool {
        payer == "CBLT2"
            && code == "99214"
            && remit >= cobalt_downcode()
            && super::mix(pcn, 0xD0C0 + line as u64).is_multiple_of(COBALT_DOWNCODE_EVERY)
    }
    /// About one claim in this many was sent on paper: it is paid, but it
    /// isn't in the 837s.
    pub const PAPER_EVERY: u64 = 700;
    pub fn on_paper(pcn: &str) -> bool {
        super::mix(pcn, 0x9A9E).is_multiple_of(PAPER_EVERY)
    }
    /// The clearinghouse's 999 rejects the whole batch sent on this day: the
    /// billing system left the billing provider's NPI off it. Nobody sends
    /// it again, so none of its claims is ever answered.
    pub fn rejected_batch() -> NaiveDate {
        d(2026, 12, 11)
    }
    /// From this day Meridian Mutual rejects claims sent with a patient's
    /// old member ID (its 277CA: invalid subscriber member ID).
    pub fn meridian_new_ids() -> NaiveDate {
        d(2026, 11, 2)
    }
    /// One claim in this many to Meridian.
    pub const MERIDIAN_ID_EVERY: u64 = 18;
    /// The status Meridian rejects them with.
    pub const MERIDIAN_ID_STATUS: &str = "A7:164:IL";
    /// Whether Meridian rejects this claim. A claim the payer never answers,
    /// or sent in the rejected batch, isn't.
    pub fn id_rejected(payer: &str, pcn: &str, sent: NaiveDate) -> bool {
        payer == "MRDN1"
            && sent >= meridian_new_ids()
            && sent != rejected_batch()
            && !lost(payer, pcn, sent)
            && super::mix(pcn, 0x1D5).is_multiple_of(MERIDIAN_ID_EVERY)
    }
    /// A rejected claim that is paid later was corrected and sent again
    /// this many days after it was first sent. The others, rejected lately,
    /// haven't been sent again.
    pub const RESENT_AFTER: i64 = 2;
}

/// The practice's files: its remittances, one per payer and payment, every
/// claim it sent, in daily 837 batches in one file, and what came back for
/// them: the clearinghouse's 999s and 277CAs, and the payers' 277CAs.
pub struct Practice {
    pub remittances: Vec<SynthFile>,
    pub sent: SynthFile,
    pub acks: Vec<SynthFile>,
}

/// The file of claims sent in the demo practice.
pub const DEMO_SENT_FILE: &str = "northstar-claims-sent.837";
/// Its acknowledgment files.
pub const DEMO_999_FILE: &str = "northstar-999s.x12";
pub const DEMO_277CA_HOUSE_FILE: &str = "northstar-277ca-clearinghouse.x12";
pub const DEMO_277CA_PAYER_FILE: &str = "northstar-277ca-payers.x12";

/// A claim as the practice sent it.
#[derive(Clone)]
struct SentDraft {
    payer: usize,
    pcn: String,
    /// The payer's claim number, once it accepts the claim.
    payer_claim_id: String,
    freq: &'static str,
    original_ref: String,
    sent: NaiveDate,
    dos: NaiveDate,
    lines: Vec<(&'static str, Vec<&'static str>, f64)>,
    /// The status a payer rejects it with on its 277CA.
    reject: Option<&'static str>,
}

impl SentDraft {
    fn of(payer: usize, d: &ClaimDraft, sent: NaiveDate) -> SentDraft {
        SentDraft {
            payer,
            pcn: d.pcn.clone(),
            payer_claim_id: d.payer_claim_id.clone(),
            freq: "1",
            original_ref: String::new(),
            sent,
            dos: d.dos,
            lines: d
                .lines
                .iter()
                .map(|l| (l.code, l.mods.clone(), l.units))
                .collect(),
            reject: None,
        }
    }
}

/// A claim sent as an original: rejected by Meridian for an old member ID
/// when planted, and then, if the payer answers it, sent again corrected.
fn send_original(
    sent: &mut Vec<SentDraft>,
    spec: &PayerSpec,
    pi: usize,
    d: &ClaimDraft,
    on: NaiveDate,
    answered: bool,
) {
    let mut s = SentDraft::of(pi, d, on);
    if planted::id_rejected(spec.id, &d.pcn, on) {
        s.reject = Some(planted::MERIDIAN_ID_STATUS);
        if answered {
            let mut again = SentDraft::of(pi, d, on + Duration::days(planted::RESENT_AFTER));
            if again.sent == planted::rejected_batch() {
                again.sent += Duration::days(1);
            }
            sent.push(again);
        }
    }
    sent.push(s);
}

fn payers() -> Vec<PayerSpec> {
    use Weekday::*;
    vec![
        PayerSpec {
            name: "MERIDIAN MUTUAL",
            id: "MRDN1",
            tax: "1999990001",
            weight: 0.22,
            fee: 1.18,
            days: &[Tue],
            biweekly_anchor: None,
            lag: 14.0,
            method: "ACH",
            filing: "CI",
            copay: 30.0,
            coins_share: 0.55,
            deductible: true,
        },
        PayerSpec {
            name: "AURORA HEALTH PARTNERS",
            id: "AURHP",
            tax: "1999990002",
            weight: 0.20,
            fee: 1.25,
            days: &[Mon, Thu],
            biweekly_anchor: None,
            lag: 12.0,
            method: "ACH",
            filing: "CI",
            copay: 25.0,
            coins_share: 0.5,
            deductible: true,
        },
        PayerSpec {
            name: "NORTHWIND HEALTH",
            id: "NWHLT",
            tax: "1999990003",
            weight: 0.18,
            fee: 1.10,
            days: &[Wed],
            biweekly_anchor: None,
            lag: 16.0,
            method: "ACH",
            filing: "HM",
            copay: 35.0,
            coins_share: 0.4,
            deductible: true,
        },
        PayerSpec {
            name: "SUMMIT SHIELD",
            id: "SMMT7",
            tax: "1999990004",
            weight: 0.15,
            fee: 1.30,
            days: &[Tue, Fri],
            biweekly_anchor: None,
            lag: 18.0,
            method: "ACH",
            filing: "CI",
            copay: 40.0,
            coins_share: 0.6,
            deductible: true,
        },
        PayerSpec {
            name: "COBALT LIFE & HEALTH",
            id: "CBLT2",
            tax: "1999990005",
            weight: 0.14,
            fee: 1.15,
            days: &[Wed],
            biweekly_anchor: None,
            lag: 21.0,
            method: "CHK",
            filing: "CI",
            copay: 30.0,
            coins_share: 0.5,
            deductible: true,
        },
        PayerSpec {
            name: "TIDEWATER MEDICAID PLAN",
            id: "TDWMC",
            tax: "1999990006",
            weight: 0.14,
            fee: 0.78,
            days: &[Fri],
            biweekly_anchor: Some(d(2025, 4, 4)),
            lag: 28.0,
            method: "ACH",
            filing: "MC",
            copay: 0.0,
            coins_share: 0.0,
            deductible: false,
        },
    ]
}

/// A stable hash of a claim number and line, for choosing planted lines
/// without drawing from the random stream (FNV-1a).
fn mix(key: &str, salt: u64) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325 ^ salt.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    for b in key.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h ^ (h >> 29)
}

fn cents(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// What a demo payer allows per unit for a code on a date of service: its
/// fee schedule, exact to the cent, as real fee schedules are.
fn payer_rate(p: &PayerSpec, code: &str, dos: NaiveDate) -> f64 {
    let base = cents(fee(code).1 * p.fee);
    if p.id == "AURHP" && code == "99214" && dos >= planted::aurora_fee_cut() {
        cents(fee(code).1 * p.fee * 0.885)
    } else {
        base
    }
}

/// (billed per unit, reference allowed per unit)
fn fee(code: &str) -> (f64, f64) {
    match code {
        "99204" => (285.0, 167.0),
        "99213" => (165.0, 92.0),
        "99214" => (230.0, 131.0),
        "20610" => (175.0, 63.0),
        "J3301" => (12.0, 1.85),
        "73030" => (95.0, 36.0),
        "73562" => (110.0, 42.0),
        "73721" => (1150.0, 215.0),
        "97161" => (190.0, 104.0),
        "97110" => (62.0, 30.0),
        "97140" => (58.0, 28.0),
        "97112" => (66.0, 34.0),
        "97530" => (72.0, 37.0),
        _ => (100.0, 50.0),
    }
}

fn is_em(code: &str) -> bool {
    code.starts_with("992")
}

fn is_therapy(code: &str) -> bool {
    code.starts_with("971") || code.starts_with("975")
}

struct LineDraft {
    code: &'static str,
    mods: Vec<&'static str>,
    units: f64,
}

struct ClaimDraft {
    pcn: String,
    payer_claim_id: String,
    member: String,
    seq: usize,
    dos: NaiveDate,
    received: NaiveDate,
    lines: Vec<LineDraft>,
}

struct Rand(ChaCha8Rng);

impl Rand {
    fn u(&mut self) -> f64 {
        self.0.random::<f64>()
    }
    fn chance(&mut self, p: f64) -> bool {
        self.u() < p
    }
    fn normal(&mut self) -> f64 {
        let u1 = self.u().max(1e-12);
        let u2 = self.u();
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }
    fn range(&mut self, lo: i64, hi: i64) -> i64 {
        self.0.random_range(lo..=hi)
    }
    fn pick<'a, T>(&mut self, xs: &'a [T]) -> &'a T {
        &xs[self.0.random_range(0..xs.len())]
    }
}

fn next_remit(p: &PayerSpec, from: NaiveDate) -> NaiveDate {
    let mut day = from;
    loop {
        let ok = match p.biweekly_anchor {
            Some(a) => (day - a).num_days().rem_euclid(14) == 0,
            None => p.days.contains(&day.weekday()),
        };
        if ok {
            return day;
        }
        day += Duration::days(1);
    }
}

fn encounter(r: &mut Rand) -> Vec<LineDraft> {
    let l = |code, mods: Vec<&'static str>, units| LineDraft { code, mods, units };
    let x = r.u();
    let mut out = Vec::new();
    if x < 0.44 {
        // Physical-therapy follow-up visit.
        let mut m110 = vec!["GP"];
        if r.chance(0.07) {
            m110.push("59");
        }
        out.push(l("97110", m110, r.range(2, 3) as f64));
        if r.chance(0.85) {
            out.push(l("97140", vec!["GP"], r.range(1, 2) as f64));
        }
        if r.chance(0.3) {
            out.push(l("97112", vec!["GP"], 1.0));
        }
        if r.chance(0.4) {
            out.push(l("97530", vec!["GP"], r.range(1, 2) as f64));
        }
    } else if x < 0.50 {
        out.push(l("97161", vec!["GP"], 1.0));
        if r.chance(0.7) {
            out.push(l("97110", vec!["GP"], r.range(1, 2) as f64));
        }
    } else if x < 0.80 {
        let em = if r.chance(0.55) { "99213" } else { "99214" };
        let inj = r.chance(0.18);
        out.push(l(em, if inj { vec!["25"] } else { vec![] }, 1.0));
        if inj {
            out.push(l("20610", vec![*r.pick(&["RT", "LT"])], 1.0));
            out.push(l("J3301", vec![], 4.0));
        }
        if r.chance(0.15) {
            out.push(l(*r.pick(&["73030", "73562"]), vec![], 1.0));
        }
    } else if x < 0.88 {
        out.push(l("99204", vec![], 1.0));
        if r.chance(0.5) {
            out.push(l(*r.pick(&["73030", "73562"]), vec![], 1.0));
        }
    } else {
        out.push(l("73721", vec![*r.pick(&["RT", "LT"])], 1.0));
    }
    out
}

fn amt(v: f64) -> String {
    let s = format!("{v:.2}");
    s.strip_suffix(".00").map(str::to_string).unwrap_or(s)
}

fn deductible_chance(dos: NaiveDate) -> f64 {
    match dos.month() {
        1 => 0.45,
        2 => 0.35,
        3 => 0.25,
        4 => 0.15,
        _ => 0.07,
    }
}

/// A denied service line, kept so the practice can work it later.
struct DeniedLine {
    code: &'static str,
    mods: Vec<&'static str>,
    units: f64,
    charge: f64,
    denial: DenialPick,
}

/// A claim after adjudication, ready to be written.
struct Adjudicated {
    draft: ClaimDraft,
    status: u8,
    charge: f64,
    paid: f64,
    pr: f64,
    svc: Vec<String>,
    denied: Vec<DeniedLine>,
}

pub fn generate(seed: u64) -> Vec<SynthFile> {
    practice(seed).remittances
}

pub fn practice(seed: u64) -> Practice {
    let mut r = Rand(ChaCha8Rng::seed_from_u64(seed));
    // Steady payer rules and the billing slips they catch draw from their own
    // stream, so the main stream (and every planted change) is untouched.
    let mut rr = Rand(ChaCha8Rng::seed_from_u64(seed ^ 0x0007_A11E_5EED));
    let specs = payers();
    let start = d(START.0, START.1, START.2);
    let last_dos = d(LAST_DOS.0, LAST_DOS.1, LAST_DOS.2);
    let last_remit = d(LAST_REMIT.0, LAST_REMIT.1, LAST_REMIT.2);
    let total_w: f64 = specs.iter().map(|p| p.weight).sum();

    // remit date → payer index → claims
    let mut book: BTreeMap<(usize, NaiveDate), Vec<Adjudicated>> = BTreeMap::new();
    let mut sent: Vec<SentDraft> = Vec::new();
    let mut seq = 0usize;
    let mut day = start;
    while day <= last_dos {
        if matches!(day.weekday(), Weekday::Sat | Weekday::Sun) {
            day += Duration::days(1);
            continue;
        }
        let n = (48.0 + 6.0 * r.normal()).round().max(24.0) as usize;
        for _ in 0..n {
            seq += 1;
            // Pick payer.
            let mut x = r.u() * total_w;
            let mut pi = 0;
            for (i, p) in specs.iter().enumerate() {
                if x < p.weight {
                    pi = i;
                    break;
                }
                x -= p.weight;
            }
            let p = &specs[pi];
            let lines = encounter(&mut r);
            let draft = ClaimDraft {
                pcn: format!("NS{}-{:06}", day.format("%y"), seq),
                payer_claim_id: format!(
                    "{}{}{:07}",
                    &p.id[..2],
                    day.format("%y%j"),
                    r.range(0, 9_999_999)
                ),
                member: format!("ZZ{:08}", r.range(0, 99_999_999)),
                seq,
                dos: day,
                received: day + Duration::days(r.range(1, 4)),
                lines,
            };
            // Payment timing.
            // Prompt-pay rules: never much past 1.75 times the usual lag.
            let lag = (p.lag * (0.28 * r.normal()).exp())
                .clamp(6.0, p.lag * 1.75)
                .round() as i64;
            let mut remit = next_remit(p, day + Duration::days(lag));
            if p.id == "NWHLT" && remit >= planted::northwind_slowdown() {
                remit = next_remit(p, remit + Duration::days(r.range(10, 26)));
            }
            // Sent the day before the payer received it.
            let sent_on = draft.received - Duration::days(1);
            if remit > last_remit {
                // Not answered yet.
                send_original(&mut sent, p, pi, &draft, sent_on, false);
                continue;
            }
            // Adjudicated even when it is never answered, so the random
            // stream (and every other claim) stays the same. A claim in the
            // batch the clearinghouse rejected never reaches the payer.
            let adj = adjudicate(&mut r, &mut rr, p, draft, remit);
            let lost = planted::lost(p.id, &adj.draft.pcn, sent_on)
                || sent_on == planted::rejected_batch();
            if lost || !planted::on_paper(&adj.draft.pcn) {
                send_original(&mut sent, p, pi, &adj.draft, sent_on, !lost);
            }
            if lost {
                continue;
            }
            book.entry((pi, remit)).or_default().push(adj);
        }
        day += Duration::days(1);
    }

    work_denials(seed, &specs, &mut book, &mut sent, last_remit);

    let (sent, acks) = write_sent(&specs, sent, last_remit);
    let mut files = Vec::new();
    let mut ctrl = 100_000u32;
    for ((pi, remit), claims) in book {
        ctrl += 1;
        let p = &specs[pi];
        let content = write_835(p, remit, ctrl, &claims);
        files.push(SynthFile {
            name: format!("{}_{}_{}.835", p.id, remit.format("%Y%m%d"), ctrl),
            content,
        });
    }
    Practice {
        remittances: files,
        sent: SynthFile {
            name: DEMO_SENT_FILE.into(),
            content: sent,
        },
        acks,
    }
}

/// Every claim sent, as one 837P batch per day, in one file; and what came
/// back for each batch: the clearinghouse's 999 and 277CA the same day, and
/// each payer's 277CA the day after.
fn write_sent(
    specs: &[PayerSpec],
    mut sent: Vec<SentDraft>,
    last_remit: NaiveDate,
) -> (String, Vec<SynthFile>) {
    sent.sort_by(|a, b| a.sent.cmp(&b.sent).then(a.pcn.cmp(&b.pcn)));
    let mut out = String::new();
    let (mut a999, mut house, mut payer) = (String::new(), String::new(), String::new());
    let mut i = 0;
    let mut ctrl = 300_000u32;
    let mut ack_ctrl = 900_000u32;
    while i < sent.len() {
        let day = sent[i].sent;
        let mut claims = Vec::new();
        let mut drafts = Vec::new();
        while i < sent.len() && sent[i].sent == day {
            let c = &sent[i];
            let p = &specs[c.payer];
            claims.push(crate::claims::ClaimIn {
                id: c.pcn.clone(),
                payer_name: p.name.to_string(),
                payer_id: p.id.to_string(),
                frequency: c.freq.to_string(),
                original_ref: c.original_ref.clone(),
                lines: c
                    .lines
                    .iter()
                    .map(|(code, mods, units)| crate::claims::LineIn {
                        code: code.to_string(),
                        mods: mods.iter().map(|m| m.to_string()).collect(),
                        units: *units,
                        billed: (fee(code).0 * units * 100.0).round() / 100.0,
                        dos: Some(c.dos),
                        ..Default::default()
                    })
                    .collect(),
                ..Default::default()
            });
            drafts.push(c);
            i += 1;
        }
        ctrl += 1;
        let mut text = crate::claims::to_837(&claims, "NORTHSTAR ORTHOPEDICS AND PT", day, ctrl);
        let rejected = day == planted::rejected_batch();
        if rejected {
            // The billing provider went out without its NPI.
            text = text.replace("*****XX*1999999984~", "~");
        }
        out.push_str(&text);
        if day > last_remit {
            continue;
        }
        ack_ctrl += 1;
        a999.push_str(&write_999(day, ack_ctrl, ctrl, rejected));
        if rejected {
            continue;
        }
        // The clearinghouse passes every claim on to its payer.
        let rows: Vec<AckRow> = drafts
            .iter()
            .zip(&claims)
            .enumerate()
            .map(|(n, (d, c))| AckRow {
                pcn: &d.pcn,
                dos: d.dos,
                billed: c.billed(),
                status: "A0:16:PR",
                payer_claim_id: "",
                trace: format!("DCH{}{:05}", day.format("%y%m%d"), n + 1),
            })
            .collect();
        ack_ctrl += 1;
        house.push_str(&write_277ca(
            ("AY", "DEMO CLEARINGHOUSE", "46", "DEMOCH"),
            day,
            ack_ctrl,
            ctrl,
            &rows,
        ));
        // Each payer accepts or rejects them the next day, except Aurora,
        // which never acknowledges the batch it loses.
        let on = day + Duration::days(1);
        if on > last_remit {
            continue;
        }
        for (pi, spec) in specs.iter().enumerate() {
            if (spec.id, day) == planted::lost_batch() {
                continue;
            }
            let rows: Vec<AckRow> = drafts
                .iter()
                .zip(&claims)
                .filter(|(d, _)| d.payer == pi)
                .map(|(d, c)| AckRow {
                    pcn: &d.pcn,
                    dos: d.dos,
                    billed: c.billed(),
                    status: d.reject.unwrap_or("A2:20"),
                    payer_claim_id: if d.reject.is_some() {
                        ""
                    } else {
                        &d.payer_claim_id
                    },
                    trace: String::new(),
                })
                .collect();
            if rows.is_empty() {
                continue;
            }
            ack_ctrl += 1;
            payer.push_str(&write_277ca(
                ("PR", &spec.name.to_uppercase(), "PI", spec.id),
                on,
                ack_ctrl,
                ctrl,
                &rows,
            ));
        }
    }
    let acks = vec![
        SynthFile {
            name: DEMO_999_FILE.into(),
            content: a999,
        },
        SynthFile {
            name: DEMO_277CA_HOUSE_FILE.into(),
            content: house,
        },
        SynthFile {
            name: DEMO_277CA_PAYER_FILE.into(),
            content: payer,
        },
    ];
    (out, acks)
}

/// One claim on a 277CA.
struct AckRow<'a> {
    pcn: &'a str,
    dos: NaiveDate,
    billed: f64,
    /// STC01: category, status and entity.
    status: &'a str,
    payer_claim_id: &'a str,
    trace: String,
}

fn envelope(
    sender: &str,
    kind: &str,
    version: &str,
    day: NaiveDate,
    ctrl: u32,
    body: &[String],
) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "ISA*00*          *00*          *ZZ*{sender:<15}*ZZ*{:<15}*{}*1000*^*00501*{ctrl:09}*0*P*:~",
        "NORTHSTARORTHO",
        day.format("%y%m%d")
    );
    let _ = writeln!(
        out,
        "GS*{kind}*{sender}*NORTHSTARORTHO*{}*1000*{ctrl}*X*{version}~",
        day.format("%Y%m%d")
    );
    let st = if kind == "FA" { "999" } else { "277" };
    let _ = writeln!(out, "ST*{st}*0001*{version}~");
    for s in body {
        let _ = writeln!(out, "{s}~");
    }
    let _ = writeln!(out, "SE*{}*0001~", body.len() + 2);
    let _ = writeln!(out, "GE*1*{ctrl}~");
    let _ = writeln!(out, "IEA*1*{ctrl:09}~");
    out
}

/// The clearinghouse's 999 for the 837 with group control number `group`.
fn write_999(day: NaiveDate, ctrl: u32, group: u32, rejected: bool) -> String {
    let mut body = vec![
        format!("AK1*HC*{group}*005010X222A1"),
        "AK2*837*0001*005010X222A1".to_string(),
    ];
    if rejected {
        // NM1*85 is the seventh segment of the 837: its NPI (NM109) and
        // qualifier (NM108) are missing.
        body.push("IK3*NM1*7*2010AA*8".into());
        body.push("IK4*8*66*1".into());
        body.push("IK4*9*67*1".into());
        body.push("IK5*R*5".into());
        body.push("AK9*R*1*1*0".into());
    } else {
        body.push("IK5*A".into());
        body.push("AK9*A*1*1*1".into());
    }
    envelope("DEMOCH", "FA", "005010X231A1", day, ctrl, &body)
}

/// A 277CA from `source` (entity, name, ID qualifier, ID) for the claims of
/// the 837 with control number `batch`.
fn write_277ca(
    source: (&str, &str, &str, &str),
    day: NaiveDate,
    ctrl: u32,
    batch: u32,
    rows: &[AckRow],
) -> String {
    let d8 = day.format("%Y%m%d");
    let total: f64 = rows.iter().map(|r| r.billed).sum();
    let ok: Vec<&AckRow> = rows
        .iter()
        .filter(|r| !r.status.starts_with("A7"))
        .collect();
    let mut body = vec![
        format!("BHT*0085*08*{ctrl}*{d8}*1000*TH"),
        "HL*1**20*1".to_string(),
        format!(
            "NM1*{}*2*{}*****{}*{}",
            source.0, source.1, source.2, source.3
        ),
        format!("TRN*1*{ctrl}"),
        format!("DTP*050*D8*{d8}"),
        format!("DTP*009*D8*{d8}"),
        "HL*2*1*21*1".to_string(),
        "NM1*41*2*NORTHSTAR ORTHOPEDICS AND PT*****46*NSOPT".to_string(),
        format!("TRN*2*{batch:09}"),
        format!("STC*A1:19:PR*{d8}*WQ*{}", amount(total)),
        format!("QTY*90*{}", ok.len()),
    ];
    if ok.len() < rows.len() {
        body.push(format!("QTY*AA*{}", rows.len() - ok.len()));
    }
    body.push("HL*3*2*19*1".to_string());
    body.push("NM1*85*2*NORTHSTAR ORTHOPEDICS AND PT*****XX*1999999984".to_string());
    body.push("TRN*1*0".to_string());
    for (n, r) in rows.iter().enumerate() {
        let action = if r.status.starts_with("A7") {
            "U"
        } else {
            "WQ"
        };
        body.push(format!("HL*{}*3*PT", n + 4));
        body.push("NM1*QC*1*PATIENT*DEMO".to_string());
        body.push(format!("TRN*2*{}", r.pcn));
        body.push(format!(
            "STC*{}*{d8}*{action}*{}",
            r.status,
            amount(r.billed)
        ));
        if !r.payer_claim_id.is_empty() {
            body.push(format!("REF*1K*{}", r.payer_claim_id));
        }
        if !r.trace.is_empty() {
            body.push(format!("REF*D9*{}", r.trace));
        }
        body.push(format!("DTP*472*D8*{}", r.dos.format("%Y%m%d")));
    }
    envelope(source.3, "HN", "005010X214", day, ctrl, &body)
}

fn amount(v: f64) -> String {
    let s = format!("{v:.2}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    s.to_string()
}

fn adjudicate(
    r: &mut Rand,
    rr: &mut Rand,
    p: &PayerSpec,
    mut draft: ClaimDraft,
    remit: NaiveDate,
) -> Adjudicated {
    // Billing slips any practice makes now and then: a fourth unit of
    // exercise, or the E/M billed with an injection but without modifier 25.
    let has_20610 = draft.lines.iter().any(|l| l.code == "20610");
    for line in draft.lines.iter_mut() {
        let slip = rr.u();
        if line.code == "97110" && line.units == 3.0 && slip < 0.12 {
            line.units = 4.0;
        }
        if has_20610 && is_em(line.code) && slip < 0.25 {
            line.mods.retain(|m| *m != "25");
        }
    }
    let has_97140 = draft.lines.iter().any(|l| l.code == "97140");
    let (sg0, sg1) = planted::summit_glitch();
    let claim_glitch = p.id == "SMMT7" && remit >= sg0 && remit < sg1 && r.chance(0.21);
    let deductible_hit = p.deductible && r.chance(deductible_chance(draft.dos));
    let mut deductible_left = if deductible_hit {
        r.range(60, 400) as f64
    } else {
        0.0
    };
    let coins = r.chance(p.coins_share);
    let mut copay_used = false;

    let mut svc = Vec::new();
    let mut denied = Vec::new();
    let (mut charge_t, mut paid_t, mut pr_t) = (0.0, 0.0, 0.0);
    let mut denied_all = true;
    let n_lines = draft.lines.len();
    for (ln, line) in draft.lines.iter().enumerate() {
        let before = (paid_t, pr_t, denied.len(), denied_all);
        let (bill_u, ref_u) = fee(line.code);
        let charge = (bill_u * line.units * 100.0).round() / 100.0;
        let _ = ref_u;
        // Drawn and unused, so the random stream matches earlier versions
        // of the demo (its denials, dates and claims stay the same).
        let _ = r.normal();
        let short = planted::summit_short(p.id, line.code, line.units, &draft.pcn, ln);
        let paid_units = if short { line.units - 1.0 } else { line.units };
        let allowed = cents(payer_rate(p, line.code, draft.dos) * paid_units).min(charge);

        // Denial decision: at most one reason per line.
        let mut denial: Option<(&str, &str, Option<&str>)> = None;
        let code = line.code;
        if claim_glitch {
            denial = Some(("CO", "16", Some("MA130")));
        } else if p.id == "MRDN1" && code == "97110" && remit >= planted::meridian_co97() {
            let distinct = line.mods.contains(&"59");
            let pr = if has_97140 && !distinct { 0.44 } else { 0.03 };
            if r.chance(pr) {
                denial = Some(("CO", "97", Some("M15")));
            }
        } else if p.id == "CBLT2" && code == "73721" && remit >= planted::cobalt_auth() {
            if r.chance(0.7) {
                denial = Some(("CO", "197", Some("M62")));
            }
        } else if p.id == "TDWMC" && code == "97530" {
            let pr = if remit >= planted::tidewater_fix() {
                0.01
            } else {
                0.26
            };
            if r.chance(pr) {
                denial = Some(("CO", "151", Some("N362")));
            }
        }
        if denial.is_none() {
            let x = r.u();
            let therapy = is_therapy(code);
            let mut acc = 0.0;
            let table: [(f64, DenialPick); 9] = [
                (
                    0.010,
                    ("CO", "16", Some(if r.chance(0.5) { "N290" } else { "M51" })),
                ),
                (0.005, ("CO", "18", None)),
                (0.002, ("CO", "29", None)),
                (
                    if therapy { 0.012 } else { 0.005 },
                    ("CO", "50", Some("N115")),
                ),
                (
                    if code == "97140" || code == "97530" || code == "97110" {
                        0.012
                    } else {
                        0.0
                    },
                    ("CO", "97", Some("M15")),
                ),
                (
                    if code == "73721" && (p.id == "AURHP" || p.id == "NWHLT") {
                        0.03
                    } else {
                        0.0
                    },
                    ("CO", "197", Some("M62")),
                ),
                (if therapy { 0.004 } else { 0.0 }, ("CO", "119", None)),
                (0.003, ("CO", "236", None)),
                (0.003, ("PR", "204", None)),
            ];
            for (pr, reason) in table {
                acc += pr;
                if x < acc {
                    denial = Some(reason);
                    break;
                }
            }
        }
        // Steady payer rules, in force for the whole history: Northwind caps
        // 97110 at three units, Aurora bundles an E/M into a same-day
        // injection unless it carries modifier 25, and Tidewater does not
        // cover triamcinolone.
        let rule = rr.u();
        if denial.is_none() {
            if p.id == "NWHLT" && code == "97110" && line.units >= 4.0 && rule < 0.9 {
                denial = Some(("CO", "151", Some("N362")));
            } else if p.id == "AURHP"
                && is_em(code)
                && has_20610
                && !line.mods.contains(&"25")
                && rule < 0.9
            {
                denial = Some(("CO", "97", Some("N20")));
            } else if p.id == "TDWMC" && code == "J3301" && rule < 0.85 {
                denial = Some(("CO", "96", Some("N130")));
            }
        }

        let mut s = String::new();
        let mods = if line.mods.is_empty() {
            String::new()
        } else {
            format!(":{}", line.mods.join(":"))
        };
        let units = if line.units != 1.0 {
            amt(line.units)
        } else {
            String::new()
        };
        let dos = draft.dos.format("%Y%m%d");
        charge_t += charge;
        if let Some((g, reason, rarc)) = denial {
            denied.push(DeniedLine {
                code,
                mods: line.mods.clone(),
                units: line.units,
                charge,
                denial: (g, reason, rarc),
            });
            let _ = write!(
                s,
                "SVC*HC:{code}{mods}*{}*0**{units}~\nDTM*472*{dos}~\nCAS*{g}*{reason}*{}~\nREF*6R*{}~\n",
                amt(charge),
                amt(charge),
                ln + 1
            );
            if g == "PR" {
                pr_t += charge;
            }
            if let Some(rc) = rarc {
                let _ = writeln!(s, "LQ*HE*{rc}~");
            }
        } else {
            denied_all = false;
            // Paid as a lower code: allowed at its rate, with the code billed
            // reported in SVC06.
            let downcoded = planted::downcoded(p.id, code, &draft.pcn, ln, remit);
            let paid_code = if downcoded { "99213" } else { code };
            let allowed = if downcoded {
                cents(payer_rate(p, paid_code, draft.dos) * paid_units).min(charge)
            } else {
                allowed
            };
            let billed_as = if downcoded {
                format!("*HC:{code}{mods}")
            } else {
                String::new()
            };
            let mut pr = Vec::new();
            let mut remaining = allowed;
            if is_em(code) && p.copay > 0.0 && !copay_used {
                let c = p.copay.min(remaining);
                copay_used = true;
                remaining -= c;
                pr.push(("3", c));
            }
            if deductible_left > 0.0 && remaining > 0.0 {
                let c = deductible_left.min(remaining);
                deductible_left -= c;
                remaining -= c;
                pr.push(("1", (c * 100.0).round() / 100.0));
            }
            if coins && !is_em(code) && remaining > 0.0 {
                let c = (remaining * 0.2 * 100.0).round() / 100.0;
                pr.push(("2", c));
            }
            let pr_sum: f64 = pr.iter().map(|x| x.1).sum();
            let paid = ((allowed - pr_sum) * 100.0).round() / 100.0;
            paid_t += paid;
            pr_t += pr_sum;
            let co45 = ((charge - allowed) * 100.0).round() / 100.0;
            let _ = write!(
                s,
                "SVC*HC:{paid_code}{mods}*{}*{}**{units}{billed_as}~\nDTM*472*{dos}~\n",
                amt(charge),
                amt(paid)
            );
            if co45 > 0.0 {
                let _ = writeln!(s, "CAS*CO*45*{}~", amt(co45));
            }
            if !pr.is_empty() {
                let triples: Vec<String> = pr
                    .iter()
                    .map(|(c, v)| format!("{c}*{}*", amt(*v)))
                    .collect();
                let joined = triples.join("*");
                let _ = writeln!(s, "CAS*PR*{}~", joined.trim_end_matches('*'));
            }
            let _ = write!(s, "REF*6R*{}~\nAMT*B6*{}~\n", ln + 1, amt(allowed));
        }
        if planted::missing_line(p.id, &draft.pcn, n_lines, ln, remit) {
            // Left off the remittance: its charge stays in the claim's total,
            // but nothing on it was decided.
            (paid_t, pr_t) = (before.0, before.1);
            denied.truncate(before.2);
            denied_all = before.3;
            continue;
        }
        svc.push(s);
    }
    Adjudicated {
        status: if denied_all { 4 } else { 1 },
        draft,
        charge: charge_t,
        paid: paid_t,
        pr: pr_t,
        svc,
        denied,
    }
}

/// The practice works part of its denials: corrected claims and appeals that
/// the payer decides again on a later remittance, paid or upheld. Recent
/// denials are still pending. A separate random stream keeps the original
/// claims, and so the planted changes, exactly as they were.
fn work_denials(
    seed: u64,
    specs: &[PayerSpec],
    book: &mut BTreeMap<(usize, NaiveDate), Vec<Adjudicated>>,
    sent: &mut Vec<SentDraft>,
    last_remit: NaiveDate,
) {
    let mut r = Rand(ChaCha8Rng::seed_from_u64(seed ^ 0x5EED_0FA9_9EA1));
    let mut later = Vec::new();
    for (&(pi, remit), claims) in book.iter() {
        let p = &specs[pi];
        for c in claims.iter().filter(|c| !c.denied.is_empty()) {
            // (chance it is worked, chance the payer pays it, days to a decision)
            let (work, win, lo, hi) = match c.denied[0].denial.1 {
                "16" => (0.8, 0.92, 12, 35),
                "97" | "236" => (0.5, 0.7, 18, 50),
                "197" => (0.45, 0.55, 25, 70),
                "151" | "50" => (0.45, 0.5, 30, 80),
                "29" => (0.3, 0.25, 30, 70),
                "119" => (0.12, 0.3, 30, 60),
                // Duplicates were already paid; PR-204 is billed to the patient.
                _ => (0.0, 0.0, 0, 0),
            };
            if !r.chance(work) {
                continue;
            }
            let won = r.chance(win);
            let when = next_remit(p, remit + Duration::days(r.range(lo, hi)));
            let received = remit + Duration::days(r.range(3, 10));
            // The corrected claim: every line, the denied ones corrected. A
            // claim sent on paper is corrected on paper, and one not sent
            // yet by the last remittance isn't on file. None goes in the
            // batch the clearinghouse rejected.
            let mut fixed_on = received - Duration::days(1);
            if fixed_on == planted::rejected_batch() {
                fixed_on += Duration::days(1);
            }
            if !planted::on_paper(&c.draft.pcn) && fixed_on <= last_remit {
                let mut fixed = SentDraft::of(pi, &c.draft, fixed_on);
                fixed.freq = "7";
                fixed.original_ref = c.draft.payer_claim_id.clone();
                let mut used = vec![false; c.denied.len()];
                for l in fixed.lines.iter_mut() {
                    if let Some(k) = (0..c.denied.len())
                        .find(|&k| !used[k] && c.denied[k].code == l.0 && c.denied[k].units == l.2)
                    {
                        used[k] = true;
                        l.1 = corrected(&c.denied[k], won);
                    }
                }
                sent.push(fixed);
            }
            if when > last_remit {
                continue;
            }
            let mut svc = Vec::new();
            let (mut charge_t, mut paid_t) = (0.0, 0.0);
            let dos = c.draft.dos.format("%Y%m%d");
            for (ln, d) in c.denied.iter().enumerate() {
                charge_t += d.charge;
                let mods = corrected(d, won);
                let mods = if mods.is_empty() {
                    String::new()
                } else {
                    format!(":{}", mods.join(":"))
                };
                let units = if d.units != 1.0 {
                    amt(d.units)
                } else {
                    String::new()
                };
                let code = d.code;
                let mut s = String::new();
                if won {
                    let _ = r.normal();
                    let allowed = cents(payer_rate(p, code, c.draft.dos) * d.units).min(d.charge);
                    paid_t += allowed;
                    let co45 = ((d.charge - allowed) * 100.0).round() / 100.0;
                    let _ = write!(
                        s,
                        "SVC*HC:{code}{mods}*{}*{}**{units}~\nDTM*472*{dos}~\n",
                        amt(d.charge),
                        amt(allowed)
                    );
                    if co45 > 0.0 {
                        let _ = writeln!(s, "CAS*CO*45*{}~", amt(co45));
                    }
                    let _ = write!(s, "REF*6R*{}~\nAMT*B6*{}~\n", ln + 1, amt(allowed));
                } else {
                    let (g, reason, rarc) = d.denial;
                    let _ = write!(
                        s,
                        "SVC*HC:{code}{mods}*{}*0**{units}~\nDTM*472*{dos}~\nCAS*{g}*{reason}*{}~\nREF*6R*{}~\n",
                        amt(d.charge),
                        amt(d.charge),
                        ln + 1
                    );
                    if let Some(rc) = rarc {
                        let _ = writeln!(s, "LQ*HE*{rc}~");
                    }
                }
                svc.push(s);
            }
            let draft = ClaimDraft {
                pcn: c.draft.pcn.clone(),
                payer_claim_id: format!(
                    "{}{}{:07}",
                    &p.id[..2],
                    when.format("%y%j"),
                    r.range(0, 9_999_999)
                ),
                member: c.draft.member.clone(),
                seq: c.draft.seq,
                dos: c.draft.dos,
                received,
                lines: Vec::new(),
            };
            later.push((
                (pi, when),
                Adjudicated {
                    draft,
                    status: if won { 1 } else { 4 },
                    charge: charge_t,
                    paid: paid_t,
                    pr: 0.0,
                    svc,
                    denied: Vec::new(),
                },
            ));
        }
    }
    for (k, a) in later {
        book.entry(k).or_default().push(a);
    }
}

/// A denied line's modifiers on the corrected claim: the one that gets it
/// paid, when it is paid.
fn corrected(d: &DeniedLine, won: bool) -> Vec<&'static str> {
    let mut mods = d.mods.clone();
    if won && d.denial.1 == "97" && is_em(d.code) && !mods.contains(&"25") {
        // Corrected: a separately identifiable visit.
        mods.push("25");
    } else if won && d.denial.1 == "97" && !mods.contains(&"59") {
        // Corrected with the distinct-service modifier.
        mods.push("59");
    }
    mods
}

fn write_835(p: &PayerSpec, remit: NaiveDate, ctrl: u32, claims: &[Adjudicated]) -> String {
    let total: f64 = claims.iter().map(|c| c.paid).sum();
    let date = remit.format("%Y%m%d").to_string();
    let yymmdd = remit.format("%y%m%d").to_string();
    let mut body = String::new();
    let trace = format!("{}{}", if p.method == "CHK" { "CHK" } else { "EFT" }, ctrl);
    if p.method == "CHK" {
        let _ = writeln!(body, "BPR*C*{}*C*CHK************{date}~", amt(total));
    } else {
        let _ = writeln!(
            body,
            "BPR*I*{}*C*ACH*CCP*01*999999999*DA*000000001*{}**01*999999999*DA*000000002*{date}~",
            amt(total),
            p.tax
        );
    }
    let _ = writeln!(body, "TRN*1*{trace}*1{}~", p.tax);
    let _ = writeln!(
        body,
        "DTM*405*{}~",
        (remit - Duration::days(1)).format("%Y%m%d")
    );
    let _ = writeln!(body, "N1*PR*{}*XV*{}~", p.name, p.id);
    let _ = writeln!(body, "REF*2U*{}~", p.id);
    let _ = writeln!(body, "N1*PE*NORTHSTAR ORTHOPEDICS & PT*XX*1234567893~");
    let _ = writeln!(body, "LX*1~");
    for c in claims {
        let _ = writeln!(
            body,
            "CLP*{}*{}*{}*{}*{}*{}*{}*11*1~",
            c.draft.pcn,
            c.status,
            amt(c.charge),
            amt(c.paid),
            amt(c.pr),
            p.filing,
            c.draft.payer_claim_id
        );
        let _ = writeln!(
            body,
            "NM1*QC*1*DEMO*PATIENT{}****MI*{}~",
            c.draft.seq, c.draft.member
        );
        let _ = writeln!(body, "DTM*050*{}~", c.draft.received.format("%Y%m%d"));
        let _ = writeln!(body, "DTM*232*{}~", c.draft.dos.format("%Y%m%d"));
        let _ = writeln!(body, "DTM*233*{}~", c.draft.dos.format("%Y%m%d"));
        for s in &c.svc {
            body.push_str(s);
        }
    }
    let seg_count = body.matches('~').count() + 2; // + ST and SE
    let mut out = String::with_capacity(body.len() + 400);
    let _ = writeln!(
        out,
        "ISA*00*          *00*          *ZZ*{:<15}*ZZ*{:<15}*{yymmdd}*0600*^*00501*{:09}*0*P*:~",
        p.id, "NORTHSTARORTHO", ctrl
    );
    let _ = writeln!(
        out,
        "GS*HP*{}*NORTHSTARORTHO*{date}*0600*{ctrl}*X*005010X221A1~",
        p.id
    );
    let _ = writeln!(out, "ST*835*0001~");
    out.push_str(&body);
    let _ = writeln!(out, "SE*{seg_count}*0001~");
    let _ = writeln!(out, "GE*1*{ctrl}~");
    let _ = writeln!(out, "IEA*1*{ctrl:09}~");
    out
}

/// Generate and parse the demo practice into a dataset.
pub fn demo_dataset(seed: u64) -> Dataset {
    let mut ds = Dataset::new("Synthetic demo: Northstar Orthopedics & PT (fictional)");
    ds.synthetic = true;
    let practice = practice(seed);
    for f in practice.remittances {
        match parse_835(&f.content) {
            Ok(parsed) => ds.add_file(&f.name, f.content.len(), parsed),
            Err(e) => ds.warnings.push(format!("{}: {e}", f.name)),
        }
    }
    let f = practice.sent;
    match crate::claims::parse_837(&f.content) {
        Ok(batch) => ds.add_sent(&f.name, f.content.len(), batch),
        Err(e) => ds.warnings.push(format!("{}: {e}", f.name)),
    }
    for f in practice.acks {
        match crate::ack::parse(&f.content) {
            Ok(a) => ds.add_acks(&f.name, f.content.len(), a),
            Err(e) => ds.warnings.push(format!("{}: {e}", f.name)),
        }
    }
    let text = demo_contract_csv();
    match crate::contract::parse(DEMO_CONTRACT_FILE, &text) {
        Ok(parsed) => ds.add_contract(DEMO_CONTRACT_FILE, text.len(), parsed),
        Err(e) => ds.warnings.push(format!("{DEMO_CONTRACT_FILE}: {e}")),
    }
    ds
}

/// The demo practice's fee schedule file.
pub const DEMO_CONTRACT_FILE: &str = "northstar-fee-schedule.csv";

/// Every code the demo practice bills.
const FEE_CODES: &[&str] = &[
    "99204", "99213", "99214", "20610", "J3301", "73030", "73562", "73721", "97161", "97110",
    "97112", "97140", "97530",
];

/// The demo practice's contracted rates. Each payer's contract matches what
/// it pays, except where the demo plants an underpayment: Aurora's 99214
/// rate stays where it was when Aurora cuts it, and Meridian's 2026 renewal
/// raises its therapy rates, which Meridian never loads. Tidewater Medicaid
/// has no rates in the file (it pays the state fee schedule), so its lines
/// are compared with its usual rate.
pub fn demo_contract() -> Vec<crate::contract::Rate> {
    let start = d(2025, 1, 1);
    let renewal = planted::meridian_renewal();
    let mut out = Vec::new();
    for p in payers().iter().filter(|p| p.id != "TDWMC") {
        let name = crate::model::display_name(p.name);
        for &code in FEE_CODES {
            let rate = cents(fee(code).1 * p.fee);
            let row = |rate: f64, from: NaiveDate, to: Option<NaiveDate>, note: &str| {
                crate::contract::Rate {
                    payer_name: name.clone(),
                    payer_id: p.id.into(),
                    code: code.into(),
                    mods: Vec::new(),
                    rate,
                    from: Some(from),
                    to,
                    note: note.into(),
                    file: DEMO_CONTRACT_FILE.into(),
                    row: 0,
                }
            };
            if p.id == "MRDN1" && planted::MERIDIAN_RENEWAL_CODES.contains(&code) {
                out.push(row(
                    rate,
                    start,
                    Some(renewal - Duration::days(1)),
                    "Before the 2026 renewal",
                ));
                out.push(row(
                    cents(rate * planted::MERIDIAN_RENEWAL_RAISE),
                    renewal,
                    None,
                    "2026 renewal: therapy rates +5%",
                ));
            } else {
                out.push(row(rate, start, None, ""));
            }
        }
    }
    out
}

/// The demo fee schedule as a CSV, as a practice would keep it.
pub fn demo_contract_csv() -> String {
    crate::contract::to_csv(&demo_contract())
}

/// The demo practice's next batch of claims, dated the week after its last
/// remittance, for the pre-submission check. Most are clean; some trip each
/// payer rule, one resends a paid claim, one corrects a denial, one resends
/// a denial unchanged, one bills a code a payer has never seen and one goes
/// to a payer with no remittances yet.
pub fn demo_claims(ds: &Dataset) -> Vec<crate::claims::ClaimIn> {
    use crate::claims::{ClaimIn, LineIn};
    let line = |code: &str, mods: &[&str], units: f64, day: u32| LineIn {
        code: code.into(),
        mods: mods.iter().map(|m| m.to_string()).collect(),
        units,
        billed: (fee(code).0 * units * 100.0).round() / 100.0,
        dos: Some(d(2026, 12, day)),
        ..Default::default()
    };
    let payer_name = |id: &str| {
        payers()
            .into_iter()
            .find(|p| p.id == id)
            .map_or("HARBOR POINT HEALTH", |p| p.name)
            .to_string()
    };
    let mut seq = 30200;
    let mut claim = |payer: &str, lines: Vec<LineIn>| {
        seq += 1;
        ClaimIn {
            id: format!("NS26-{seq:06}"),
            payer_name: payer_name(payer),
            payer_id: payer.into(),
            frequency: "1".into(),
            original_ref: String::new(),
            lines,
            ..Default::default()
        }
    };
    let mut out = vec![
        claim(
            "MRDN1",
            vec![
                line("97110", &["GP"], 2.0, 14),
                line("97140", &["GP"], 1.0, 14),
            ],
        ),
        claim(
            "MRDN1",
            vec![
                line("97161", &["GP"], 1.0, 14),
                line("97110", &["GP"], 1.0, 14),
            ],
        ),
        claim(
            "NWHLT",
            vec![
                line("97110", &["GP"], 4.0, 14),
                line("97112", &["GP"], 1.0, 14),
            ],
        ),
        claim(
            "NWHLT",
            vec![
                line("97110", &["GP"], 3.0, 15),
                line("97140", &["GP"], 1.0, 15),
            ],
        ),
        claim(
            "AURHP",
            vec![
                line("99213", &[], 1.0, 15),
                line("20610", &["RT"], 1.0, 15),
                line("J3301", &[], 4.0, 15),
            ],
        ),
        claim(
            "AURHP",
            vec![
                line("99213", &["25"], 1.0, 15),
                line("20610", &["LT"], 1.0, 15),
            ],
        ),
        claim("AURHP", vec![line("99214", &[], 1.0, 15)]),
        claim(
            "TDWMC",
            vec![line("20610", &["RT"], 1.0, 15), line("J3301", &[], 4.0, 15)],
        ),
        claim("TDWMC", vec![line("97530", &["GP"], 2.0, 16)]),
        claim("CBLT2", vec![line("73721", &["RT"], 1.0, 16)]),
        claim(
            "CBLT2",
            vec![line("99204", &[], 1.0, 16), line("73562", &["RT"], 1.0, 16)],
        ),
        claim(
            "SMMT7",
            vec![line("99213", &[], 1.0, 16), line("73030", &["LT"], 1.0, 16)],
        ),
        claim(
            "SMMT7",
            vec![
                line("97035", &["GP"], 1.0, 17),
                line("97110", &["GP"], 2.0, 17),
            ],
        ),
        claim("HRBR1", vec![line("99213", &[], 1.0, 17)]),
        claim(
            "MRDN1",
            vec![
                line("99214", &["25"], 1.0, 17),
                line("20610", &["RT"], 1.0, 17),
            ],
        ),
        claim(
            "SMMT7",
            vec![
                line("97110", &["GP"], 2.0, 17),
                line("97140", &["GP"], 1.0, 17),
            ],
        ),
        claim("TDWMC", vec![line("99213", &[], 1.0, 17)]),
        claim(
            "CBLT2",
            vec![
                line("97161", &["GP"], 1.0, 17),
                line("97110", &["GP"], 2.0, 17),
            ],
        ),
        claim(
            "NWHLT",
            vec![line("99214", &[], 1.0, 17), line("73562", &["LT"], 1.0, 17)],
        ),
        claim(
            "AURHP",
            vec![
                line("97110", &["GP"], 2.0, 17),
                line("97140", &["GP"], 1.0, 17),
            ],
        ),
    ];

    // Claims from the history: each is the latest that fits and that no
    // later remittance decided again.
    let ranges = ds.claim_ranges();
    let mut last_remit: HashMap<(u16, &str), NaiveDate> = HashMap::new();
    for c in &ds.claims {
        let e = last_remit
            .entry((c.payer, c.pcn.as_str()))
            .or_insert(c.remit);
        *e = (*e).max(c.remit);
    }
    let pick = |payer: &str, fits: &dyn Fn(&[Line]) -> bool| -> Option<usize> {
        let p = ds.payers.iter().position(|x| x.key == payer)? as u16;
        (0..ds.claims.len())
            .filter(|&i| {
                let c = &ds.claims[i];
                let (s0, s1) = ranges[i];
                c.payer == p
                    && last_remit.get(&(p, c.pcn.as_str())) == Some(&c.remit)
                    && fits(&ds.lines[s0..s1])
            })
            .max_by_key(|&i| (ds.claims[i].remit, i))
    };
    let reason = |l: &Line, key: &str| {
        l.adj
            .iter()
            .any(|(k, a)| *a > 0.0 && ds.carcs.name(*k) == key)
    };
    let copy = |i: usize, freq: &str, add59: bool| -> ClaimIn {
        let c = &ds.claims[i];
        let (s0, s1) = ranges[i];
        ClaimIn {
            id: c.pcn.clone(),
            payer_name: payers()
                .into_iter()
                .find(|p| p.id == ds.payers[c.payer as usize].key)
                .map_or_else(
                    || ds.payers[c.payer as usize].name.to_uppercase(),
                    |p| p.name.to_string(),
                ),
            payer_id: ds.payers[c.payer as usize].key.clone(),
            frequency: freq.into(),
            original_ref: if freq == "7" {
                c.payer_claim_id.clone()
            } else {
                String::new()
            },
            lines: ds.lines[s0..s1]
                .iter()
                .map(|l| {
                    let code = ds.codes.name(l.code).to_string();
                    let mut mods: Vec<String> = l
                        .modifiers
                        .split(':')
                        .filter(|m| !m.is_empty())
                        .map(str::to_string)
                        .collect();
                    if add59 && code == "97110" && !mods.iter().any(|m| m == "59") {
                        mods.push("59".into());
                    }
                    LineIn {
                        code,
                        mods,
                        units: l.units,
                        billed: l.charge,
                        dos: l.dos,
                        ..Default::default()
                    }
                })
                .collect(),
            ..Default::default()
        }
    };
    // Resent although Summit Shield already paid it.
    if let Some(i) = pick("SMMT7", &|ls| {
        ls.len() >= 2 && ls.iter().all(|l| l.paid > 0.0 && !l.denied)
    }) {
        out.insert(12, copy(i, "1", false));
    }
    // A Meridian bundling denial, corrected with modifier 59 and sent as a
    // replacement.
    if let Some(i) = pick("MRDN1", &|ls| {
        ls.iter()
            .any(|l| ds.codes.name(l.code) == "97110" && reason(l, "CO-97"))
    }) {
        out.insert(3, copy(i, "7", true));
    }
    // A Cobalt authorization denial resent unchanged.
    if let Some(i) = pick("CBLT2", &|ls| ls.iter().any(|l| reason(l, "CO-197"))) {
        out.push(copy(i, "1", false));
    }

    // Claims already sent, as their acknowledgments left them: each is the
    // latest sent that fits.
    let m = crate::matching::build(ds, &[]);
    let sent = |fits: &dyn Fn(&crate::matching::ClaimRow) -> bool| {
        m.claims
            .iter()
            .filter(|r| fits(r))
            .max_by(|a, b| (a.sent_on, &a.key).cmp(&(b.sent_on, &b.key)))
    };
    let resend = |r: &crate::matching::ClaimRow, freq: &str| ClaimIn {
        id: r.id.clone(),
        payer_name: payer_name(&r.payer_id),
        payer_id: r.payer_id.clone(),
        frequency: freq.into(),
        original_ref: String::new(),
        lines: r
            .lines
            .iter()
            .map(|l| LineIn {
                code: l.code.clone(),
                mods: l
                    .mods
                    .split(':')
                    .filter(|m| !m.is_empty())
                    .map(str::to_string)
                    .collect(),
                units: l.units,
                billed: l.billed,
                dos: l.dos,
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    };
    let stage =
        |r: &crate::matching::ClaimRow, st: &str| r.ack.as_ref().is_some_and(|a| a.stage == st);
    // Meridian rejected it for an invalid member ID; the fix went out as a
    // correction, though there is nothing on file to correct.
    if let Some(r) =
        sent(&|r| r.payer_id == "MRDN1" && r.status == "rejected" && stage(r, "rejected"))
    {
        out.insert(6, resend(r, "7"));
    }
    // From the batch the 999 rejected, sent again as a new claim.
    if let Some(r) = sent(&|r| r.status == "rejected" && stage(r, "batch_rejected")) {
        out.insert(10, resend(r, "1"));
    }
    // Tidewater accepted it and is still deciding it; a second copy is
    // about to go out.
    if let Some(r) = sent(&|r| {
        r.payer_id == "TDWMC"
            && r.status == "waiting"
            && r.submissions == 1
            && r.ack
                .as_ref()
                .is_some_and(|a| a.by_payer && a.stage == "accepted")
    }) {
        out.insert(15, resend(r, "1"));
    }
    // From the Aurora batch lost on its way to the payer, sent again.
    if let Some(r) = sent(&|r| {
        r.payer_id == "AURHP"
            && r.status == "overdue"
            && !r.ack.as_ref().is_some_and(|a| a.by_payer)
    }) {
        out.push(resend(r, "1"));
    }

    // Timely filing, at the default 90 days from the date of service. A
    // visit from September found in a backlog, never sent: past the limit.
    let late = |code: &str, units: f64, on: NaiveDate| LineIn {
        code: code.into(),
        mods: Vec::new(),
        units,
        billed: (fee(code).0 * units * 100.0).round() / 100.0,
        dos: Some(on),
        ..Default::default()
    };
    out.insert(8, claim("SMMT7", vec![late("99213", 1.0, d(2026, 9, 8))]));
    // One served late in September: six days left to file.
    out.insert(18, claim("TDWMC", vec![late("99213", 1.0, d(2026, 9, 25))]));
    out
}

/// The demo batch as the 837 a billing system would send.
pub fn demo_claims_837(ds: &Dataset) -> String {
    crate::claims::to_837(
        &demo_claims(ds),
        "NORTHSTAR ORTHOPEDICS AND PT",
        d(2026, 12, 18),
        3021,
    )
}
