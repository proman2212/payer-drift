use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use payer_drift::detect::{Config, Drift, fmt_money};
use payer_drift::{assets, era, ingest, model::Dataset, report, server, synth};
use std::io::IsTerminal;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};

#[derive(Parser)]
#[command(
    name = "payer-drift",
    version,
    about = "Learns each payer's normal behavior from 835 remittances and alerts when it changes.",
    after_help = "Examples:\n  payer-drift serve --demo\n  payer-drift serve --data ./remits\n  payer-drift serve --data payments.csv\n  payer-drift scan --data ./remits\n  payer-drift rules --data ./remits\n  payer-drift template\n  payer-drift export --data ./remits --out report.html"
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
        #[arg(short, long, default_value = "payer-drift-template.csv")]
        out: PathBuf,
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
        Cmd::Export { source, out } => {
            let ds = load(&source)?;
            let rep = report::build(&ds, &Config::default());
            let html = assets::standalone_html(&serde_json::to_string(&rep)?);
            std::fs::write(&out, html).with_context(|| format!("writing {}", out.display()))?;
            println!("wrote {} ({} drifts)", out.display(), rep.drifts.len());
        }
        Cmd::Demo {
            out,
            csv: true,
            seed,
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
        Cmd::Template { out } => {
            std::fs::write(&out, payer_drift::csv::TEMPLATE)?;
            println!("wrote the CSV template to {}", out.display());
        }
        Cmd::Demo {
            out,
            csv: false,
            seed,
        } => {
            std::fs::create_dir_all(&out)?;
            let files = synth::generate(seed);
            for f in &files {
                std::fs::write(out.join(&f.name), &f.content)?;
            }
            println!(
                "wrote {} synthetic 835 files to {}",
                files.len(),
                out.display()
            );
        }
    }
    Ok(())
}
