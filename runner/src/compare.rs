//! `compare base.json other.json`: reports both timing (wall/user) and peak memory (RSS).

use crate::run::{BenchResult, Results, ToolchainInfo};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(clap::ValueEnum, Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Metric {
    /// Wall-clock time of the best run (default; peak RSS is always shown alongside).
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
    /// Primary metric to compare (peak RSS is always reported alongside time metrics).
    #[arg(long, value_enum, default_value_t = Metric::Wall)]
    pub metric: Metric,
    /// Also write the comparison as JSON to this file.
    #[arg(long)]
    pub json: Option<PathBuf>,
    /// Compare even if one side always ran after the other (or if nothing says when each ran).
    #[arg(long)]
    pub any_order: bool,
}

/// Which programs of both files don't say that the two sides had the same places in their rounds equally often: a later run is quicker by a few
/// percent, so one side would seem faster by its place alone. A single run of each side can't be turned, and is named, too.
fn unturned(base: &Results, other: &Results) -> Vec<String> {
    let places = |b: &BenchResult| -> Option<Vec<usize>> {
        let mut places: Vec<usize> = b.samples.iter().map(|s| s.place).collect::<Option<_>>()?;
        places.sort_unstable();
        Some(places)
    };
    let both = base.benchmarks.iter().filter(|b| b.ok).filter_map(|b| {
        let o = other.benchmarks.iter().find(|o| o.name == b.name && o.ok)?;
        Some((b, o))
    });
    let turned = |b: &BenchResult, o: &BenchResult| places(b).is_some_and(|p| places(o) == Some(p));
    both.filter(|(b, o)| !turned(b, o)).map(|(b, _)| b.name.clone()).collect()
}

/// The comparison, as written by `--json`.
#[derive(Serialize)]
struct Comparison {
    base_file: String,
    other_file: String,
    base: ToolchainInfo,
    other: ToolchainInfo,
    metric: Metric,
    /// One row per program that succeeded in both files; `ratio` is `other / base`.
    programs: Vec<Row>,
    /// Geometric mean of the ratios per category.
    categories: BTreeMap<String, CategoryMean>,
    /// Geometric mean of all primary metric ratios.
    geomean: f64,
    /// Geometric mean of all peak RSS ratios (`other / base`).
    #[serde(skip_serializing_if = "Option::is_none")]
    rss_geomean: Option<f64>,
    /// The everyday compilation geometric means (time, peak RSS): every program but
    /// `interpreter` and the search/prover harnesses (see [`everyday`]).
    #[serde(skip_serializing_if = "Option::is_none")]
    everyday_geomean: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    everyday_rss_geomean: Option<f64>,
    /// Programs that are missing from a file or failed in one.
    not_compared: Vec<String>,
}

#[derive(Serialize)]
struct Row {
    name: String,
    category: String,
    base: f64,
    other: f64,
    ratio: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    base_rss_mib: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    other_rss_mib: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rss_ratio: Option<f64>,
}

#[derive(Serialize)]
struct CategoryMean {
    geomean: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    rss_geomean: Option<f64>,
    programs: usize,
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

/// Whether a benchmark counts toward the everyday compilation geometric mean: every benchmark but
/// `interpreter` (`#eval` of CPU-heavy programs, where a JIT against an interpreter can give an
/// order of magnitude) and the categories `search` and `prover` (proof-search and prover harnesses,
/// where a server's snapshot and session machinery can do the same). What a developer waits for
/// when building, editing and checking real projects stays in, `native-runtime` included.
pub fn everyday(name: &str, category: &str) -> bool {
    name != "interpreter" && category != "search" && category != "prover"
}

/// The median of a program's per-run worker RSS growth (lsp-edit programs), MiB.
fn median_growth(r: &BenchResult) -> Option<f64> {
    median_of(r.samples.iter().filter_map(|s| s.rss_growth_mib).collect())
}

/// The median of a program's per-run settled worker RSS growth (after the idle pause), MiB.
fn median_settled(r: &BenchResult) -> Option<f64> {
    median_of(r.samples.iter().filter_map(|s| s.rss_settled_growth_mib).collect())
}

fn median_of(mut v: Vec<f64>) -> Option<f64> {
    if v.is_empty() {
        return None;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    Some(v[v.len() / 2])
}

pub fn compare(args: &CompareArgs) -> Result<(), String> {
    let base = load(&args.base)?;
    let other = load(&args.other)?;
    let unturned = unturned(&base, &other);
    if !unturned.is_empty() && !args.any_order {
        let n = unturned.len();
        return Err(format!(
            "{n} of the programs ran without turns ({}{}): a later run in a round is quicker by a few percent. Give `run` both toolchains at once \
             and `--runs` a multiple of how many there are, or say --any-order and keep to differences of 10% or more",
            unturned.iter().take(4).cloned().collect::<Vec<_>>().join(", "),
            if n > 4 { ", …" } else { "" }
        ));
    }
    let show_rss_pair = args.metric != Metric::Rss;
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
    if !unturned.is_empty() {
        println!("note: {} of the programs ran without turns: read nothing into a few percent of time", unturned.len());
    }
    println!(
        "ratio = other / base ({}; below 1 means other is better)\n",
        match args.metric {
            Metric::Wall => "wall time + peak RSS",
            Metric::User => "user time + peak RSS",
            Metric::Rss => "peak RSS",
        }
    );
    let w = base.benchmarks.iter().map(|b| b.name.len()).max().unwrap_or(9).max(9);
    let wc = base.benchmarks.iter().map(|b| b.category.len()).max().unwrap_or(8).max(8);
    if show_rss_pair {
        println!(
            "{:w$}  {:wc$}  {:>9}  {:>9}  {:>7}  {:>9}  {:>9}  {:>7}",
            "benchmark",
            "category",
            format!("base {unit}"),
            format!("other {unit}"),
            "time x",
            "base MiB",
            "other MiB",
            "rss x"
        );
    } else {
        println!(
            "{:w$}  {:wc$}  {:>10}  {:>10}  {:>7}",
            "benchmark",
            "category",
            format!("base {unit}"),
            format!("other {unit}"),
            "ratio"
        );
    }
    let mut rows = vec![];
    let mut per_cat: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    let mut per_cat_rss: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    let mut all_rss_ratios = vec![];
    let mut skipped = vec![];
    for b in &base.benchmarks {
        let o = other.benchmarks.iter().find(|o| o.name == b.name);
        match o {
            Some(o) if b.ok && o.ok && value(b, args.metric) > 0.0 => {
                let ratio = value(o, args.metric) / value(b, args.metric);
                let rss_ratio = if show_rss_pair && b.max_rss_mib > 0.0 && o.max_rss_mib > 0.0 {
                    Some(o.max_rss_mib / b.max_rss_mib)
                } else {
                    None
                };
                if show_rss_pair {
                    let rss_str = rss_ratio
                        .map(|r| format!("{r:7.3}"))
                        .unwrap_or_else(|| "      –".into());
                    println!(
                        "{:w$}  {:wc$}  {:9.2}  {:9.2}  {:7.3}  {:9.0}  {:9.0}  {}",
                        b.name,
                        b.category,
                        value(b, args.metric),
                        value(o, args.metric),
                        ratio,
                        b.max_rss_mib,
                        o.max_rss_mib,
                        rss_str
                    );
                } else {
                    println!(
                        "{:w$}  {:wc$}  {:10.2}  {:10.2}  {:7.3}",
                        b.name,
                        b.category,
                        value(b, args.metric),
                        value(o, args.metric),
                        ratio
                    );
                }
                if let Some(rr) = rss_ratio {
                    per_cat_rss.entry(b.category.clone()).or_default().push(rr);
                    all_rss_ratios.push(rr);
                }
                rows.push(Row {
                    name: b.name.clone(),
                    category: b.category.clone(),
                    base: value(b, args.metric),
                    other: value(o, args.metric),
                    ratio,
                    base_rss_mib: if show_rss_pair { Some(b.max_rss_mib) } else { None },
                    other_rss_mib: if show_rss_pair { Some(o.max_rss_mib) } else { None },
                    rss_ratio,
                });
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
    if rows.is_empty() {
        return Err("no benchmark succeeded in both files".into());
    }
    let ratios: Vec<f64> = rows.iter().map(|r| r.ratio).collect();
    if per_cat.len() > 1 {
        println!("\ngeometric mean per category:");
        for (c, rs) in &per_cat {
            let rss_part = per_cat_rss
                .get(c)
                .filter(|v| !v.is_empty())
                .map(|v| format!("  rss {:7.3}", geomean(v)))
                .unwrap_or_default();
            println!(
                "  {:wc$}  time {:7.3}{}  ({} program{})",
                c,
                geomean(rs),
                rss_part,
                rs.len(),
                if rs.len() == 1 { "" } else { "s" }
            );
        }
    }
    let rss_gm = if !all_rss_ratios.is_empty() {
        Some(geomean(&all_rss_ratios))
    } else {
        None
    };
    if let Some(rgm) = rss_gm {
        println!(
            "\ngeometric mean ratio over {} programs: time {:.3}, peak RSS {:.3}",
            ratios.len(),
            geomean(&ratios),
            rgm
        );
    } else {
        println!("\ngeometric mean ratio over {} programs: {:.3}", ratios.len(), geomean(&ratios));
    }
    let every: Vec<&Row> = rows.iter().filter(|r| everyday(&r.name, &r.category)).collect();
    let every_time: Vec<f64> = every.iter().map(|r| r.ratio).collect();
    let every_rss: Vec<f64> = every.iter().filter_map(|r| r.rss_ratio).collect();
    let everyday_gm = (!every_time.is_empty() && every_time.len() < rows.len()).then(|| geomean(&every_time));
    let everyday_rss_gm = (everyday_gm.is_some() && !every_rss.is_empty()).then(|| geomean(&every_rss));
    if let Some(e) = everyday_gm {
        println!(
            "everyday compilation geometric mean over {} benchmarks (all but interpreter and the search/prover harnesses): time {:.3}{}",
            every_time.len(),
            e,
            everyday_rss_gm.map(|r| format!(", peak RSS {r:.3}")).unwrap_or_default()
        );
    }
    let mut growth_lines = vec![];
    for b in &base.benchmarks {
        let Some(o) = other.benchmarks.iter().find(|o| o.name == b.name) else { continue };
        if let (Some(gb), Some(go)) = (median_growth(b), median_growth(o)) {
            let settled = match (median_settled(b), median_settled(o)) {
                (Some(sb), Some(so)) => format!("   settled: base {sb:+7.0} MiB  other {so:+7.0} MiB"),
                _ => String::new(),
            };
            growth_lines.push(format!("  {:w$}  base {gb:+7.0} MiB  other {go:+7.0} MiB{settled}", b.name));
        }
    }
    if !growth_lines.is_empty() {
        println!("\nfile worker RSS growth over the edits (end minus start, median run):");
        for l in &growth_lines {
            println!("{l}");
        }
    }
    if !skipped.is_empty() {
        println!("not compared: {}", skipped.join(", "));
    }
    if let Some(path) = &args.json {
        let c = Comparison {
            base_file: args.base.display().to_string(),
            other_file: args.other.display().to_string(),
            base: base.toolchain.clone(),
            other: other.toolchain.clone(),
            metric: args.metric,
            programs: rows,
            categories: per_cat
                .iter()
                .map(|(c, rs)| {
                    let rss_geomean = per_cat_rss
                        .get(c)
                        .filter(|v| !v.is_empty())
                        .map(|v| geomean(v));
                    (
                        c.clone(),
                        CategoryMean {
                            geomean: geomean(rs),
                            rss_geomean,
                            programs: rs.len(),
                        },
                    )
                })
                .collect(),
            geomean: geomean(&ratios),
            rss_geomean: rss_gm,
            everyday_geomean: everyday_gm,
            everyday_rss_geomean: everyday_rss_gm,
            not_compared: skipped,
        };
        let json = serde_json::to_string_pretty(&c).map_err(|e| e.to_string())?;
        std::fs::write(path, json + "\n").map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two results compare where each side had each place equally often. One run of each, an order that never turned, and a file that doesn't say when its
    /// runs were are named, and `--any-order` is what compares them.
    #[test]
    fn sides_without_turns_are_not_compared() {
        let of = |places: &[Option<usize>]| -> Results {
            let sample = |p: &Option<usize>| {
                let mut s = serde_json::json!({"wall_s": 1.0, "user_s": 1.0, "sys_s": 0.0, "max_rss_mib": 1.0});
                p.iter().for_each(|p| s["place"] = (*p).into());
                s
            };
            let b = serde_json::json!({"name": "a", "category": "c", "kind": "lean", "ok": true, "wall_s": 1.0, "user_s": 1.0, "sys_s": 0.0,
                "max_rss_mib": 1.0, "samples": places.iter().map(sample).collect::<Vec<_>>()});
            let machine = serde_json::to_value(crate::machine::describe()).unwrap();
            serde_json::from_value(serde_json::json!({"suite": "s", "format": 1, "machine": machine, "started_utc": "", "runs": places.len(),
                "toolchain": {"spec": "t", "dir": "", "version": "", "githash": ""}, "elapsed_s": 1.0, "total_wall_s": 1.0, "benchmarks": [b]})).unwrap()
        };
        let named = |a: &[Option<usize>], b: &[Option<usize>]| unturned(&of(a), &of(b)).len();
        assert_eq!(named(&[Some(0), Some(1)], &[Some(1), Some(0)]), 0);
        assert_eq!(named(&[Some(0), Some(2), Some(1)], &[Some(1), Some(0), Some(2)]), 0);
        assert_eq!(named(&[Some(0)], &[Some(1)]), 1);
        assert_eq!(named(&[Some(0), Some(0)], &[Some(1), Some(1)]), 1);
        assert_eq!(named(&[None, None], &[None, None]), 1);
    }
}
