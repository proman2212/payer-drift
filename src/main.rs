use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use payer_drift::detect::{Config, Drift, fmt_date, fmt_money};
use payer_drift::{
    assets, check, era, fix, ingest, matching, model::Dataset, report, server, synth, underpay,
    workstate,
};
use std::io::IsTerminal;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};

#[derive(Parser)]
#[command(
    name = "payer-drift",
    version,
    about = "Learns each payer's normal behavior from 835 remittances and alerts when it changes.",
    after_help = "Examples:\n  payer-drift serve --demo\n  payer-drift serve --data ./remits\n  payer-drift serve --data payments.csv\n  payer-drift scan --data ./remits\n  payer-drift rules --data ./remits\n  payer-drift check claims.837 --data ./remits\n  payer-drift underpaid --data ./remits --contract fees.csv\n  payer-drift match --data ./remits --sent ./claims-sent\n  payer-drift template\n  payer-drift export --data ./remits --out report.html"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(clap::Args, Clone)]
struct Source {
    /// 835 files or directories to learn from (searched recursively). Fee
    /// schedules, 837s of claims sent and their 999s and 277CAs can go here
    /// too.
    #[arg(short, long = "data", value_name = "PATH")]
    data: Vec<PathBuf>,
    /// Use the built-in synthetic practice (the default when no --data is given).
    #[arg(long)]
    demo: bool,
    /// Seed for the synthetic practice.
    #[arg(long, default_value_t = 835, hide = true)]
    seed: u64,
}

#[derive(Subcommand)]
enum Cmd {
    /// Start the dashboard on a local port.
    Serve {
        #[command(flatten)]
        source: Source,
        /// Address to bind. Loopback by default, since 835s contain PHI.
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
        #[arg(short, long, default_value_t = 7835)]
        port: u16,
        /// Save the denial worklist (statuses, assignees, notes) to this file,
        /// even for the demo. Default: payer-drift-worklist.json in the current
        /// folder once your own files are loaded; the demo saves in the browser.
        #[arg(long, value_name = "FILE")]
        worklist: Option<PathBuf>,
        /// Keep the worklist in the browser only; write no file.
        #[arg(long, conflicts_with = "worklist")]
        no_save: bool,
    },
    /// Print detected drifts to the terminal.
    Scan {
        #[command(flatten)]
        source: Source,
        /// Emit the full report as JSON instead.
        #[arg(long)]
        json: bool,
    },
    /// Print the rules each payer denies by, with the fix for each.
    Rules {
        #[command(flatten)]
        source: Source,
        /// Emit the rules as JSON instead.
        #[arg(long)]
        json: bool,
    },
    /// Find underpayments: paid lines allowed below your contracted rate,
    /// or, for payers without one, below the payer's own usual rate.
    Underpaid {
        #[command(flatten)]
        source: Source,
        /// Fee schedule CSVs: payer, code and rate per unit, with effective
        /// dates (see `payer-drift template --contract`). They can also go in
        /// --data. With the demo, they replace the demo's own.
        #[arg(long, value_name = "FILE")]
        contract: Vec<PathBuf>,
        /// List every underpaid claim, not only the largest.
        #[arg(long)]
        all: bool,
        /// Emit the results as JSON instead.
        #[arg(long)]
        json: bool,
        /// Also write every underpaid line to this CSV, for a reprocessing
        /// request to the payer.
        #[arg(long, value_name = "FILE")]
        csv: Option<PathBuf>,
    },
    /// Match claims sent (837s or claims CSVs) with the remittances that
    /// answer them: claims never answered, batches lost, lines left off or
    /// paid under another code.
    Match {
        #[command(flatten)]
        source: Source,
        /// 837 files or claims CSVs of claims sent, with any 999 and 277CA
        /// acknowledgments of them. They can also go in --data. With the
        /// demo, they replace the demo's own.
        #[arg(long, value_name = "FILE")]
        sent: Vec<PathBuf>,
        /// List every claim to follow up, not only the oldest.
        #[arg(long)]
        all: bool,
        /// Emit the results as JSON instead.
        #[arg(long)]
        json: bool,
        /// Also write the lines of every claim to follow up to this CSV.
        #[arg(long, value_name = "FILE")]
        csv: Option<PathBuf>,
    },
    /// Check claims before they are sent: every line against the payer
    /// rules and recent changes learned from your remittances.
    Check {
        /// 837 files or claims CSVs to check. Without any, checks the demo
        /// practice's sample batch.
        #[arg(value_name = "CLAIMS")]
        claims: Vec<PathBuf>,
        #[command(flatten)]
        source: Source,
        /// List every claim, the clear ones too.
        #[arg(long)]
        all: bool,
        /// Emit the results as JSON instead.
        #[arg(long)]
        json: bool,
        /// Exit with status 1 when any claim is likely to be denied or at risk.
        #[arg(long)]
        strict: bool,
        /// Filing limit in days from the date of service, for every payer
        /// without its own. Default: 90, or what the worklist file says.
        #[arg(long, value_name = "DAYS", value_parser = clap::value_parser!(u32).range(1..=3650))]
        filing_days: Option<u32>,
        /// A payer's own filing limit, as PAYER_ID=DAYS; repeat for more.
        #[arg(long = "filing", value_name = "PAYER=DAYS", value_parser = parse_payer_days)]
        filing: Vec<(String, u32)>,
        /// Take the filing limits saved in this worklist file (what `serve`
        /// writes, payer-drift-worklist.json by default).
        #[arg(long, value_name = "FILE")]
        worklist: Option<PathBuf>,
        /// Write the batch with its routine fixes made (frequency codes,
        /// payer claim numbers, duplicates held back) to this file, or into
        /// this folder for several files, and check it again. Coding fixes
        /// are chosen claim by claim on the dashboard's check page.
        #[arg(long, value_name = "PATH")]
        fixed: Option<PathBuf>,
    },
    /// Write a single self-contained HTML report (no server needed).
    Export {
        #[command(flatten)]
        source: Source,
        /// Output file.
        #[arg(short, long, default_value = "payer-drift-report.html")]
        out: PathBuf,
    },
    /// Write the synthetic demo practice as .835 files.
    Demo {
        /// Output directory (or file, with --csv).
        #[arg(short, long, default_value = "demo-835")]
        out: PathBuf,
        /// Write one CSV in the Payer Drift template instead of 835 files.
        #[arg(long)]
        csv: bool,
        /// Write the practice's next batch of claims as an 837 instead, to
        /// try `check` on.
        #[arg(long, conflicts_with = "csv")]
        claims: bool,
        /// Write the practice's fee schedule (its contracted rates) as a CSV
        /// instead, to try `underpaid` on.
        #[arg(long, conflicts_with_all = ["csv", "claims"])]
        contract: bool,
        /// Write every claim the practice sent, as one 837 file of daily
        /// batches, instead, to try `match` on.
        #[arg(long, conflicts_with_all = ["csv", "claims", "contract"])]
        sent: bool,
        /// Write what came back for the claims sent instead: the
        /// clearinghouse's 999s and 277CAs and the payers' 277CAs, into a
        /// folder.
        #[arg(long, conflicts_with_all = ["csv", "claims", "contract", "sent"])]
        acks: bool,
        #[arg(long, default_value_t = 835, hide = true)]
        seed: u64,
    },
    /// Convert 835 files into one CSV in the Payer Drift template
    Convert {
        /// 835 files or directories (searched recursively).
        #[arg(short, long = "data", value_name = "PATH", required = true)]
        data: Vec<PathBuf>,
        /// Output CSV file.
        #[arg(short, long, default_value = "remittance-lines.csv")]
        out: PathBuf,
    },
    /// Write the blank CSV template, with example rows, to fill in
    Template {
        /// Output CSV file.
        #[arg(short, long)]
        out: Option<PathBuf>,
        /// The template for claims to check instead of remittances.
        #[arg(long)]
        claims: bool,
        /// The fee schedule template (contracted rates) instead.
        #[arg(long, conflicts_with = "claims")]
        contract: bool,
    },
}

fn load(src: &Source) -> Result<Dataset> {
    if src.demo || src.data.is_empty() {
        if !src.demo {
            eprintln!("  no --data given: using the synthetic demo practice (fictional payers)");
        }
        Ok(synth::demo_dataset(src.seed))
    } else {
        let ds = ingest::load_paths(&src.data)?;
        if ds.lines.is_empty() {
            eprintln!("  warning: no 835 service lines found under the given paths");
        }
        Ok(ds)
    }
}

struct Paint(bool);

impl Paint {
    fn c(&self, code: &str, s: &str) -> String {
        if self.0 {
            format!("\x1b[{code}m{s}\x1b[0m")
        } else {
            s.to_string()
        }
    }
}

fn print_drift(p: &Paint, d: &Drift) {
    let (dot, label) = match d.severity {
        "critical" => ("31", "CRITICAL"),
        "high" => ("38;5;209", "HIGH"),
        "medium" => ("33", "MEDIUM"),
        "low" => ("37", "LOW"),
        _ => ("32", "BETTER"),
    };
    let status = if d.status == "resolved" {
        "  resolved"
    } else {
        ""
    };
    println!(
        "  {} {}{}",
        p.c(dot, "●"),
        p.c(&format!("1;{dot}"), &format!("{label:<8}")),
        p.c("2", status)
    );
    println!("    {}", p.c("1", &d.headline));
    println!("    {}", p.c("2", &d.summary));
    let p_text = if d.p_value < 1e-12 {
        "p < 1e-12".to_string()
    } else {
        format!("p = {:.1e}", d.p_value)
    };
    println!("    {}  ·  onset {}  ·  {p_text}", d.impact_label, d.onset);
    println!();
}

fn print_matching(m: &matching::Matching, all: bool) {
    let p = Paint(std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none());
    let t = &m.totals;
    let int = |n: usize| payer_drift::detect::fmt_int(n as f64);
    let date = |d: Option<chrono::NaiveDate>| d.map(fmt_date).unwrap_or_else(|| "?".into());
    println!();
    if !m.ready {
        println!(
            "  No claims sent were loaded. Add the 837s you sent (or a claims CSV) with --sent or --data.\n"
        );
        return;
    }
    println!(
        "  {}  {} claims sent {} to {}, matched with remittances through {}",
        p.c("1", "Claims sent"),
        int(t.sent),
        date(m.first_sent),
        date(m.last_sent),
        date(m.as_of)
    );
    println!(
        "  {} answered ({} paid, {} denied, {} partly)  ·  {} waiting ({})  ·  {}",
        int(t.answered),
        int(t.paid),
        int(t.denied),
        int(t.partial),
        int(t.waiting),
        fmt_money(t.waiting_billed),
        p.c(
            if t.overdue > 0 { "31" } else { "2" },
            &format!(
                "{} overdue ({})",
                int(t.overdue),
                fmt_money(t.overdue_billed)
            )
        )
    );
    if let (Some(d), Some(w)) = (t.median_days, t.within_30) {
        println!(
            "  Median {:.0} days from sending to an answer; {:.0}% answered within 30 days.",
            d,
            w * 100.0
        );
    }
    if let Some(a) = &m.acks {
        let first = if a.claims > 0 {
            format!(
                "{:.1}% accepted the first time",
                a.accepted_first as f64 * 100.0 / a.claims as f64
            )
        } else {
            "none acknowledged".into()
        };
        println!(
            "  Acknowledgments {} to {}: {first}  ·  {}  ·  {} resent after a rejection{}",
            date(a.first),
            date(a.last),
            p.c(
                if a.rejected > 0 { "31" } else { "2" },
                &format!(
                    "{} rejected, not sent again ({})",
                    int(a.rejected),
                    fmt_money(a.rejected_billed)
                )
            ),
            int(a.resent),
            if a.unacknowledged > 0 {
                format!("  ·  {} never acknowledged", int(a.unacknowledged))
            } else {
                String::new()
            }
        );
    }
    println!();
    for pat in &m.patterns {
        let mark = match pat.severity {
            "high" => p.c("31", "◆"),
            "medium" => p.c("33", "◆"),
            _ => p.c("2", "◇"),
        };
        println!("  {mark} {}", p.c("1", &pat.title));
        println!("    {}", pat.detail);
        println!("    {} {}", p.c("32", "Fix:"), pat.fix);
        println!(
            "    {}\n",
            p.c(
                "2",
                &format!(
                    "{}  ·  {} claims  ·  oldest date of service {}",
                    fmt_money(pat.amount),
                    int(pat.claims),
                    date(pat.oldest_dos)
                )
            )
        );
    }
    println!("  {}", p.c("1", "Payers"));
    for r in &m.payers {
        let basis = match r.basis {
            "sent" => format!(
                "median {:.0} days to answer, overdue after {}",
                r.median_days.unwrap_or(0.0),
                r.overdue_after
            ),
            "service" => format!(
                "pays within {} days of service (from remittances), overdue after {}",
                r.p95_days.unwrap_or(0.0),
                r.overdue_after
            ),
            _ => format!("no remittances yet: overdue after {} days", r.overdue_after),
        };
        println!(
            "    {:<26} {:>6} sent  ·  {basis}  ·  {} waiting  ·  {}",
            r.payer,
            int(r.sent),
            int(r.waiting),
            p.c(
                if r.overdue > 0 { "31" } else { "2" },
                &format!(
                    "{} overdue ({})",
                    int(r.overdue),
                    fmt_money(r.overdue_billed)
                )
            )
        );
    }
    println!();
    let follow: Vec<&matching::ClaimRow> = m
        .claims
        .iter()
        .filter(|c| c.status != "waiting" || all)
        .collect();
    let shown = if all {
        follow.len()
    } else {
        follow.len().min(12)
    };
    if shown > 0 {
        println!("  {}", p.c("1", "Claims to follow up"));
    }
    for c in follow.iter().take(shown) {
        let what = match c.status {
            "overdue" => format!("waiting {} days", c.days),
            "waiting" => format!(
                "waiting {} days, expected by {}",
                c.days,
                date(c.expected_by)
            ),
            _ => c
                .lines
                .iter()
                .filter(|l| matches!(l.status, "missing" | "recoded"))
                .map(|l| match &l.paid_as {
                    Some(to) => format!("{} paid as {to}", l.code),
                    None => format!("{} has no decision", l.code),
                })
                .collect::<Vec<_>>()
                .join(", "),
        };
        println!(
            "    {:<13} {:<26} sent {:<18} {:>10}  {what}",
            c.id,
            c.payer,
            date(c.sent_on),
            fmt_money(c.billed)
        );
    }
    if follow.len() > shown {
        println!(
            "    {}",
            p.c(
                "2",
                &format!(
                    "{} more. Add --all to list them all.",
                    int(follow.len() - shown)
                )
            )
        );
    }
    if m.unmatched.claims > 0 {
        println!(
            "\n  {} remittance claims ({} paid) have no claim sent on file: sent another way, or the claim number changed.",
            int(m.unmatched.claims),
            fmt_money(m.unmatched.paid)
        );
    }
    println!();
}

fn print_underpaid(u: &underpay::Underpaid, all: bool) {
    let p = Paint(std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none());
    let s = &u.summary;
    let int = |n: usize| payer_drift::detect::fmt_int(n as f64);
    println!();
    let against = match u.basis {
        "contract" => format!(
            "all against your contract ({} rates)",
            int(u.coverage.rates)
        ),
        "mixed" => format!(
            "{} against your contract, {} against payers' usual rates",
            int(s.contract_lines),
            int(s.usual_lines)
        ),
        "usual" => {
            "against each payer's usual rate: no fee schedule loaded (--contract FILE)".into()
        }
        _ => "nothing could be compared".into(),
    };
    println!(
        "  {}  {} paid lines compared, {against}",
        p.c("1", "Underpayments"),
        int(s.compared_lines)
    );
    if let Some(d) = u.as_of {
        println!("  as of {}, the last remittance", fmt_date(d));
    }
    println!();
    if u.patterns.is_empty() {
        println!(
            "  {} every compared line was allowed at the expected rate.\n",
            p.c("32", "●")
        );
    } else {
        println!(
            "  {} owed on {} lines in {} claims{}\n",
            p.c("1;33", &fmt_money(s.owed)),
            int(s.lines),
            int(s.claims),
            if s.monthly >= 1.0 {
                format!(", {} a month still being lost", fmt_money(s.monthly))
            } else {
                String::new()
            }
        );
    }
    for pt in &u.patterns {
        let since = pt
            .since
            .map(|d| format!(" · since {}", fmt_date(d)))
            .unwrap_or_default();
        let still = if pt.active {
            p.c("33", " · still happening")
        } else {
            String::new()
        };
        println!("  {} {}", p.c("33", "$"), p.c("1", &pt.title));
        println!(
            "    {} · {} lines · {} claims{since}{still}",
            fmt_money(pt.owed),
            int(pt.lines),
            int(pt.claims)
        );
        println!("    {}", pt.detail);
        println!("    {} {}", p.c("36", "Fix:"), pt.action);
        if let Some(d) = &pt.drift {
            println!(
                "    {}",
                p.c("2", &format!("Detected as a fee-schedule change: {d}"))
            );
        }
        println!();
    }
    let uncovered: Vec<&String> = {
        let mut v: Vec<&String> = u
            .coverage
            .gaps
            .iter()
            .filter(|g| g.reason == "no_contract")
            .map(|g| &g.payer)
            .collect();
        v.dedup();
        v
    };
    if !u.coverage.payers.is_empty() && !uncovered.is_empty() {
        println!(
            "  {} no contract rates for {}: compared with {} usual rate",
            p.c("2", "·"),
            uncovered
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join(", "),
            if uncovered.len() == 1 {
                "its"
            } else {
                "each one's"
            }
        );
    }
    for name in &u.coverage.unmatched {
        println!(
            "  {} the fee schedule has rates for {name}, but no remittance is from them",
            p.c("33", "!")
        );
    }
    if s.not_compared_lines > 0 {
        println!(
            "  {} {} paid lines ({}) couldn't be compared: no contract rate, and the payer's own rate varies",
            p.c("2", "·"),
            int(s.not_compared_lines),
            fmt_money(s.not_compared_allowed)
        );
    }
    if s.above_lines > 0 {
        println!(
            "  {} {} lines were allowed above the contract ({} more): the fee schedule may be out of date",
            p.c("2", "·"),
            int(s.above_lines),
            fmt_money(s.above_amount)
        );
    }
    if u.claims.is_empty() {
        println!();
        return;
    }
    let show = if all {
        u.claims.len()
    } else {
        u.claims.len().min(8)
    };
    println!(
        "\n  {}",
        p.c(
            "1",
            &if show < u.claims.len() {
                format!("The {show} claims owed the most (--all for every one)")
            } else {
                "Underpaid claims".to_string()
            }
        )
    );
    for c in u.claims.iter().take(show) {
        println!(
            "    {}  {}  {}  paid {}  {}",
            p.c("1", &c.pcn),
            c.payer,
            c.dos.map(|d| d.to_string()).unwrap_or_default(),
            c.remit,
            p.c(
                "33",
                &format!("{} short", payer_drift::detect::fmt_money_cents(c.owed))
            )
        );
        for l in &c.lines {
            let mods = if l.mods.is_empty() {
                String::new()
            } else {
                format!("-{}", l.mods.replace(':', "-"))
            };
            println!("      {}{mods} ×{}: {}", l.code, l.units, l.why(&c.payer));
        }
    }
    println!();
}

/// `MRDN1=180`: a payer's own filing limit.
fn parse_payer_days(s: &str) -> Result<(String, u32), String> {
    let (payer, days) = s
        .split_once('=')
        .ok_or_else(|| format!("expected PAYER_ID=DAYS, got {s:?}"))?;
    let payer = payer.trim();
    let days: u32 = days
        .trim()
        .parse()
        .map_err(|_| format!("{days:?} is not a number of days"))?;
    if payer.is_empty() || !(1..=3650).contains(&days) {
        return Err(format!(
            "expected PAYER_ID=DAYS with 1 to 3650 days, got {s:?}"
        ));
    }
    Ok((payer.to_string(), days))
}

/// Whether two paths name the same file.
fn same_file(a: &std::path::Path, b: &std::path::Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(x), Ok(y)) => x == y,
        _ => false,
    }
}

fn print_fixed(
    results: &[fix::Fixed],
    after: &check::CheckReport,
    target: &dyn Fn(&str) -> PathBuf,
) {
    let p = Paint(std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none());
    let plural = |n: usize, w: &str| format!("{n} {w}{}", if n == 1 { "" } else { "s" });
    for r in results {
        let dest = if r.text.is_empty() {
            "nothing left to send, so no file written".to_string()
        } else {
            format!("written to {}", target(&r.name).display())
        };
        println!("  {}  {}, {dest}", p.c("1", "Routine fixes"), r.name);
        if r.changes.is_empty() {
            println!("      {}", p.c("2", "None to make."));
        }
        for c in &r.changes {
            println!("      {}  {}", p.c("1", &c.claim), c.what);
        }
        for s in &r.skipped {
            println!("      {} {s}", p.c("33", "!"));
        }
        let claims: std::collections::HashSet<&str> =
            r.changes.iter().map(|c| c.claim.as_str()).collect();
        println!(
            "  {} on {} · {} held back · {} left to send\n",
            plural(r.changes.len(), "change"),
            plural(claims.len(), "claim"),
            plural(r.held.len(), "claim"),
            plural(r.claims, "claim"),
        );
    }
    let s = &after.summary;
    let choose: Vec<&check::ClaimCheck> = after
        .claims
        .iter()
        .filter(|c| {
            c.findings
                .iter()
                .chain(c.lines.iter().flat_map(|l| &l.findings))
                .any(|f| !f.fixes.is_empty())
        })
        .collect();
    if !choose.is_empty() {
        println!(
            "  {} have fixes to choose on the dashboard's check page (modifiers, units, lines left off, prior authorizations).",
            plural(choose.len(), "claim")
        );
    }
    println!(
        "  After the fixes: {} likely denied · {} at risk · {} to review · {} clear\n",
        p.c("31", &s.fix.to_string()),
        p.c("33", &s.risk.to_string()),
        p.c("36", &s.review.to_string()),
        p.c("32", &s.clear.to_string()),
    );
}

fn print_check(res: &check::CheckReport, all: bool) {
    let p = Paint(std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none());
    let s = &res.summary;
    let l = &res.learned;
    println!();
    println!(
        "  {}  {} claim{} · {} lines · against {} rule{} and {} recent change{} learned from {} file{}",
        p.c("1", "Claim check"),
        s.claims,
        if s.claims == 1 { "" } else { "s" },
        s.lines,
        l.rules,
        if l.rules == 1 { "" } else { "s" },
        l.changes,
        if l.changes == 1 { "" } else { "s" },
        l.files,
        if l.files == 1 { "" } else { "s" },
    );
    let dated = if res.dated_from == "data_end" {
        format!("dated {}, the end of the demo data", fmt_date(res.as_of))
    } else {
        format!("dated {}", fmt_date(res.as_of))
    };
    let own = res.filing.payer_filing.len();
    let dated = format!(
        "{dated} · {}-day filing limit{}",
        res.filing.filing_days,
        if own > 0 {
            if own == 1 {
                " (1 payer with its own)".to_string()
            } else {
                format!(" ({own} payers with their own)")
            }
        } else {
            String::new()
        }
    );
    let dated = if l.open_sent > 0 {
        format!(
            "{dated} · {} claim{} sent still open{}",
            l.open_sent,
            if l.open_sent == 1 { "" } else { "s" },
            if l.acks {
                ", with their 999s and 277CAs"
            } else {
                ""
            }
        )
    } else {
        dated
    };
    println!("  {}\n", p.c("2", &dated));
    for f in &res.files {
        for w in &f.warnings {
            println!("  {} {}: {w}", p.c("33", "!"), f.name);
        }
    }
    let shown = res
        .claims
        .iter()
        .filter(|c| all || c.status != "clear")
        .collect::<Vec<_>>();
    for c in &shown {
        let (color, label) = match c.status {
            "fix" => ("31", "✕ LIKELY DENIED"),
            "risk" => ("33", "▲ AT RISK"),
            "review" => ("36", "● REVIEW"),
            _ => ("32", "✓ CLEAR"),
        };
        let mut money = format!("{} billed", fmt_money(c.billed));
        if c.at_risk >= 0.5 {
            money.push_str(&format!(" · {} at risk", fmt_money(c.at_risk)));
        }
        println!(
            "  {}  {}  {}  {}  {}",
            p.c(&format!("1;{color}"), label),
            p.c("1", &c.id),
            c.payer,
            c.dos.map(|d| d.to_string()).unwrap_or_default(),
            p.c("2", &money)
        );
        let print_finding = |indent: &str, f: &check::Finding| {
            let mark = match f.severity {
                "fix" => p.c("31", "✕"),
                "risk" => p.c("33", "▲"),
                "note" => p.c("36", "●"),
                _ => p.c("2", "·"),
            };
            println!("{indent}{mark} {}", f.title.trim_end_matches('.'));
            if !f.detail.is_empty() {
                println!("{indent}  {}", p.c("2", &f.detail));
            }
            if !f.action.is_empty() {
                println!("{indent}  {} {}", p.c("32", "Fix:"), f.action);
            }
            if !f.fixes.is_empty() {
                let opts: Vec<String> = f
                    .fixes
                    .iter()
                    .map(|o| {
                        if o.routine {
                            format!("{} {}", o.label, p.c("2", "(--fixed makes it)"))
                        } else {
                            o.label.clone()
                        }
                    })
                    .collect();
                println!("{indent}  {} {}", p.c("34", "Can fix:"), opts.join(" · "));
            }
        };
        for f in &c.findings {
            print_finding("      ", f);
        }
        for ln in c.lines.iter().filter(|ln| !ln.findings.is_empty()) {
            let mods = if ln.mods.is_empty() {
                String::new()
            } else {
                format!("-{}", ln.mods.replace(':', "-"))
            };
            let units = if ln.units == 1.0 {
                String::new()
            } else {
                format!(" ×{}", ln.units)
            };
            println!("      {}", p.c("1", &format!("{}{mods}{units}", ln.code)));
            for f in &ln.findings {
                print_finding("        ", f);
            }
        }
        println!();
    }
    if shown.is_empty() && s.claims > 0 {
        println!(
            "  {} nothing to fix: every claim is clear.\n",
            p.c("32", "✓")
        );
    }
    println!(
        "  {} likely denied · {} at risk · {} to review · {} clear",
        p.c("31", &s.fix.to_string()),
        p.c("33", &s.risk.to_string()),
        p.c("36", &s.review.to_string()),
        p.c("32", &s.clear.to_string()),
    );
    if s.expected > 0.0 {
        println!(
            "  {} of {} expected payment at risk.{}\n",
            fmt_money(s.at_risk),
            fmt_money(s.expected),
            if !all && s.clear > 0 {
                "  Add --all to list the clear claims."
            } else {
                ""
            }
        );
    } else {
        println!();
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Serve {
            source,
            host,
            port,
            worklist,
            no_save,
        } => {
            let ds = load(&source)?;
            let explicit = worklist.is_some();
            let work_path = match worklist {
                Some(p) => Some(p),
                None if no_save => None,
                None => Some(PathBuf::from("payer-drift-worklist.json")),
            };
            let addr: SocketAddr = format!("{host}:{port}")
                .parse()
                .context("invalid --host/--port")?;
            let rt = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()?;
            rt.block_on(server::serve(ds, addr, source.seed, work_path, explicit))?;
        }
        Cmd::Scan { source, json } => {
            let ds = load(&source)?;
            let rep = report::build(&ds, &Config::default());
            if json {
                println!("{}", serde_json::to_string_pretty(&rep)?);
                return Ok(());
            }
            let p =
                Paint(std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none());
            println!();
            println!(
                "  {}  {} file{} · {} claims · {} lines · {} payers",
                p.c("1", "Payer Drift"),
                rep.meta.files,
                if rep.meta.files == 1 { "" } else { "s" },
                rep.meta.claims,
                rep.meta.lines,
                rep.meta.payers
            );
            if let (Some(a), Some(b)) = (rep.meta.first_date, rep.meta.last_date) {
                println!("  {}", p.c("2", &format!("learned from {a} to {b}")));
            }
            println!();
            if rep.drifts.is_empty() {
                println!(
                    "  {} every payer is behaving like its own history.\n",
                    p.c("32", "●")
                );
            }
            for d in &rep.drifts {
                print_drift(&p, d);
            }
            if rep.kpis.active > 0 {
                println!(
                    "  {} active · {} / month at risk · {} delayed in A/R\n",
                    rep.kpis.active,
                    fmt_money(rep.kpis.monthly_at_risk),
                    fmt_money(rep.kpis.ar_delayed)
                );
            }
        }
        Cmd::Rules { source, json } => {
            let ds = load(&source)?;
            let rep = report::build(&ds, &Config::default());
            if json {
                println!("{}", serde_json::to_string_pretty(&rep.rules)?);
                return Ok(());
            }
            let p =
                Paint(std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none());
            println!();
            let book = &rep.rules;
            if book.rules.is_empty() {
                println!(
                    "  {} no payer denies in a pattern strong enough to call a rule.\n",
                    p.c("32", "●")
                );
            }
            for r in &book.rules {
                println!("  {} {}", p.c("36", "◆"), p.c("1", &r.headline));
                let mut facts = format!(
                    "{} of {} matching lines denied ({:.0}%), against {:.1}% of the payer's other lines",
                    r.denied,
                    r.matched,
                    r.rate * 100.0,
                    r.rest.rate * 100.0,
                );
                if let Some(o) = &r.others {
                    facts.push_str(&format!("; {:.0}% at other payers", o.rate * 100.0));
                }
                println!("    {facts}.");
                if let Some(f) = &r.fix {
                    println!(
                        "    {}: {:.0}% denied ({} of {}).",
                        f.label,
                        f.rate * 100.0,
                        f.k,
                        f.n
                    );
                }
                println!("    {} {}", p.c("32", "Fix:"), r.action);
                println!(
                    "    {}\n",
                    p.c(
                        "2",
                        &format!(
                            "{} / month in payments  ·  last seen {}  ·  {} lines in the last 90 days",
                            fmt_money(r.monthly),
                            r.last_seen,
                            r.recent.n
                        )
                    )
                );
            }
            if book.denied_12m > 0.0 {
                println!(
                    "  {} rules explain {} of {} denied in the last 12 months ({:.0}%).\n",
                    book.rules.len(),
                    fmt_money(book.explained_12m),
                    fmt_money(book.denied_12m),
                    book.explained_12m / book.denied_12m * 100.0
                );
            }
        }
        Cmd::Underpaid {
            source,
            contract,
            all,
            json,
            csv,
        } => {
            let mut ds = load(&source)?;
            if !contract.is_empty() {
                if ds.synthetic {
                    ds.contract.clear();
                    ds.files.retain(|f| f.kind != "contract");
                }
                for f in ingest::list_files(&contract)? {
                    let text = String::from_utf8_lossy(&std::fs::read(&f)?).into_owned();
                    let name = f
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("contract.csv");
                    match payer_drift::contract::parse(name, &text) {
                        Ok(parsed) => ds.add_contract(name, text.len(), parsed),
                        Err(e) => anyhow::bail!("{}: {e}", f.display()),
                    }
                }
            }
            let rep = report::build(&ds, &Config::default());
            let u = &rep.underpaid;
            if let Some(path) = &csv {
                std::fs::write(path, underpay::lines_csv(u))?;
                eprintln!(
                    "  wrote {} underpaid lines to {}",
                    u.summary.lines,
                    path.display()
                );
            }
            if json {
                println!("{}", serde_json::to_string_pretty(u)?);
                return Ok(());
            }
            print_underpaid(u, all);
        }
        Cmd::Match {
            source,
            sent,
            all,
            json,
            csv,
        } => {
            let mut ds = load(&source)?;
            if !sent.is_empty() {
                if ds.synthetic {
                    ds.sent.clear();
                    ds.acks.clear();
                    ds.batch_acks.clear();
                    ds.files.retain(|f| !matches!(f.kind, "sent" | "ack"));
                }
                for f in ingest::list_files(&sent)? {
                    let text = String::from_utf8_lossy(&std::fs::read(&f)?).into_owned();
                    let name = f
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("claims.837");
                    if !matches!(
                        ingest::add_text(&mut ds, name, &text),
                        Some(ingest::Format::Sent | ingest::Format::Ack)
                    ) {
                        anyhow::bail!(
                            "{}: not an 837, a claims CSV, a 999 or a 277CA ({})",
                            f.display(),
                            ds.warnings.last().map_or("unreadable", |w| w.as_str())
                        );
                    }
                }
            }
            let rep = report::build(&ds, &Config::default());
            let m = &rep.matching;
            if let Some(path) = &csv {
                std::fs::write(path, matching::claims_csv(m))?;
                eprintln!(
                    "  wrote the lines of {} claims to {}",
                    m.claims.len(),
                    path.display()
                );
            }
            if json {
                println!("{}", serde_json::to_string_pretty(m)?);
                return Ok(());
            }
            print_matching(m, all);
        }
        Cmd::Check {
            claims,
            source,
            all,
            json,
            strict,
            filing_days,
            filing,
            worklist,
            fixed,
        } => {
            if let Some(p) = worklist.as_deref().filter(|p| !p.exists()) {
                anyhow::bail!("no worklist file at {}", p.display());
            }
            let mut limits = match &worklist {
                Some(p) => check::Filing::from(
                    &workstate::WorkState::load(p)
                        .map_err(|e| anyhow::anyhow!("could not read {}: {e}", p.display()))?
                        .settings,
                ),
                None => check::Filing::default(),
            };
            if let Some(d) = filing_days {
                limits.filing_days = d;
            }
            for (payer, d) in filing {
                limits.payer_filing.insert(payer, d);
            }
            let demo_batch = claims.is_empty();
            if demo_batch && !(source.demo || source.data.is_empty()) {
                anyhow::bail!("name the 837 files or claims CSVs to check");
            }
            let ds = load(&source)?;
            let rep = report::build(&ds, &Config::default());
            let learned = check::Learned::new(&ds, &rep);
            let mut texts: Vec<(String, String)> = Vec::new();
            if demo_batch {
                texts.push(("demo-claims.837".into(), synth::demo_claims_837(&ds)));
            }
            for path in &claims {
                let bytes =
                    std::fs::read(path).with_context(|| format!("reading {}", path.display()))?;
                let name = path.file_name().map_or_else(
                    || path.display().to_string(),
                    |n| n.to_string_lossy().into(),
                );
                texts.push((name, String::from_utf8_lossy(&bytes).into_owned()));
            }
            let files: Vec<(&str, &str)> = texts
                .iter()
                .map(|(n, t)| (n.as_str(), t.as_str()))
                .collect();
            let today = chrono::Local::now().date_naive();
            let res = learned.check_with(&files, today, &limits);
            let Some(out) = fixed else {
                if json {
                    println!("{}", serde_json::to_string_pretty(&res)?);
                } else {
                    print_check(&res, all);
                }
                if strict && res.summary.fix + res.summary.risk > 0 {
                    std::process::exit(1);
                }
                return Ok(());
            };
            // Where each corrected file goes, never over a file checked.
            let mut names: Vec<&str> = texts.iter().map(|(n, _)| n.as_str()).collect();
            names.sort_unstable();
            names.dedup();
            if names.len() < texts.len() {
                anyhow::bail!("two of the files have the same name; fix them one at a time");
            }
            let into_dir = texts.len() > 1 || out.is_dir();
            if into_dir {
                std::fs::create_dir_all(&out)
                    .with_context(|| format!("creating {}", out.display()))?;
            }
            let target = |name: &str| {
                if into_dir {
                    out.join(name)
                } else {
                    out.clone()
                }
            };
            for (name, _) in &texts {
                let t = target(name);
                if let Some(src) = claims.iter().find(|c| same_file(c, &t)) {
                    anyhow::bail!(
                        "--fixed would write over {}; name another file",
                        src.display()
                    );
                }
            }
            let routine = fix::routine_edits(&res);
            let mut results = Vec::new();
            let mut after_texts: Vec<(String, String)> = Vec::new();
            for (name, text) in &texts {
                let edits = routine.get(name).cloned().unwrap_or_default();
                let r =
                    fix::apply(name, text, &edits).map_err(|e| anyhow::anyhow!("{name}: {e}"))?;
                if !r.text.is_empty() {
                    std::fs::write(target(name), &r.text)
                        .with_context(|| format!("writing {}", target(name).display()))?;
                    after_texts.push((name.clone(), r.text.clone()));
                }
                results.push(r);
            }
            let after_files: Vec<(&str, &str)> = after_texts
                .iter()
                .map(|(n, t)| (n.as_str(), t.as_str()))
                .collect();
            let after = learned.check_with(&after_files, today, &limits);
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "check": res,
                        "fixed": results,
                        "after": after,
                    }))?
                );
            } else {
                print_check(&res, all);
                print_fixed(&results, &after, &target);
            }
            if strict && after.summary.fix + after.summary.risk > 0 {
                std::process::exit(1);
            }
        }
        Cmd::Export { source, out } => {
            let ds = load(&source)?;
            let rep = report::build(&ds, &Config::default());
            let html = assets::standalone_html(&serde_json::to_string(&rep)?);
            std::fs::write(&out, html).with_context(|| format!("writing {}", out.display()))?;
            println!("wrote {} ({} drifts)", out.display(), rep.drifts.len());
        }
        Cmd::Demo {
            out,
            claims: true,
            seed,
            ..
        } => {
            let out = if out == Path::new("demo-835") {
                PathBuf::from("demo-claims.837")
            } else {
                out
            };
            let ds = synth::demo_dataset(seed);
            std::fs::write(&out, synth::demo_claims_837(&ds))?;
            println!(
                "wrote the demo practice's next {} claims to {}\n  check them with: payer-drift check {} --demo",
                synth::demo_claims(&ds).len(),
                out.display(),
                out.display()
            );
        }
        Cmd::Demo {
            out,
            csv: true,
            seed,
            ..
        } => {
            let out = if out == Path::new("demo-835") {
                PathBuf::from("demo-practice.csv")
            } else {
                out
            };
            let rems: Vec<_> = synth::generate(seed)
                .iter()
                .filter_map(|f| era::parse_835(&f.content).ok())
                .flat_map(|p| p.remittances)
                .collect();
            let text = payer_drift::csv::to_csv(&rems);
            std::fs::write(&out, &text)?;
            println!(
                "wrote {} service lines from the synthetic practice to {}",
                text.lines().count() - 1,
                out.display()
            );
        }
        Cmd::Convert { data, out } => {
            let mut rems = Vec::new();
            let mut files = 0;
            for path in ingest::list_files(&data)? {
                let text = String::from_utf8_lossy(&std::fs::read(&path)?).into_owned();
                if payer_drift::csv::is_template(&text) {
                    continue;
                }
                match era::parse_835(&text) {
                    Ok(p) if !p.remittances.is_empty() => {
                        files += 1;
                        rems.extend(p.remittances);
                    }
                    _ => eprintln!("  skipped {}: not an 835", path.display()),
                }
            }
            let text = payer_drift::csv::to_csv(&rems);
            std::fs::write(&out, &text)?;
            println!(
                "wrote {} service lines from {files} files to {}",
                text.lines().count() - 1,
                out.display()
            );
        }
        Cmd::Template {
            out,
            claims,
            contract,
        } => {
            let (text, default, what) = if contract {
                (
                    payer_drift::contract::TEMPLATE,
                    "fee-schedule-template.csv",
                    "fee schedule",
                )
            } else if claims {
                (
                    payer_drift::claims::TEMPLATE,
                    "claims-template.csv",
                    "claims",
                )
            } else {
                (
                    payer_drift::csv::TEMPLATE,
                    "payer-drift-template.csv",
                    "remittance",
                )
            };
            let out = out.unwrap_or_else(|| PathBuf::from(default));
            std::fs::write(&out, text)?;
            println!("wrote the {what} CSV template to {}", out.display());
        }
        Cmd::Demo {
            out,
            acks: true,
            seed,
            ..
        } => {
            let out = if out == Path::new("demo-835") {
                PathBuf::from("demo-acks")
            } else {
                out
            };
            std::fs::create_dir_all(&out)?;
            let acks = synth::practice(seed).acks;
            for f in &acks {
                std::fs::write(out.join(&f.name), &f.content)?;
            }
            println!(
                "wrote the demo practice's acknowledgments ({}) to {}\n  match them with: payer-drift match --demo --sent {} --sent {}",
                acks.iter()
                    .map(|f| f.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", "),
                out.display(),
                synth::DEMO_SENT_FILE,
                out.display()
            );
        }
        Cmd::Demo {
            out,
            sent: true,
            seed,
            ..
        } => {
            let out = if out == Path::new("demo-835") {
                PathBuf::from(synth::DEMO_SENT_FILE)
            } else {
                out
            };
            let f = synth::practice(seed).sent;
            std::fs::write(&out, &f.content)?;
            println!(
                "wrote every claim the demo practice sent ({} daily batches) to {}\n  match them with: payer-drift match --demo --sent {}",
                f.content.matches("ST*837*").count(),
                out.display(),
                out.display()
            );
        }
        Cmd::Demo {
            out,
            contract: true,
            ..
        } => {
            let out = if out == Path::new("demo-835") {
                PathBuf::from("demo-fee-schedule.csv")
            } else {
                out
            };
            let text = synth::demo_contract_csv();
            std::fs::write(&out, &text)?;
            println!(
                "wrote the demo practice's {} contracted rates to {}\n  check them with: payer-drift underpaid --demo --contract {}",
                text.lines().count() - 1,
                out.display(),
                out.display()
            );
        }
        Cmd::Demo {
            out,
            csv: false,
            seed,
            ..
        } => {
            std::fs::create_dir_all(&out)?;
            let practice = synth::practice(seed);
            for f in &practice.remittances {
                std::fs::write(out.join(&f.name), &f.content)?;
            }
            std::fs::write(
                out.join(synth::DEMO_CONTRACT_FILE),
                synth::demo_contract_csv(),
            )?;
            std::fs::write(out.join(&practice.sent.name), &practice.sent.content)?;
            for f in &practice.acks {
                std::fs::write(out.join(&f.name), &f.content)?;
            }
            println!(
                "wrote {} synthetic 835 files, the practice's fee schedule ({}), the claims it sent ({}) and their 999 and 277CA acknowledgments to {}",
                practice.remittances.len(),
                synth::DEMO_CONTRACT_FILE,
                practice.sent.name,
                out.display()
            );
        }
    }
    Ok(())
}
