//! `lean-bench`: times Lean 4 toolchains on the programs listed in `bench.toml`.

mod compare;
mod fsutil;
mod interactive;
mod kernels;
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
    about = "Benchmark Lean 4 toolchains on a fixed set of Lean programs"
)]
struct Cli {
    /// Root of the lean-bench checkout (the directory holding bench.toml).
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
    /// Prepare a toolchain (Mathlib oleans, vendored libraries, compiled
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
    /// Independent Lean kernels (proof checkers) on exports of the programs: export them,
    /// write them as Lean Kernel Arena tests, collect, merge and tabulate the arena's results.
    Kernels(kernels::KernelsArgs),
}

fn find_suite(explicit: Option<PathBuf>) -> Result<PathBuf, String> {
    if let Some(p) = explicit {
        let p = p
            .canonicalize()
            .map_err(|e| format!("--suite {}: {e}", p.display()))?;
        if !p.join("bench.toml").is_file() {
            return Err(format!("{} holds no bench.toml", p.display()));
        }
        return Ok(p);
    }
    let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
    let mut dir: &Path = &cwd;
    loop {
        if dir.join("bench.toml").is_file() {
            return Ok(dir.to_path_buf());
        }
        match dir.parent() {
            Some(p) => dir = p,
            None => {
                return Err(
                    "no bench.toml in the current directory or its ancestors; pass --suite"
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
        Cmd::Kernels(args) => kernels::kernels(find_suite(cli.suite), &args),
        cmd => find_suite(cli.suite).and_then(|suite| match cmd {
            Cmd::Run(args) => run::run(&suite, &args),
            Cmd::Setup(args) => run::setup(&suite, &args),
            Cmd::List => manifest::list(&suite),
            Cmd::Table(args) => table::table(&suite, &args),
            Cmd::Compare(_) | Cmd::Matrix(_) | Cmd::Merge(_) | Cmd::Kernels(_) => unreachable!(),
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
