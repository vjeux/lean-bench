//! `table results.json`: a Markdown table of the suite with the times of a result file.

use crate::manifest;
use crate::run::Results;
use std::path::{Path, PathBuf};

#[derive(clap::Args)]
pub struct TableArgs {
    /// A result file of `lean-bench run`.
    pub results: PathBuf,
}

pub fn table(suite: &Path, args: &TableArgs) -> Result<(), String> {
    let m = manifest::load(suite)?;
    let text = std::fs::read_to_string(&args.results)
        .map_err(|e| format!("{}: {e}", args.results.display()))?;
    let r: Results =
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", args.results.display()))?;
    println!("| Program | Category | What it stresses | Source | Wall (s) | User (s) | Max RSS (MiB) |");
    println!("|---|---|---|---|--:|--:|--:|");
    for b in &m.bench {
        let res = r.benchmarks.iter().find(|x| x.name == b.name);
        let (wall, user, rss) = match res {
            Some(x) if x.ok => (
                format!("{:.1}", x.wall_s),
                format!("{:.1}", x.user_s),
                format!("{:.0}", x.max_rss_mib),
            ),
            Some(_) => ("failed".into(), String::new(), String::new()),
            None => ("–".into(), String::new(), String::new()),
        };
        println!(
            "| [`{}`]({}) | {} | {} | {} | {} | {} | {} |",
            b.name, b.path, b.category, b.description, b.source, wall, user, rss
        );
    }
    let ok: Vec<_> = r.benchmarks.iter().filter(|x| x.ok).collect();
    let max_rss = ok.iter().map(|x| x.max_rss_mib).fold(0.0_f64, f64::max);
    println!(
        "| **total / peak** | | | | **{:.1}** | **{:.1}** | **{:.0}** |",
        ok.iter().map(|x| x.wall_s).sum::<f64>(),
        ok.iter().map(|x| x.user_s).sum::<f64>(),
        max_rss
    );
    Ok(())
}
