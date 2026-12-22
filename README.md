<div align="center">

# Payer Drift

**Learns how each payer normally pays you from past 835 remittances, then tells you the moment that changes.**

*"Meridian Mutual began denying 97110 with CO-97 on March 3, 2026."*

[![CI](https://github.com/proman2212/payer-drift/actions/workflows/ci.yml/badge.svg)](https://github.com/proman2212/payer-drift/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/rust-2024_edition-b7410e)
![License: MIT](https://img.shields.io/badge/license-MIT-3b82f6)

<img src="docs/overview-dark.webp" alt="Payer Drift overview: four payers changed how they pay you, with revenue at risk, KPIs and a drift timeline" width="100%">

</div>

---

Payers change their rules without telling you. A bundling edit, a new prior-auth list, a fee schedule update, a claims system migration. You find out weeks later, when the A/R report looks wrong.

Payer Drift reads the 835 ERA files you already receive, learns each payer's normal behavior (denial patterns per procedure and reason code, allowed amounts, days to pay, payment rhythm) and flags the date that behavior broke. Each alert is a plain sentence, the evidence behind it, the money involved and what to do next.

It's a single Rust binary with the dashboard built in. It runs on your machine, needs no database and sends no data anywhere.

## What it finds

From the included synthetic demo practice (fictional payers, generated data):

| | Alert | Impact |
|---|---|---|
| 🔴 | **Cobalt Life & Health** began denying **73721** with **CO-197** on October 7, 2026 | $2,444 / month |
| 🔴 | **Meridian Mutual** began denying **97110** with **CO-97** on March 3, 2026 | $2,283 / month |
| 🔴 | **Summit Shield** was denying claims with **CO-16** from September 22 until October 27, 2026 | $6,174 lost, resolved |
| 🟠 | **Northwind Health** began paying **20 days slower** on October 28, 2026 | $16.4K held in A/R |
| 🟡 | **Aurora Health Partners** cut the allowed amount for **99214** by **11.6%** on July 1, 2026 | $480 / month |
| 🟢 | **Tidewater Medicaid Plan** stopped denying **97530** with **CO-151** on July 10, 2026 | $136 / month recovered |

All six planted changes are found close to their true dates, with no false alarms, across every seed in the test suite.

<table>
<tr>
<td width="62%"><img src="docs/drift-light.webp" alt="Drift detail in light mode: headline, learned normal vs since onset, weekly chart with onset marker, why this matters, what to do, evidence claims"></td>
<td width="38%"><img src="docs/mobile-dark.webp" alt="Payer Drift on a phone, dark mode"></td>
</tr>
</table>

Every alert explains itself:

- **The learned normal against what's happening now**, with line counts and date ranges, so you can see how much history it rests on.
- **A weekly chart** with the onset marked, the learned levels drawn as reference lines and a table view of the same data.
- **Why it happened**, worked out from the claims: *"96.3% of affected lines were billed on the same claim as 97140"*, *"Other payers applied CO-97 to 97110 on 1.6% of lines over the same period, so this is specific to Meridian Mutual"*, *"Remark M15 appears on 100% of affected lines"*.
- **What to do**: a playbook for that reason code (bundling, prior auth, medical necessity, timely filing, fee cuts, slowdowns).
- **Evidence**: the most recent affected claims with payer claim numbers, ready to export as CSV for your billing team.
- **How it was detected**: the test, the log-likelihood ratio and a multiple-comparison-corrected p-value.

<img src="docs/payers-dark.webp" alt="Payers page: every payer's learned fingerprint with denial rate, days to pay, paid to billed, payment rhythm and a stability score" width="100%">

## Quick start

You need [Rust](https://rustup.rs) 1.87 or newer.

```bash
git clone https://github.com/proman2212/payer-drift.git
```

```bash
cd payer-drift
```

```bash
cargo run --release -- serve --demo
```

Open <http://127.0.0.1:7835>. The demo is a fictional orthopedics and PT practice with six payers, 20 months, 659 remittance files and about 40,000 service lines. Every alert you see was planted in the generator, so you can check them against the truth in [`src/synth.rs`](src/synth.rs).

### With your own remittances

Point it at a folder of 835 files (any of `.835 .edi .era .x12 .txt .dat`, nested folders are fine):

```bash
cargo run --release -- serve --data ./remits
```

Or open the demo and drag files onto the **Data** page: the first real upload replaces the demo data.

Payer Drift needs history to learn from. Around **6 months** of remittances gives a usable baseline; 12 months or more is better.

### Without a server

```bash
payer-drift scan --data ./remits
```

Prints the alerts to the terminal (`--json` for machine-readable output, `NO_COLOR` respected).

```bash
payer-drift export --data ./remits --out report.html
```

Writes the full dashboard as one self-contained HTML file (fonts, styles and data inlined) that you can email or archive.

## How it learns

For every payer, Payer Drift builds time series from the remittances and looks for the single date where the series is best explained as two different regimes:

| Signal | Series | Test |
|---|---|---|
| **Denials and adjustments** | Share of lines carrying each reason code, per payer × procedure × CARC and per payer × CARC, by remittance date | Bernoulli likelihood-ratio change point |
| **New denial codes** | Same series, where the payer had never used that code for that procedure | Bernoulli change point, flagged as new |
| **Allowed amounts** | Allowed per unit, per payer × procedure, by date of service | Gaussian mean shift, robust sigma |
| **Payment speed** | Log days from service to payment, per payer, by payment date | Gaussian mean shift, robust sigma |

Then:

1. **Binary segmentation** finds up to three changes per series, so a spike that later reverts becomes one *resolved* episode with a start and an end date.
2. **Significance**: every candidate split is corrected for the number of dates tried (Bonferroni), and must also clear practical thresholds: enough lines after the change, a minimum effect size, and at least three weeks of evidence.
3. **Rollup**: when a reason code jumps across many procedures at once, it's reported once at payer level rather than as many small alerts. If one procedure explains most of the excess, it's reported for that procedure instead.
4. **Sizing**: impact is the excess denied (or underpaid) dollars per month against the learned normal, or the extra A/R held for slowdowns.
5. **Explaining**: co-billed procedures, modifier usage, the same code at other payers and remark codes on the affected lines are checked to suggest a cause.

Routine adjustments are ignored as signals: contractual write-offs (CO-45), deductible, coinsurance and copay (PR-1/2/3), sequestration (CO-253) and prior-payer adjustments (OA-23).

The baseline is learned from history **before** any active change, so a drift that has run for months does not leak into the payer's "normal".

### 835 parsing

- Delimiters are read from the ISA header, so non-standard element, component and segment separators work.
- Reads BPR (payment date and method), TRN, DTM\*405, N1\*PR / N1\*PE, REF\*2U, CLP, CAS (claim and line level), SVC, DTM\*472/150/050/232, AMT\*B6 and LQ\*HE.
- Reversals and corrections (CLP02 = 22) and predetermination claims are left out of the baseline.
- Claim-level adjustments are spread across the claim's lines; claims without service lines are kept at claim level.

## Privacy

Remittances contain PHI. Payer Drift is built to keep it where it is:

- **It never reads patient names or member IDs.** The NM1\*QC and NM1\*IL segments are skipped by the parser, so they never reach memory, the dashboard or an export.
- **Everything runs locally.** The server binds to `127.0.0.1` by default and warns if you bind anything else. There is no telemetry, no CDN and no external request: fonts, scripts and styles are compiled into the binary.
- **No storage.** Data lives in memory for the life of the process. Nothing is written to disk unless you ask for an `export`.
- **The UI treats all file content as untrusted** (text-only DOM writes, a strict Content-Security-Policy).

Claim numbers and payer claim numbers do appear in the evidence tables, since that's what your team needs to act.

## The dashboard

- **Overview**: revenue at risk each month and where it comes from, active and resolved drifts, a timeline of every onset by payer, and a feed you can filter by status, payer or free text.
- **Drift detail**: the full explanation above, with *Acknowledge* (remembered in your browser), *Copy brief* for an email or ticket, and *CSV* of affected claims.
- **Payers**: each payer's learned fingerprint (denial rate, days to pay, paid to billed, payment rhythm and method) and a stability score.
- **Payer profile**: learned normal against recent behavior for every procedure, weekly payments, and adjustment reasons then and now.
- **Data & method**: drag-and-drop ingest, the files loaded and the method in plain language.

Dark and light themes that follow your system (press `t` to switch), a command palette (`⌘K` / `Ctrl K`, or `/`), `j` / `k` to move through alerts, keyboard-navigable charts, and layouts from phone to ultrawide. It respects reduced motion, high-contrast mode and printing.

## CLI

```text
payer-drift serve   [--data PATH ...] [--demo] [--host 127.0.0.1] [--port 7835]
payer-drift scan    [--data PATH ...] [--demo] [--json]
payer-drift export  [--data PATH ...] [--demo] [--out payer-drift-report.html]
payer-drift demo    [--out demo-835]          # write the synthetic practice as .835 files
```

Without `--data`, commands use the synthetic demo practice.

The server also exposes `GET /api/report` (the full report as JSON), `POST /api/ingest?name=FILE` (raw 835 body) and `GET /healthz`.

## Project layout

```text
src/
  x12.rs      X12 tokenizer: ISA delimiter detection, segments, components
  era.rs      835 parser into remittances, claims, services and adjustments
  model.rs    Normalized dataset: interned payers and codes, one row per service line
  stats.rs    Change-point math: Bernoulli and Gaussian splits, segmentation, p-values
  detect.rs   Drift detection, episodes, rollup, sizing, explanations
  report.rs   Payer profiles, KPIs and the JSON report the UI renders
  codes.rs    CARC, RARC and procedure descriptions and the action playbooks
  synth.rs    Deterministic generator for the fictional demo practice
  server.rs   Axum server with embedded assets
  main.rs     CLI
ui/           Dashboard: vanilla JS and CSS, no build step, embedded at compile time
tests/        End-to-end detection tests against the planted changes
examples/     One sample 835 from the demo practice
```

## Development

```bash
cargo test
```

```bash
cargo clippy --all-targets -- -D warnings
```

The end-to-end tests in [`tests/demo.rs`](tests/demo.rs) generate the demo practice from four seeds and check that every planted change is found near its true date and nothing else is flagged.

The UI is plain ES modules and CSS in [`ui/`](ui), compiled into the binary with `include_str!`. Edit and `cargo run` again; there is no JavaScript toolchain.

**Live demo on GitHub Pages:** `docs/index.html` is a static export of the demo. Turn on Pages for the `docs/` folder in the repository settings to publish it.

## Demo data

Everything in the demo is synthetic: the practice, the six payers, the claims and the identifiers. Payer names are invented and do not refer to real insurers. Bank routing numbers, tax IDs and the NPI are placeholders.

## License

[MIT](LICENSE). Fonts: [Geist and Geist Mono](https://github.com/vercel/geist-font) and [Instrument Serif](https://github.com/Instrument/instrument-serif), both under the SIL Open Font License (see [`ui/fonts`](ui/fonts)).

This is not medical billing or legal advice. Check alerts against your payer contracts before acting.
