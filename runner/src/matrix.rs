//! `matrix base.json other.json…`: a Markdown table of many result files relative to one,
//! for comparing many toolchains (versions as rows, programs as columns).

use crate::run::{BenchResult, Results};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

#[derive(clap::Args)]
pub struct MatrixArgs {
    /// The result file the others are compared with (its row shows absolute times).
    pub base: PathBuf,
    /// The result files to compare, one row each, in this order. Each is labeled by its file
    /// name without `.json`.
    pub files: Vec<PathBuf>,
}

fn load(p: &Path) -> Result<Results, String> {
    let text = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", p.display()))
}

fn label(p: &Path) -> String {
    p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default()
}

fn geomean(xs: &[f64]) -> Option<f64> {
    if xs.is_empty() {
        return None;
    }
    Some((xs.iter().map(|x| x.ln()).sum::<f64>() / xs.len() as f64).exp())
}

fn find<'a>(r: &'a Results, name: &str) -> Option<&'a BenchResult> {
    r.benchmarks.iter().find(|b| b.name == name)
}

fn short(name: &str) -> &str {
    name.split_once('/').map(|(_, s)| s).unwrap_or(name)
}

/// Why a program has no time in a result file.
fn reason(b: Option<&BenchResult>) -> String {
    match b {
        None => "not run".into(),
        Some(b) => b
            .first_error
            .clone()
            .or_else(|| b.error.as_ref().map(|e| e.lines().next().unwrap_or("").to_string()))
            .unwrap_or_else(|| "failed".into()),
    }
}

pub fn matrix(args: &MatrixArgs) -> Result<(), String> {
    let base = load(&args.base)?;
    let base_label = label(&args.base);
    let others: Vec<(String, Results)> = args
        .files
        .iter()
        .map(|f| load(f).map(|r| (label(f), r)))
        .collect::<Result<_, _>>()?;
    // Programs: those of the base file, in its order.
    let programs: Vec<&str> = base.benchmarks.iter().map(|b| b.name.as_str()).collect();
    // Programs that ran in the base and in every file, for the common geometric mean.
    let common: BTreeSet<&str> = programs
        .iter()
        .copied()
        .filter(|p| find(&base, p).is_some_and(|b| b.ok))
        .filter(|p| others.iter().all(|(_, r)| find(r, p).is_some_and(|b| b.ok)))
        .collect();
    let mut head = String::from("| toolchain |");
    let mut rule = String::from("|---|");
    for p in &programs {
        head.push_str(&format!(" {} |", short(p)));
        rule.push_str("--:|");
    }
    head.push_str(&format!(" geomean | geomean of the {} common |", common.len()));
    rule.push_str("--:|--:|");
    println!("{head}\n{rule}");
    let mut row = format!("| {base_label} (s) |");
    for p in &programs {
        match find(&base, p) {
            Some(b) if b.ok => row.push_str(&format!(" {:.1} |", b.wall_s)),
            _ => row.push_str(" ✗ |"),
        }
    }
    row.push_str(" 1 | 1 |");
    println!("{row}");
    let mut notes: Vec<String> = vec![];
    for (l, r) in &others {
        let mut row = format!("| {l} |");
        let mut all = vec![];
        let mut com = vec![];
        for p in &programs {
            let b = find(&base, p).filter(|b| b.ok);
            let o = find(r, p);
            match (b, o) {
                (Some(b), Some(o)) if o.ok => {
                    let ratio = o.wall_s / b.wall_s;
                    all.push(ratio);
                    if common.contains(p) {
                        com.push(ratio);
                    }
                    row.push_str(&format!(" {ratio:.2} |"));
                }
                (_, o) if o.is_none() || o.is_some_and(|o| o.ok) => row.push_str(" – |"),
                (_, o) => {
                    let msg = reason(o);
                    let k = match notes.iter().position(|n| n == &msg) {
                        Some(k) => k,
                        None => {
                            notes.push(msg);
                            notes.len() - 1
                        }
                    };
                    row.push_str(&format!(" ✗{} |", k + 1));
                }
            }
        }
        let fmt = |g: Option<f64>| g.map(|g| format!("{g:.3}")).unwrap_or_else(|| "–".into());
        let n_ok = all.len();
        let g_all = if n_ok < programs.len() { format!("{} ({n_ok})", fmt(geomean(&all))) } else { fmt(geomean(&all)) };
        row.push_str(&format!(" {g_all} | {} |", fmt(geomean(&com))));
        println!("{row}");
    }
    if !notes.is_empty() {
        println!();
        for (k, n) in notes.iter().enumerate() {
            println!("✗{}: `{}`  ", k + 1, n.replace('`', "'"));
        }
    }
    Ok(())
}
