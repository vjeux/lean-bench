//! `merge --out merged.json part1.json part2.json…`: combines result files of the same
//! toolchain whose programs ran on different machines into one.

use crate::run::Results;
use std::path::PathBuf;

#[derive(clap::Args)]
pub struct MergeArgs {
    /// Where to write the merged results.
    #[arg(long)]
    pub out: PathBuf,
    /// The result files to merge: same toolchain, disjoint programs.
    #[arg(required = true)]
    pub parts: Vec<PathBuf>,
}

pub fn merge(suite: Option<&std::path::Path>, args: &MergeArgs) -> Result<(), String> {
    let mut parts = vec![];
    for p in &args.parts {
        let text = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
        let r: Results = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", p.display()))?;
        parts.push((p, r));
    }
    let (first_path, first) = &parts[0];
    let mut merged = first.clone();
    merged.benchmarks.clear();
    for (p, r) in &parts {
        if r.toolchain.githash != first.toolchain.githash || r.toolchain.version != first.toolchain.version {
            return Err(format!(
                "{} is for {} but {} is for {}",
                p.display(),
                r.toolchain.version,
                first_path.display(),
                first.toolchain.version
            ));
        }
        if r.runs != first.runs {
            return Err(format!("{} has {} runs per program, {} has {}", p.display(), r.runs, first_path.display(), first.runs));
        }
        for b in &r.benchmarks {
            if merged.benchmarks.iter().any(|m| m.name == b.name) {
                return Err(format!("{} appears in two of the files", b.name));
            }
            let mut b = b.clone();
            if b.machine.is_none() {
                b.machine = Some(r.machine.clone());
            }
            merged.benchmarks.push(b);
        }
        merged.elapsed_s = merged.elapsed_s.max(r.elapsed_s);
        if r.started_utc < merged.started_utc {
            merged.started_utc = r.started_utc.clone();
        }
    }
    // Programs in the order of bench.toml when the suite is known.
    if let Some(suite) = suite {
        if let Ok(m) = crate::manifest::load(suite) {
            let pos = |n: &str| m.bench.iter().position(|b| b.name == n).unwrap_or(usize::MAX);
            merged.benchmarks.sort_by_key(|b| pos(&b.name));
        }
    }
    merged.total_wall_s = merged.benchmarks.iter().filter(|b| b.ok).map(|b| b.wall_s).sum::<f64>() + 0.0;
    let json = serde_json::to_string_pretty(&merged).map_err(|e| e.to_string())?;
    std::fs::write(&args.out, json + "\n").map_err(|e| format!("{}: {e}", args.out.display()))?;
    Ok(())
}
