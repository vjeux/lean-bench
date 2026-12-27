//! `lean-bench`: times Lean 4 toolchains on the benchmarks under `benchmarks/`.

mod compare;
mod corpus;
mod edits;
mod footprint;
mod fsutil;
mod history;
mod interactive;
mod machine;
mod manifest;
mod matrix;
mod measure;
mod merge;
mod restore;
mod run;
mod table;
mod toolchain;

use clap::{Parser, Subcommand};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "lean-bench",
    version,
    about = "Benchmark Lean 4 toolchains on a fixed set of Lean benchmarks"
)]
struct Cli {
    /// Root of the lean-bench checkout (the directory holding `benchmarks/`).
    /// Defaults to the nearest ancestor of the current directory holding one.
    #[arg(long, global = true)]
    suite: Option<PathBuf>,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Time the benchmarks with a toolchain and write the results as JSON.
    Run(run::RunArgs),
    /// Prepare a toolchain (Mathlib, compiled
    /// executables) without timing anything. `run` does this on its own.
    Setup(run::SetupArgs),
    /// Compare two result files: per-program ratios and geometric means.
    Compare(compare::CompareArgs),
    /// List the benchmarks of the suite.
    List,
    /// Merge result files of one toolchain whose programs ran on different machines.
    Merge(merge::MergeArgs),
    /// Compare many result files with one: a Markdown table, one row per file.
    Matrix(matrix::MatrixArgs),
    /// Print the suite as a Markdown table with the times of a result file.
    Table(table::TableArgs),
    /// Real-world Lean packages built end to end by each toolchain (`corpora/`).
    Corpus(corpus::CorpusArgs),
    /// A project's own commits, each built over the one before (`lake build` after every edit).
    History(history::HistoryArgs),
    /// What each toolchain weighs: on disk, as a download, and its Mathlib's build outputs.
    Footprint(footprint::FootprintArgs),
}

fn find_suite(explicit: Option<PathBuf>) -> Result<PathBuf, String> {
    if let Some(p) = explicit {
        let p = p
            .canonicalize()
            .map_err(|e| format!("--suite {}: {e}", p.display()))?;
        if !p.join(manifest::BENCHMARKS).is_dir() {
            return Err(format!("{} holds no {}/", p.display(), manifest::BENCHMARKS));
        }
        return Ok(p);
    }
    let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
    let mut dir: &Path = &cwd;
    loop {
        if dir.join(manifest::BENCHMARKS).is_dir() && dir.join("runner").is_dir() {
            return Ok(dir.to_path_buf());
        }
        match dir.parent() {
            Some(p) => dir = p,
            None => {
                return Err(
                    "no lean-bench checkout (benchmarks/ and runner/) in the current directory or its ancestors; pass --suite"
                        .to_string(),
                )
            }
        }
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    measure::install_signal_handlers();
    let result = match cli.cmd {
        Cmd::Compare(args) => compare::compare(&args),
        Cmd::Matrix(args) => matrix::matrix(&args),
        Cmd::Merge(args) => merge::merge(find_suite(cli.suite).ok().as_deref(), &args),
        Cmd::History(args) => history::history(&args),
        cmd => find_suite(cli.suite).and_then(|suite| match cmd {
            Cmd::Run(args) => run::run(&suite, &args),
            Cmd::Setup(args) => run::setup(&suite, &args),
            Cmd::List => manifest::list(&suite),
            Cmd::Table(args) => table::table(&suite, &args),
            Cmd::Corpus(args) => corpus::corpus(&suite, &args),
            Cmd::Footprint(args) => footprint::footprint(&suite, &args),
            Cmd::Compare(_) | Cmd::Matrix(_) | Cmd::Merge(_) | Cmd::History(_) => unreachable!(),
        }),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("lean-bench: error: {e}");
            ExitCode::FAILURE
        }
    }
}
