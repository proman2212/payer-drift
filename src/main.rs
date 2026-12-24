use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use payer_drift::detect::{Config, Drift, fmt_date, fmt_money};
use payer_drift::{assets, check, era, ingest, model::Dataset, report, server, synth, underpay};
use std::io::IsTerminal;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};

#[derive(Parser)]
#[command(
    name = "payer-drift",
    version,
    about = "Learns each payer's normal behavior from 835 remittances and alerts when it changes.",
    after_help = "Examples:\n  payer-drift serve --demo\n  payer-drift serve --data ./remits\n  payer-drift serve --data payments.csv\n  payer-drift scan --data ./remits\n  payer-drift rules --data ./remits\n  payer-drift check claims.837 --data ./remits\n  payer-drift underpaid --data ./remits --contract fees.csv\n  payer-drift template\n  payer-drift export --data ./remits --out report.html"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(clap::Args, Clone)]
struct Source {
    /// 835 files or directories to learn from (searched recursively).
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
        Cmd::Check {
            claims,
            source,
            all,
            json,
            strict,
        } => {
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
            let res = learned.check(&files, chrono::Local::now().date_naive());
            if json {
                println!("{}", serde_json::to_string_pretty(&res)?);
            } else {
                print_check(&res, all);
            }
            if strict && res.summary.fix + res.summary.risk > 0 {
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
            let files = synth::generate(seed);
            for f in &files {
                std::fs::write(out.join(&f.name), &f.content)?;
            }
            std::fs::write(
                out.join(synth::DEMO_CONTRACT_FILE),
                synth::demo_contract_csv(),
            )?;
            println!(
                "wrote {} synthetic 835 files and the practice's fee schedule ({}) to {}",
                files.len(),
                synth::DEMO_CONTRACT_FILE,
                out.display()
            );
        }
    }
    Ok(())
}
