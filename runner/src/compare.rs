//! `compare base.json other.json`.

use crate::run::{BenchResult, Results};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(clap::ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Metric {
    /// Wall-clock time of the best run.
    Wall,
    /// User CPU time of the best run (all threads and child processes).
    User,
    /// Peak resident set size of the best run.
    Rss,
}

#[derive(clap::Args)]
pub struct CompareArgs {
    /// The baseline results.
    pub base: PathBuf,
    /// The results to compare against the baseline.
    pub other: PathBuf,
    /// What to compare.
    #[arg(long, value_enum, default_value_t = Metric::Wall)]
    pub metric: Metric,
}

fn load(p: &PathBuf) -> Result<Results, String> {
    let text = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", p.display()))
}

fn value(r: &BenchResult, m: Metric) -> f64 {
    match m {
        Metric::Wall => r.wall_s,
        Metric::User => r.user_s,
        Metric::Rss => r.max_rss_mib,
    }
}

fn geomean(xs: &[f64]) -> f64 {
    (xs.iter().map(|x| x.ln()).sum::<f64>() / xs.len() as f64).exp()
}

pub fn compare(args: &CompareArgs) -> Result<(), String> {
    let base = load(&args.base)?;
    let other = load(&args.other)?;
    let unit = if args.metric == Metric::Rss { "MiB" } else { "s" };
    println!("base:  {} ({})", base.toolchain.spec, base.toolchain.version);
    println!("other: {} ({})", other.toolchain.spec, other.toolchain.version);
    let m = |r: &Results| (r.machine.cpu.clone(), r.machine.logical_cpus, r.machine.memory_gib);
    if m(&base) != m(&other) {
        println!(
            "warning: different machines ({}, {} CPUs, {} GiB vs {}, {} CPUs, {} GiB)",
            base.machine.cpu,
            base.machine.logical_cpus,
            base.machine.memory_gib,
            other.machine.cpu,
            other.machine.logical_cpus,
            other.machine.memory_gib
        );
    }
    println!("ratio = other / base ({}; below 1 means other is better)\n", match args.metric {
        Metric::Wall => "wall time",
        Metric::User => "user time",
        Metric::Rss => "peak RSS",
    });
    let w = base
        .benchmarks
        .iter()
        .map(|b| b.name.len())
        .max()
        .unwrap_or(9)
        .max(9);
    let wc = base
        .benchmarks
        .iter()
        .map(|b| b.category.len())
        .max()
        .unwrap_or(8)
        .max(8);
    println!("{:w$}  {:wc$}  {:>10}  {:>10}  {:>7}", "benchmark", "category", format!("base {unit}"), format!("other {unit}"), "ratio");
    let mut all = vec![];
    let mut per_cat: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    let mut skipped = vec![];
    for b in &base.benchmarks {
        let o = other.benchmarks.iter().find(|o| o.name == b.name);
        match o {
            Some(o) if b.ok && o.ok && value(b, args.metric) > 0.0 => {
                let ratio = value(o, args.metric) / value(b, args.metric);
                println!(
                    "{:w$}  {:wc$}  {:10.2}  {:10.2}  {:7.3}",
                    b.name,
                    b.category,
                    value(b, args.metric),
                    value(o, args.metric),
                    ratio
                );
                all.push(ratio);
                per_cat.entry(b.category.clone()).or_default().push(ratio);
            }
            Some(o) => skipped.push(format!(
                "{} (base {}, other {})",
                b.name,
                if b.ok { "ok" } else { "failed" },
                if o.ok { "ok" } else { "failed" }
            )),
            None => skipped.push(format!("{} (not in other)", b.name)),
        }
    }
    for o in &other.benchmarks {
        if !base.benchmarks.iter().any(|b| b.name == o.name) {
            skipped.push(format!("{} (not in base)", o.name));
        }
    }
    if all.is_empty() {
        return Err("no benchmark succeeded in both files".into());
    }
    if per_cat.len() > 1 {
        println!("\ngeometric mean per category:");
        for (c, rs) in &per_cat {
            println!("  {:wc$}  {:7.3}  ({} program{})", c, geomean(rs), rs.len(), if rs.len() == 1 { "" } else { "s" });
        }
    }
    println!("\ngeometric mean ratio over {} programs: {:.3}", all.len(), geomean(&all));
    if !skipped.is_empty() {
        println!("not compared: {}", skipped.join(", "));
    }
    Ok(())
}
