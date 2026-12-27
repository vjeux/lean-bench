//! `run` and `setup`.

use crate::fsutil::{copy_tree, remove_tree};
use crate::machine::{self, Machine};
use crate::manifest::{self, Bench, Kind};
use crate::measure::{self, Exit, Sample};
use crate::toolchain::{self, Toolchain};
use serde::{Deserialize, Serialize};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

#[derive(clap::ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum CacheMode {
    /// Download Mathlib's prebuilt oleans (`lake exe cache get`), which exist for toolchains with
    /// the githash of a Lean release (and that can build the cache tool); fail otherwise.
    Auto,
    /// Always build Mathlib from source.
    Never,
}

#[derive(clap::Args)]
pub struct SetupArgs {
    /// elan toolchain name (`leanprover/lean4:v4.35.0`, `v4.35.0`, or a name made with
    /// `elan toolchain link`) or path to a toolchain directory holding bin/lean and bin/lake.
    /// Repeat it to run several toolchains; `run` then alternates between them for every
    /// program and run, in the given order on odd-numbered runs and in reverse on even-numbered
    /// ones (so that no toolchain always runs in the same position).
    #[arg(long, required = true)]
    pub toolchain: Vec<String>,
    /// Only consider benchmarks whose name contains one of these substrings.
    #[arg(long)]
    pub filter: Vec<String>,
    /// Skip benchmarks whose name contains one of these substrings.
    #[arg(long)]
    pub exclude: Vec<String>,
    /// Where Mathlib's oleans come from.
    #[arg(long, value_enum, default_value_t = CacheMode::Auto)]
    pub mathlib_cache: CacheMode,
    /// Take Mathlib from this toolchain (prepared first, like any other) for every
    /// toolchain with the same githash, instead of downloading it: for forks built at a
    /// release commit that cannot run Mathlib's cache tool.
    #[arg(long)]
    pub mathlib_from: Option<String>,
    /// Extra argument for `lean` in every timed run of a single-file benchmark (kinds `lean` and
    /// `mathlib`), e.g. `--lean-arg=--tstack=1048576`; repeat it for several. Applies to every
    /// toolchain of the run.
    #[arg(long, allow_hyphen_values = true)]
    pub lean_arg: Vec<String>,
    /// Name of each toolchain in the output (the `--out-dir` file name and the progress
    /// lines): once per `--toolchain`, in the same order. Default: the toolchain's short name
    /// (`v4.35.0`, `nightly-2026-12-07`, a directory's name).
    #[arg(long)]
    pub label: Vec<String>,
    /// `LABEL=DIR`: the cache directory the `cache-restore` benchmarks serve to the toolchain
    /// labelled LABEL (default `LEAN_BENCH_STOCK_CACHE`, `~/.cache/mathlib`: Mathlib's cache).
    #[arg(long)]
    pub restore_dir: Vec<String>,
    /// `LABEL=COMMAND`: how that toolchain fetches the cache before `lake build` (default
    /// `lake exe cache get`; empty when its `lake build` fetches by itself).
    #[arg(long)]
    pub restore_command: Vec<String>,
    /// `LABEL=KEY=VALUE`: the environment of that toolchain's restore, `{url}` standing for the
    /// loopback server's address (default with the default command: `MATHLIB_CACHE_GET_URL={url}`).
    #[arg(long)]
    pub restore_env: Vec<String>,
}

/// The output name of each toolchain of `args` (see `SetupArgs::label`).
fn labels(args: &SetupArgs) -> Result<Vec<String>, String> {
    let n = args.toolchain.len();
    match args.label.len() {
        0 => Ok(args.toolchain.iter().map(|s| toolchain::label(s)).collect()),
        k if k == n => Ok(args.label.clone()),
        k => Err(format!("give --label once per --toolchain ({n} toolchains, {k} labels)")),
    }
}

#[derive(clap::Args)]
pub struct RunArgs {
    #[command(flatten)]
    pub setup: SetupArgs,
    /// Runs per benchmark; the run with the lowest wall time is reported.
    #[arg(long, default_value_t = 1)]
    pub runs: u32,
    /// Where to write the JSON results: one per `--toolchain`, in the same order
    /// (default `results.json` for a single toolchain).
    #[arg(long)]
    pub out: Vec<PathBuf>,
    /// Write the results of each toolchain to `<dir>/<label>.json` instead, where the label
    /// is the version of an elan toolchain (`v4.35.0`, `nightly-2026-12-07`) or the name of a
    /// toolchain directory.
    #[arg(long, conflicts_with = "out")]
    pub out_dir: Option<PathBuf>,
    /// A name for this machine, recorded with every program (see `merge`).
    #[arg(long)]
    pub machine_id: Option<String>,
    /// Per-run timeout in seconds for every program, instead of each program's `timeout_s`.
    #[arg(long)]
    pub timeout: Option<u64>,
    /// Do not read the files `lean` loads from the toolchain's `lib/lean` before each timed run of a
    /// benchmark that needs only Lean core. By default they are read first (untimed), so that the
    /// run measures Lean rather than the disk.
    #[arg(long)]
    pub no_warm: bool,
    /// Start every timed run of every benchmark from an empty home (`HOME` and `XDG_CACHE_HOME`), as
    /// `fresh_home` does for the benchmarks that set it: no run then finds what an earlier one kept
    /// there (a toolchain's caches). Without it, a toolchain's runs share the caller's home.
    #[arg(long)]
    pub fresh_home: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ToolchainInfo {
    pub spec: String,
    pub dir: String,
    pub version: String,
    pub githash: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SampleOut {
    pub wall_s: f64,
    pub user_s: f64,
    pub sys_s: f64,
    pub max_rss_mib: f64,
    /// Major page faults of the run (pages read from disk); absent in results that predate it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub major_faults: Option<u64>,
    /// For an LSP session: the file worker's resident memory after the last edit minus after the
    /// untimed warmup (MiB).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rss_growth_mib: Option<f64>,
    /// The same after the worker sat idle `LEAN_BENCH_SETTLE_MS` (default 6 s) after the last edit (MiB).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rss_settled_growth_mib: Option<f64>,
    /// Linux: the peak anonymous memory of the run's whole process tree (MiB, see
    /// `measure::Sample::peak_anon_kb`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub peak_anon_mib: Option<f64>,
    /// Linux: the peak of its processes' summed proportional set size (MiB).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub peak_pss_mib: Option<f64>,
    /// How long the run waited for background processes the program left running.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leftover_s: Option<f64>,
    /// For a run of several timed steps (`lake-inc`: the no-op build, then each edit's; `lsp-edit`
    /// and `cli-edit`: each edit's), each step's wall time.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub steps_s: Vec<f64>,
    /// With `LEAN_BENCH_PEAK_PROCESSES=1`: the processes at the run's peak anonymous memory.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub peak_processes: Vec<measure::ProcMem>,
    /// The run's place in its round, 0 for the first of the toolchains ([`round_order`]); absent in results that predate it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<usize>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct BenchResult {
    pub name: String,
    pub category: String,
    pub kind: String,
    pub ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// For a failed program, the first error line of its output (or why it was stopped).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_error: Option<String>,
    /// The best run (lowest wall time).
    pub wall_s: f64,
    pub user_s: f64,
    pub sys_s: f64,
    pub max_rss_mib: f64,
    /// Linux: the highest peak anonymous memory of the runs' process trees (MiB).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub peak_anon_mib: Option<f64>,
    /// Linux: the highest peak of the runs' summed proportional set size (MiB).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub peak_pss_mib: Option<f64>,
    /// Every run, in order.
    pub samples: Vec<SampleOut>,
    /// The machine this program ran on (programs of one result file can come from different
    /// machines when results are merged).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<Machine>,
    /// Untimed preparation (the `lake build` of a `lake-exe` benchmark).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub setup_s: Option<f64>,
    /// Whether the toolchain's `.olean` files were read into the page cache before each timed run
    /// (see `run --no-warm`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub warm_oleans: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Results {
    pub suite: String,
    pub format: u32,
    pub toolchain: ToolchainInfo,
    pub machine: Machine,
    pub started_utc: String,
    pub runs: u32,
    /// Extra arguments given to `lean` in the timed runs (`run --lean-arg`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lean_args: Vec<String>,
    /// Whether the toolchain's `.olean` files were read before each timed run of a benchmark that
    /// needs only Lean core (`run --no-warm` turns it off).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub warm_oleans: bool,
    /// Whether every timed run started from an empty home (`run --fresh-home`); a benchmark's own
    /// `fresh_home` is not recorded here.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fresh_home: bool,
    /// Wall time of the whole `run` command after setup (all runs of all benchmarks).
    pub elapsed_s: f64,
    /// Sum of the best wall times of the benchmarks that succeeded.
    pub total_wall_s: f64,
    pub benchmarks: Vec<BenchResult>,
}

const SETUP_TIMEOUT: Duration = Duration::from_secs(8 * 3600);

/// Environment for every child: the toolchain's `bin` first on `PATH`, and no
/// inherited Lean/Lake/elan variables that could redirect it elsewhere.
pub(crate) fn toolchain_env(cmd: &mut Command, tc: &Toolchain) {
    for v in [
        "LEAN_PATH",
        "LEAN_SRC_PATH",
        "LEAN_SYSROOT",
        "LEAN",
        "LEAN_GITHASH",
        "LEAN_CC",
        "LEAN_AR",
        "LAKE",
        "LAKE_HOME",
        "LAKE_OVERRIDE_LEAN",
        "LAKE_ARTIFACT_CACHE",
        "ELAN_TOOLCHAIN",
    ] {
        cmd.env_remove(v);
    }
    let mut path = OsString::from(tc.dir.join("bin"));
    if let Some(p) = std::env::var_os("PATH") {
        path.push(":");
        path.push(p);
    }
    cmd.env("PATH", path);
    for (k, v) in &tc.env {
        cmd.env(k, v);
    }
}

fn select<'a>(benches: &'a [Bench], args: &SetupArgs) -> Vec<&'a Bench> {
    benches
        .iter()
        .filter(|b| args.filter.is_empty() || args.filter.iter().any(|f| b.name.contains(f.as_str())))
        .filter(|b| !args.exclude.iter().any(|f| b.name.contains(f.as_str())))
        .collect()
}

fn log_name(name: &str) -> String {
    name.replace('/', "__")
}

#[derive(Clone)]
struct Prepared {
    tc: Toolchain,
    /// Short name of the toolchain (see `toolchain::label`).
    label: String,
    work: PathBuf,
    logs: PathBuf,
    /// `LEAN_PATH` of the Mathlib Lake project, if a selected benchmark needs it.
    mathlib_lean_path: Option<String>,
    /// Extra arguments for `lean` in timed runs (`--lean-arg`).
    lean_args: Vec<String>,
    /// How it restores a Mathlib project from a remote cache (`cache-restore`).
    restore: crate::restore::RestoreSpec,
}

impl Prepared {
    /// This toolchain's built copy of the suite's Mathlib project (`manifest::MATHLIB_PROJECT`).
    fn mathlib_project(&self) -> PathBuf {
        self.work.join("mathlib")
    }
}

fn prepare(
    suite: &Path,
    tc: Toolchain,
    label: String,
    cache: CacheMode,
    mathlib_from: Option<&Path>,
    benches: &[&Bench],
) -> Result<Prepared, String> {
    eprintln!("lean-bench: toolchain {} ({})", tc.dir.display(), tc.version);
    let work = suite.join("work").join(&tc.id);
    let logs = work.join("logs");
    std::fs::create_dir_all(&logs).map_err(|e| format!("{}: {e}", logs.display()))?;
    let mathlib_lean_path = if benches.iter().any(|b| b.kind == Kind::Mathlib || b.mathlib) {
        let lp = prepare_mathlib(suite, &tc, &work, &logs, cache, mathlib_from)?;
        warm_mathlib(&tc, &work.join("mathlib"), &lp, &logs)?;
        Some(lp)
    } else {
        None
    };
    let restore = crate::restore::RestoreSpec::for_label(&label, &[], &[], &[])?;
    Ok(Prepared { tc, label, work, logs, mathlib_lean_path, lean_args: vec![], restore })
}

/// One untimed `import Mathlib` per toolchain before any Mathlib program is timed: a toolchain's
/// first import of a module set can do one-time work (writing a cache of it, maybe in a child
/// process then, and the next run maps it cold), which is not what a user's runs pay after the
/// first. Stock Lean only reads its `.olean` files into the page cache here.
fn warm_mathlib(tc: &Toolchain, project: &Path, lean_path: &str, logs: &Path) -> Result<(), String> {
    let file = logs.join("warm-mathlib.lean");
    std::fs::write(&file, "import Mathlib\n").map_err(|e| format!("{}: {e}", file.display()))?;
    let mut cmd = Command::new(tc.bin("lean"));
    cmd.arg(&file).current_dir(project);
    toolchain_env(&mut cmd, tc);
    cmd.env("LEAN_PATH", lean_path);
    let log = logs.join("warm-mathlib.log");
    let s = measure::run_checked(&mut cmd, SETUP_TIMEOUT, &log, "untimed `import Mathlib` warm-up")?;
    eprintln!("lean-bench: untimed `import Mathlib` warm-up: {:.1} s", s.wall_s);
    // A child process may still be writing what the first run left to it (such a cache).
    let deadline = std::time::Instant::now() + Duration::from_secs(120);
    let mut cmd2 = Command::new(tc.bin("lean"));
    cmd2.arg(&file).current_dir(project);
    toolchain_env(&mut cmd2, tc);
    cmd2.env("LEAN_PATH", lean_path);
    let s2 = measure::run_checked(&mut cmd2, deadline.saturating_duration_since(std::time::Instant::now()), &log, "second untimed `import Mathlib`")?;
    eprintln!("lean-bench: second untimed `import Mathlib`: {:.1} s", s2.wall_s);
    Ok(())
}

/// Prepares every toolchain of `args`, the `--mathlib-from` one first.
fn prepare_all(suite: &Path, args: &SetupArgs, benches: &[&Bench]) -> Result<Vec<Prepared>, String> {
    let needs_mathlib = benches.iter().any(|b| b.kind == Kind::Mathlib || b.mathlib);
    if needs_mathlib && !suite.join(manifest::MATHLIB_PROJECT).join("lakefile.toml").is_file() {
        return Err(format!("{}: no lakefile.toml", suite.join(manifest::MATHLIB_PROJECT).display()));
    }
    let tcs = args
        .toolchain
        .iter()
        .map(|s| toolchain::resolve(s))
        .collect::<Result<Vec<_>, _>>()?;
    let from = match &args.mathlib_from {
        None => None,
        Some(spec) => {
            let ftc = toolchain::resolve(spec)?;
            if !tcs.iter().any(|t| t.githash == ftc.githash && t.id != ftc.id) {
                return Err(format!("--mathlib-from {spec}: no other toolchain has its githash {}", ftc.githash));
            }
            let githash = ftc.githash.clone();
            let label = toolchain::label(spec);
            Some((githash, prepare(suite, ftc, label, args.mathlib_cache, None, benches)?))
        }
    };
    let mut preps: Vec<Prepared> = vec![];
    for ((tc, spec), label) in tcs.into_iter().zip(&args.toolchain).zip(labels(args)?) {
        if let Some(q) = preps.iter().find(|q| q.tc.id == tc.id) {
            return Err(format!("{spec} is given twice ({} and {label})", q.label));
        }
        if preps.iter().any(|q| q.label == label) {
            return Err(format!("two toolchains have the label {label}; use --label"));
        }
        let p = match &from {
            Some((githash, fp)) if *githash == tc.githash && fp.tc.id != tc.id => {
                prepare(suite, tc, label, args.mathlib_cache, Some(&fp.work), benches)?
            }
            _ => prepare(suite, tc, label, args.mathlib_cache, None, benches)?,
        };
        let restore = crate::restore::RestoreSpec::for_label(&p.label, &args.restore_dir, &args.restore_command, &args.restore_env)?;
        preps.push(Prepared { lean_args: args.lean_arg.clone(), restore, ..p });
    }
    Ok(preps)
}

/// Makes `work/<toolchain>/mathlib` a built copy of the suite's Mathlib Lake project
/// (`manifest::MATHLIB_PROJECT`) and returns its `LEAN_PATH`.
/// Copies `from`'s `lake-manifest.json` into `ws` when `ws` has none (`--mathlib-from`): the
/// manifest pins the packages copied from `from`, so Lake needs no Reservoir lookup to resolve
/// them. A manifest the suite's project brings is kept.
fn copy_missing_manifest(from: &Path, ws: &Path) -> Result<(), String> {
    let dst = ws.join("lake-manifest.json");
    let src = from.join("lake-manifest.json");
    if !dst.is_file() && src.is_file() {
        std::fs::copy(&src, &dst).map_err(|e| format!("copy {} to {}: {e}", src.display(), dst.display()))?;
    }
    Ok(())
}

fn prepare_mathlib(
    suite: &Path,
    tc: &Toolchain,
    work: &Path,
    logs: &Path,
    cache: CacheMode,
    mathlib_from: Option<&Path>,
) -> Result<String, String> {
    let src = suite.join(manifest::MATHLIB_PROJECT);
    let ws = work.join("mathlib");
    let stamp_path = ws.join(".lean-bench-ready");
    // Only the project files determine what setup builds; the benchmark files are run from their
    // folders.
    const FILES: [&str; 3] = ["lakefile.toml", "lake-manifest.json", "lean-toolchain"];
    let mut digest = String::new();
    for f in FILES {
        let p = src.join(f);
        if p.is_file() {
            let bytes = std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?;
            digest.push_str(&format!("{:016x}", crate::fsutil::bytes_digest(&bytes)));
        }
    }
    let stamp_key = format!("{digest} {}", tc.githash);
    if let Ok(stamp) = std::fs::read_to_string(&stamp_path) {
        if let Some((key, lean_path)) = stamp.split_once('\n') {
            if key == stamp_key {
                return Ok(lean_path.trim_end().to_string());
            }
        }
    }
    std::fs::create_dir_all(&ws).map_err(|e| format!("{}: {e}", ws.display()))?;
    for f in FILES {
        if src.join(f).is_file() {
            std::fs::copy(src.join(f), ws.join(f)).map_err(|e| format!("copy {f}: {e}"))?;
        }
    }
    // Mathlib's cache is keyed by the Lean githash: a toolchain with the githash of a Lean
    // release (an elan release, or a fork built at a release commit) gets prebuilt oleans, any
    // other toolchain gets none and Lake builds Mathlib from source below.
    if let Some(from) = mathlib_from {
        // Mathlib built by another toolchain with the same githash: its oleans are valid here
        // (Lean and Lake only check the githash), so copy its packages instead of downloading.
        let pkgs = ws.join(".lake").join("packages");
        if !pkgs.exists() {
            let src_pkgs = from.join("mathlib").join(".lake").join("packages");
            eprintln!("lean-bench: copying Mathlib's packages from {}", src_pkgs.display());
            std::fs::create_dir_all(ws.join(".lake")).map_err(|e| e.to_string())?;
            let mut cmd = Command::new("cp");
            cmd.args(["-a", "--reflink=auto"]).arg(&src_pkgs).arg(&pkgs);
            measure::run_checked(&mut cmd, SETUP_TIMEOUT, &logs.join("setup-mathlib-copy.log"), "copying Mathlib's packages")?;
        }
        // The manifest that pins those packages, when the suite's project has none: without it Lake
        // resolves the requirements from scratch, a Reservoir lookup over the network.
        copy_missing_manifest(&from.join("mathlib"), &ws)?;
    } else if cache == CacheMode::Auto {
        eprintln!("lean-bench: downloading Mathlib oleans (lake exe cache get) in {}", ws.display());
        let log = logs.join("setup-mathlib-cache.log");
        let mut cmd = Command::new(tc.bin("lake"));
        cmd.args(["exe", "cache", "get"]).current_dir(&ws);
        toolchain_env(&mut cmd, tc);
        let s = measure::run(&mut cmd, SETUP_TIMEOUT, &log)?;
        if s.exit != Exit::Code(0) {
            return Err(format!(
                "lake exe cache get failed ({}); log {}:\n{}\n\nIf Mathlib's cache has nothing for this toolchain, or the toolchain cannot build the \
                 cache tool, pass `--mathlib-cache never` to build Mathlib from source with it, or `--mathlib-from <toolchain>` to reuse \
                 Mathlib from a prepared toolchain with the same githash.",
                s.exit,
                log.display(),
                measure::tail(&log, 20)
            ));
        }
    } else {
        eprintln!(
            "lean-bench: building Mathlib from source with this toolchain in {} (this takes long)",
            ws.display()
        );
    }
    let build_targets: &[&str] = &["build", "Mathlib"];
    eprintln!("lean-bench: lake {}", build_targets.join(" "));
    let mut cmd = Command::new(tc.bin("lake"));
    cmd.args(build_targets).current_dir(&ws);
    toolchain_env(&mut cmd, tc);
    let s = measure::run_checked(&mut cmd, SETUP_TIMEOUT, &logs.join("setup-mathlib-build.log"), "lake build Mathlib")?;
    eprintln!("lean-bench: Mathlib project ready ({:.0} s)", s.wall_s);
    let out = {
        let mut cmd = Command::new(tc.bin("lake"));
        cmd.args(["env", "printenv", "LEAN_PATH"]).current_dir(&ws);
        toolchain_env(&mut cmd, tc);
        cmd.output().map_err(|e| format!("lake env printenv LEAN_PATH: {e}"))?
    };
    if !out.status.success() {
        return Err(format!(
            "lake env printenv LEAN_PATH failed: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    let lean_path = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if lean_path.is_empty() {
        return Err("lake env printed an empty LEAN_PATH".into());
    }
    std::fs::write(&stamp_path, format!("{stamp_key}\n{lean_path}\n"))
        .map_err(|e| format!("{}: {e}", stamp_path.display()))?;
    Ok(lean_path)
}

pub fn setup(suite: &Path, args: &SetupArgs) -> Result<(), String> {
    let m = manifest::load(suite)?;
    let benches = select(&m.bench, args);
    for p in prepare_all(suite, args, &benches)? {
        for b in benches.iter().filter(|b| b.kind == Kind::LakeExe) {
            let s = build_lake_exe(suite, &p, b)?;
            eprintln!("lean-bench: built {} ({:.1} s)", b.name, s);
        }
        eprintln!("lean-bench: setup done in {}", p.work.display());
    }
    Ok(())
}

/// Fresh copy of a benchmark's Lake project under the work directory.
fn fresh_project(suite: &Path, p: &Prepared, b: &Bench) -> Result<PathBuf, String> {
    let dir = p.work.join("projects").join(log_name(&b.name));
    remove_tree(&dir)?;
    copy_tree(&suite.join(&b.path), &dir)?;
    if b.mathlib {
        // A project requiring Mathlib requires it, and every package of its closure, by path
        // under `mathlib-packages` (its lakefile and lake-manifest.json say so): the packages of the
        // toolchain's built Mathlib project, so that nothing is fetched or rebuilt.
        let packages = p.mathlib_project().join(".lake").join("packages");
        std::os::unix::fs::symlink(&packages, dir.join(MATHLIB_PACKAGES))
            .map_err(|e| format!("{}: {e}", dir.join(MATHLIB_PACKAGES).display()))?;
    }
    Ok(dir)
}

/// The program `exe` of the Lake package at `repo`@`rev` (a `repl` benchmark), fetched (its commit
/// alone) and built by the toolchain's Lake once, under `work/<toolchain>/programs/`.
fn built_program(p: &Prepared, b: &Bench) -> Result<PathBuf, String> {
    let (repo, rev, exe) = (b.repo.as_deref().unwrap_or(""), b.rev.as_deref().unwrap_or(""), b.exe.as_deref().unwrap_or(""));
    let name = repo.trim_end_matches('/').rsplit('/').next().unwrap_or("program");
    let dir = p.work.join("programs").join(format!("{name}@{}", &rev[..12.min(rev.len())]));
    let bin = dir.join(".lake").join("build").join("bin").join(exe);
    let stamp = dir.join(".lean-bench-built");
    if bin.is_file() && std::fs::read_to_string(&stamp).is_ok_and(|s| s.trim() == rev) {
        return Ok(bin);
    }
    let logs = &p.logs;
    if !dir.join(".git").is_dir() || std::fs::read_to_string(dir.join(".lean-bench-rev")).map_or(true, |s| s.trim() != rev) {
        remove_tree(&dir)?;
        std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let log = logs.join(format!("fetch-{name}.log"));
        for args in [
            vec!["init", "--quiet"],
            vec!["remote", "add", "origin", repo],
            vec!["fetch", "--quiet", "--depth", "1", "origin", rev],
            vec!["checkout", "--quiet", "--detach", "FETCH_HEAD"],
        ] {
            let mut cmd = Command::new("git");
            cmd.args(&args).current_dir(&dir);
            measure::run_checked(&mut cmd, SETUP_TIMEOUT, &log, &format!("git {}", args.join(" ")))?;
        }
        std::fs::write(dir.join(".lean-bench-rev"), rev).map_err(|e| e.to_string())?;
    }
    let mut cmd = Command::new(p.tc.bin("lake"));
    cmd.args(["build", exe]).current_dir(&dir);
    toolchain_env(&mut cmd, &p.tc);
    let s = measure::run_checked(&mut cmd, SETUP_TIMEOUT, &logs.join(format!("build-{name}.log")), &format!("lake build {exe}"))?;
    eprintln!("lean-bench: built {name}'s {exe} ({:.0} s)", s.wall_s);
    if !bin.is_file() {
        return Err(format!("lake build {exe} made no {}", bin.display()));
    }
    std::fs::write(&stamp, rev).map_err(|e| e.to_string())?;
    Ok(bin)
}

/// In a Lake benchmark with `mathlib = true`: the directory its lakefile and lake-manifest.json
/// find Mathlib's packages in (a link to the toolchain's built Mathlib project's packages).
const MATHLIB_PACKAGES: &str = "mathlib-packages";

fn build_lake_exe(suite: &Path, p: &Prepared, b: &Bench) -> Result<f64, String> {
    let dir = fresh_project(suite, p, b)?;
    let exe = b.exe.as_deref().unwrap_or_default();
    // For a machine without a network: the packages that the project's manifest pins, checked out before, where
    // `lake env true` would clone them.
    if let Some(seeds) = std::env::var_os("LEAN_BENCH_SEEDS") {
        let from = PathBuf::from(seeds).join(&b.name);
        if from.is_dir() {
            let to = dir.join(".lake").join("packages");
            std::fs::create_dir_all(&to).map_err(|e| format!("{}: {e}", to.display()))?;
            let mut cp = Command::new("cp");
            cp.arg("-a").arg(from.join(".")).arg(&to);
            measure::run_checked(&mut cp, SETUP_TIMEOUT, &p.logs.join("seeds.log"), "copying the seeds")?;
        }
    }
    // The project's dependencies (the packages its lake-manifest.json pins) are fetched first, so
    // that the build's time is the build's alone.
    let mut fetch = Command::new(p.tc.bin("lake"));
    fetch.args(["env", "true"]).current_dir(&dir);
    toolchain_env(&mut fetch, &p.tc);
    let fetch_log = p.logs.join(format!("{}.fetch.log", log_name(&b.name)));
    measure::run_checked(&mut fetch, SETUP_TIMEOUT, &fetch_log, &format!("lake env true for {}", b.name))?;
    let mut cmd = Command::new(p.tc.bin("lake"));
    cmd.args(["build", exe]).current_dir(&dir);
    toolchain_env(&mut cmd, &p.tc);
    let log = p.logs.join(format!("{}.build.log", log_name(&b.name)));
    let s = measure::run_checked(&mut cmd, SETUP_TIMEOUT, &log, &format!("lake build {exe} for {}", b.name))?;
    Ok(s.wall_s)
}

/// A `lake-build` benchmark with `noop`: a cold `lake build` in a fresh copy of the project, then
/// a no-op `lake build` there, both timed and summed (peak RSS: the larger).
fn lake_build_then_noop(suite: &Path, p: &Prepared, b: &Bench, secs: u64, log: &Path) -> Result<Sample, String> {
    let dir = fresh_project(suite, p, b)?;
    let run = |what: &str, log: &Path| -> Result<Sample, String> {
        let mut cmd = Command::new(p.tc.bin("lake"));
        cmd.arg("build").args(&b.args).current_dir(&dir);
        toolchain_env(&mut cmd, &p.tc);
        let s = measure::run(&mut cmd, Duration::from_secs(secs), log)?;
        match s.exit {
            Exit::Code(0) => Ok(s),
            e => Err(format!("{what} lake build: {e}; log {}:\n{}", log.display(), measure::tail(log, 30))),
        }
    };
    let mut total = run("cold", log)?;
    let noop_log = log.with_extension("noop.log");
    let s = run("no-op", &noop_log)?;
    total.wall_s += s.wall_s;
    total.user_s += s.user_s;
    total.sys_s += s.sys_s;
    total.max_rss_kb = total.max_rss_kb.max(s.max_rss_kb);
    total.major_faults += s.major_faults;
    Ok(total)
}

/// The file or project of `b` in the suite.
fn bench_path(suite: &Path, p: &Prepared, b: &Bench) -> PathBuf {
    match b.path.strip_prefix(manifest::MATHLIB_SOURCES) {
        Some(rel) => mathlib_sources(p).join(rel),
        None => suite.join(&b.path),
    }
}

/// The sources of the toolchain's Mathlib, in its prepared Mathlib project.
fn mathlib_sources(p: &Prepared) -> PathBuf {
    p.mathlib_project().join(".lake").join("packages").join("mathlib")
}

/// A file of a benchmark's `files`: relative to its folder, or with `mathlib:`, to the sources of
/// the toolchain's Mathlib.
fn files_path(suite: &Path, p: &Prepared, b: &Bench, f: &str) -> Result<PathBuf, String> {
    let path = match f.strip_prefix(manifest::MATHLIB_SOURCES) {
        Some(rel) => mathlib_sources(p).join(rel),
        None => suite.join(&b.path).join(f),
    };
    if path.is_file() { Ok(path) } else { Err(format!("{}: no such file", path.display())) }
}

/// The command for one timed run (preparing a fresh project copy first for
/// `lake-build`).
fn timed_command(suite: &Path, p: &Prepared, b: &Bench) -> Result<Command, String> {
    let file = bench_path(suite, p, b);
    let mut cmd;
    match b.kind {
        Kind::Lean => {
            cmd = Command::new(p.tc.bin("lean"));
            cmd.args(&p.lean_args).args(&b.args).arg(&file).current_dir(file.parent().unwrap_or(suite));
            toolchain_env(&mut cmd, &p.tc);
        }
        Kind::Mathlib => {
            if !file.is_file() {
                return Err(format!("{}: no such file", file.display()));
            }
            cmd = Command::new(p.tc.bin("lean"));
            cmd.args(&p.lean_args).args(&b.args).arg(&file).current_dir(p.mathlib_project());
            toolchain_env(&mut cmd, &p.tc);
            cmd.env("LEAN_PATH", p.mathlib_lean_path.as_deref().unwrap_or_default());
        }
        Kind::LakeBuild => {
            let dir = fresh_project(suite, p, b)?;
            cmd = Command::new(p.tc.bin("lake"));
            cmd.arg("build").args(&b.args).current_dir(&dir);
            toolchain_env(&mut cmd, &p.tc);
        }
        Kind::LakeExe => {
            let dir = p.work.join("projects").join(log_name(&b.name));
            let exe = dir.join(".lake").join("build").join("bin").join(b.exe.as_deref().unwrap_or_default());
            cmd = Command::new(exe);
            cmd.args(&b.args).current_dir(&dir);
            toolchain_env(&mut cmd, &p.tc);
        }
        Kind::LakeInc | Kind::LspEdit | Kind::CliEdit | Kind::ProofSearch | Kind::MultiClient | Kind::CacheRestore | Kind::LspOpen | Kind::Repl => {
            return Err(format!("{}: handled by interactive runner", b.name));
        }
        Kind::Tool => {
            let tool = b.tool.as_deref().unwrap_or_default();
            cmd = Command::new(p.tc.bin(tool));
            cmd.args(&b.args).current_dir(suite.join(&b.path));
            toolchain_env(&mut cmd, &p.tc);
            if b.mathlib {
                cmd.env("LEAN_PATH", p.mathlib_lean_path.as_deref().unwrap_or_default());
            }
        }
    }
    Ok(cmd)
}

/// The first error line of a log, with the suite directory removed from paths.
fn first_error_line(suite: &Path, log: &Path) -> Option<String> {
    let text = String::from_utf8_lossy(&std::fs::read(log).ok()?).to_string();
    let prefix = format!("{}/", suite.display());
    text.lines()
        .find(|l| l.contains(": error") || l.trim_start().starts_with("error"))
        .map(|l| l.trim().replace(&prefix, ""))
}

/// The first non-empty line of a log, for a crash that printed no error line.
fn first_line(suite: &Path, log: &Path) -> Option<String> {
    let text = String::from_utf8_lossy(&std::fs::read(log).ok()?).to_string();
    let prefix = format!("{}/", suite.display());
    text.lines().map(str::trim).find(|l| !l.is_empty()).map(|l| l.replace(&prefix, ""))
}

/// Why a finished run does not count, if it does not: the full explanation and a one-line
/// summary.
fn check_run(suite: &Path, b: &Bench, s: &Sample, log: &Path) -> Option<(String, String)> {
    if s.exit != Exit::Code(0) {
        let line = || first_error_line(suite, log).or_else(|| first_line(suite, log));
        let first = match s.exit {
            Exit::Code(_) => line().unwrap_or_else(|| s.exit.to_string()),
            Exit::Signal(_) => match line() {
                Some(l) => format!("{}: {l}", s.exit),
                None => s.exit.to_string(),
            },
            Exit::Timeout => s.exit.to_string(),
        };
        return Some((format!("{}; log {}:\n{}", s.exit, log.display(), measure::tail(log, 30)), first));
    }
    let out = String::from_utf8_lossy(&std::fs::read(log).unwrap_or_default()).to_string();
    if out.contains("declaration uses 'sorry'") || out.contains("declaration uses `sorry`") {
        return Some((format!("the program uses sorry; log {}", log.display()), "declaration uses 'sorry'".into()));
    }
    for e in &b.expect {
        if !out.contains(e.as_str()) {
            return Some((
                format!("expected output {e:?} missing; log {}:\n{}", log.display(), measure::tail(log, 30)),
                format!("expected output {e:?} missing"),
            ));
        }
    }
    if let Some(f) = &b.expect_output {
        let file = suite.join(crate::manifest::BENCHMARKS).join(&b.name).join(f);
        let want = String::from_utf8_lossy(&std::fs::read(&file).unwrap_or_default()).to_string();
        let (got, want) = (cut_measurements(&out), cut_measurements(&want));
        if got != want {
            let line = got
                .lines()
                .zip(want.lines().chain(std::iter::repeat("")))
                .position(|(g, w)| g != w)
                .unwrap_or_else(|| got.lines().count().min(want.lines().count()));
            return Some((
                format!(
                    "the output differs from {} at line {}; log {}:\n{}",
                    file.display(),
                    line + 1,
                    log.display(),
                    measure::tail(log, 30)
                ),
                format!("the output differs from {f} at line {}", line + 1),
            ));
        }
    }
    None
}

/// `text` with each `measurement: NAME ...` line cut to `measurement: NAME ...`: the timings Lean's
/// `tests/compile_bench` programs print, which differ from run to run (its harness cuts them so).
fn cut_measurements(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        match line.strip_prefix("measurement: ") {
            Some(rest) => {
                let name = rest.split_whitespace().next().unwrap_or("");
                out.push_str("measurement: ");
                out.push_str(name);
                out.push_str(" ...");
                if line.ends_with('\n') {
                    out.push('\n');
                }
            }
            None => out.push_str(line),
        }
    }
    out
}

fn mib(kb: u64) -> f64 {
    (kb as f64 / 1024.0 * 10.0).round() / 10.0
}

fn new_result(b: &Bench) -> BenchResult {
    BenchResult {
        name: b.name.clone(),
        category: b.category.clone(),
        kind: b.kind.as_str().to_string(),
        ok: false,
        error: None,
        first_error: None,
        wall_s: 0.0,
        user_s: 0.0,
        sys_s: 0.0,
        max_rss_mib: 0.0,
        peak_anon_mib: None,
        peak_pss_mib: None,
        samples: vec![],
        machine: None,
        setup_s: None,
        warm_oleans: false,
    }
}

/// One timed run of `b` with the toolchain of `p`; the error (full, one line) says why it
/// does not count.

/// Reads the files `lean` loads from `dir` (a toolchain's `lib/lean`): every file but static
/// libraries and `.ilean` files, i.e. the `.olean`, `.olean.server`, `.olean.private` and `.ir`
/// files of every module and `libleanshared.so`, the code `lean` runs. The timed run that follows
/// then finds them in the page cache and measures Lean rather than the disk: with many toolchains
/// alternating, their pages are evicted between two runs of the same toolchain.
pub(crate) fn warm_oleans(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let path = e.path();
        match e.file_type() {
            Ok(t) if t.is_dir() => warm_oleans(&path),
            Ok(t) if t.is_file() && !path.extension().is_some_and(|x| x == "a" || x == "ilean") => {
                if let Ok(mut f) = std::fs::File::open(&path) {
                    let _ = std::io::copy(&mut f, &mut std::io::sink());
                }
            }
            _ => {}
        }
    }
}

/// How `run` times: the options every timed run of it shares.
#[derive(Clone, Copy)]
struct Timing {
    timeout: Option<u64>,
    /// Read the toolchain's `.olean` files first (off with `--no-warm`).
    warm: bool,
    /// `--fresh-home`: every timed run from an empty home, not only those of a benchmark with
    /// `fresh_home`.
    fresh_home: bool,
}

/// `f` with a copy of `p` whose every command gets an empty home (`HOME` and `XDG_CACHE_HOME`) of
/// its own, removed when `f` is done, whether or not it succeeded.
fn in_empty_home<T>(p: &Prepared, name: &str, round: u32, f: impl FnOnce(&Prepared) -> T) -> Result<T, String> {
    let home = p.work.join("homes").join(format!("{}-{}", log_name(name), round + 1));
    remove_tree(&home)?;
    std::fs::create_dir_all(&home).map_err(|e| format!("{}: {e}", home.display()))?;
    let mut q = p.clone();
    // Last, so that they win over a home given as `--toolchain <spec>@HOME=...`.
    q.tc.env.push(("HOME".into(), home.to_string_lossy().into_owned()));
    q.tc.env.push(("XDG_CACHE_HOME".into(), home.join(".cache").to_string_lossy().into_owned()));
    let out = f(&q);
    let _ = remove_tree(&home);
    Ok(out)
}

fn measure_once(suite: &Path, p: &Prepared, b: &Bench, round: u32, how: Timing) -> Result<Sample, (String, String)> {
    if how.fresh_home || b.fresh_home {
        in_empty_home(p, &b.name, round, |q| measure_with(suite, q, b, round, how)).map_err(|e| (e.clone(), e))?
    } else {
        measure_with(suite, p, b, round, how)
    }
}

fn measure_with(suite: &Path, p: &Prepared, b: &Bench, round: u32, how: Timing) -> Result<Sample, (String, String)> {
    let Timing { timeout, warm, .. } = how;
    let log = p.logs.join(format!("{}.{}.log", log_name(&b.name), round + 1));
    let secs = timeout.unwrap_or(b.timeout_s);
    if warm && matches!(b.kind, Kind::Lean | Kind::LspEdit | Kind::CliEdit | Kind::ProofSearch | Kind::MultiClient | Kind::Tool) && !b.mathlib {
        warm_oleans(&p.tc.dir.join("lib").join("lean"));
    }
    match b.kind {
        Kind::LspEdit => {
            let file = bench_path(suite, p, b);
            let cwd = if b.mathlib { p.mathlib_project() } else { file.parent().unwrap_or(suite).to_path_buf() };
            let lp = if b.mathlib { p.mathlib_lean_path.as_deref() } else { None };
            return crate::interactive::run_lsp_edit(&p.tc, &file, &cwd, lp, &p.lean_args, b, secs, &log, toolchain_env)
                .map_err(|e| (format!("run {}: {e}", round + 1), e));
        }
        Kind::CliEdit => {
            let file = bench_path(suite, p, b);
            let scratch = p.work.join("edits").join(format!("{}-{}", log_name(&b.name), round + 1));
            let cwd = if b.mathlib { p.mathlib_project() } else { scratch.clone() };
            let lp = if b.mathlib { p.mathlib_lean_path.as_deref() } else { None };
            return crate::interactive::run_cli_edit(&p.tc, &file, &scratch, &cwd, lp, &p.lean_args, b, secs, &log, toolchain_env)
                .map_err(|e| (format!("run {}: {e}", round + 1), e));
        }
        Kind::LakeInc => {
            let dir = fresh_project(suite, p, b).map_err(|e| (e.clone(), e))?;
            return crate::interactive::run_lake_inc(&p.tc, &dir, b, secs, &log, toolchain_env)
                .map_err(|e| (format!("run {}: {e}", round + 1), e));
        }
        Kind::ProofSearch => {
            let file = bench_path(suite, p, b);
            let cwd = if b.mathlib { p.mathlib_project() } else { file.parent().unwrap_or(suite).to_path_buf() };
            let lp = if b.mathlib { p.mathlib_lean_path.as_deref() } else { None };
            return crate::interactive::run_proof_search(&p.tc, &file, &cwd, lp, &p.lean_args, b, secs, &log, toolchain_env)
                .map_err(|e| (format!("run {}: {e}", round + 1), e));
        }
        Kind::MultiClient => {
            let file = bench_path(suite, p, b);
            let scratch = p.work.join("clients").join(format!("{}-{}", log_name(&b.name), round + 1));
            let lp = if b.mathlib { p.mathlib_lean_path.as_deref() } else { None };
            return crate::interactive::run_multi_client(&p.tc, &file, &scratch, lp, &p.lean_args, b, secs, &log, toolchain_env)
                .map_err(|e| (format!("run {}: {e}", round + 1), e));
        }
        Kind::Repl => {
            let exe = built_program(p, b).map_err(|e| (e.clone(), e))?;
            let file = bench_path(suite, p, b);
            let cwd = if b.mathlib { p.mathlib_project() } else { file.parent().unwrap_or(suite).to_path_buf() };
            let lp = if b.mathlib { p.mathlib_lean_path.as_deref() } else { None };
            return crate::interactive::run_repl(&p.tc, &exe, &file, &cwd, lp, b, secs, &log, toolchain_env)
                .map_err(|e| (format!("run {}: {e}", round + 1), e));
        }
        Kind::LspOpen => {
            let file = bench_path(suite, p, b);
            let scratch = p.work.join("open").join(format!("{}-{}", log_name(&b.name), round + 1));
            let cwd = if b.mathlib { p.mathlib_project() } else { scratch.clone() };
            let lp = if b.mathlib { p.mathlib_lean_path.as_deref() } else { None };
            return crate::interactive::run_lsp_open(&p.tc, &file, &scratch, &cwd, lp, &p.lean_args, b, secs, &log, toolchain_env)
                .map_err(|e| (format!("run {}: {e}", round + 1), e));
        }
        Kind::LakeBuild if b.noop => {
            return lake_build_then_noop(suite, p, b, secs, &log).map_err(|e| (format!("run {}: {e}", round + 1), e));
        }
        Kind::CacheRestore => {
            let scratch = p.work.join("restore").join(format!("{}-{}", log_name(&b.name), round + 1));
            let mathlib_project = p.mathlib_project();
            return crate::restore::run_cache_restore(
                &p.tc,
                &p.restore,
                &suite.join(&b.path),
                &mathlib_project,
                &scratch,
                b,
                secs,
                &log,
                toolchain_env,
            )
            .map_err(|e| (format!("run {}: {e}", round + 1), e));
        }
        _ => {}
    }
    let s = if b.files.is_empty() {
        let mut cmd = timed_command(suite, p, b).map_err(|e| (e.clone(), e))?;
        cmd.envs(&b.env);
        measure::run(&mut cmd, Duration::from_secs(secs), &log).map_err(|e| (e.clone(), e))?
    } else {
        // Each file by a `lean` of its own, in order: their times add up, their memory peaks do not.
        let mut total = Sample::zero();
        let deadline = Instant::now() + Duration::from_secs(secs);
        // The run's log holds every file's output, in order, for the checks below.
        let mut all = std::fs::File::create(&log).map_err(|e| (format!("{}: {e}", log.display()), e.to_string()))?;
        for (k, f) in b.files.iter().enumerate() {
            let file = files_path(suite, p, b, f).map_err(|e| (e.clone(), e))?;
            let mut cmd = Command::new(p.tc.bin("lean"));
            cmd.args(&p.lean_args).args(&b.args).arg(&file);
            toolchain_env(&mut cmd, &p.tc);
            if b.kind == Kind::Mathlib {
                cmd.current_dir(p.mathlib_project()).env("LEAN_PATH", p.mathlib_lean_path.as_deref().unwrap_or_default());
            } else {
                cmd.current_dir(file.parent().unwrap_or(suite));
            }
            let flog = p.logs.join(format!("{}.{}.{}.log", log_name(&b.name), round + 1, k + 1));
            let left = deadline.saturating_duration_since(Instant::now());
            let one = measure::run(&mut cmd, left, &flog).map_err(|e| (e.clone(), e))?;
            let _ = std::io::copy(&mut std::fs::File::open(&flog).map_err(|e| (e.to_string(), e.to_string()))?, &mut all);
            total.wall_s += one.wall_s;
            total.user_s += one.user_s;
            total.sys_s += one.sys_s;
            total.max_rss_kb = total.max_rss_kb.max(one.max_rss_kb);
            total.major_faults += one.major_faults;
            total.max_peaks(&one);
            if one.exit != Exit::Code(0) {
                total.exit = one.exit;
                break;
            }
        }
        total
    };
    if s.exit == Exit::Timeout {
        return Err((
            format!("run {}: timed out after {secs} s; log {}", round + 1, log.display()),
            format!("timed out after {secs} s"),
        ));
    }
    match check_run(suite, b, &s, &log) {
        Some((e, first)) => Err((format!("run {}: {e}", round + 1), first)),
        None => Ok(s),
    }
}

/// The toolchains' places in a round, by their numbers: as given in the first one, and turned by one in each after it, so that with as many rounds as
/// toolchains, or a multiple, each has had each place equally often. A later run is quicker: the second of two back-to-back runs of one toolchain
/// measures about 1.3% fewer cycles, and with three toolchains in a fixed order a program that took as long as before seemed 6% slower.
fn round_order(n: usize, round: u32) -> Vec<usize> {
    (0..n).map(|place| (place + round as usize) % n).collect()
}

/// Runs `b` `runs` times with every toolchain, one run of each per round (in the order of [`round_order`]), so that slow drifts of the machine and the
/// place within a round affect them alike.
fn run_bench(suite: &Path, preps: &[Prepared], b: &Bench, runs: u32, how: Timing) -> Vec<BenchResult> {
    let mut results: Vec<BenchResult> = preps.iter().map(|_| new_result(b)).collect();
    let mut best: Vec<Option<Sample>> = vec![None; preps.len()];
    if b.kind == Kind::LakeExe {
        for (p, r) in preps.iter().zip(results.iter_mut()) {
            match build_lake_exe(suite, p, b) {
                Ok(s) => r.setup_s = Some(s),
                Err(e) => {
                    r.first_error = Some(e.lines().next().unwrap_or("").to_string());
                    r.error = Some(e);
                }
            }
        }
    }
    for round in 0..runs {
        for (place, k) in round_order(preps.len(), round).into_iter().enumerate() {
            let p = &preps[k];
            if results[k].error.is_some() {
                continue;
            }
            match measure_once(suite, p, b, round, how) {
                Ok(s) => {
                    results[k].samples.push(SampleOut {
                        wall_s: s.wall_s,
                        user_s: s.user_s,
                        sys_s: s.sys_s,
                        max_rss_mib: mib(s.max_rss_kb),
                        major_faults: Some(s.major_faults),
                        rss_growth_mib: s.rss_growth_kb.map(|k| (k as f64 / 1024.0 * 10.0).round() / 10.0),
                        rss_settled_growth_mib: s.rss_settled_growth_kb.map(|k| (k as f64 / 1024.0 * 10.0).round() / 10.0),
                        peak_anon_mib: s.peak_anon_kb.map(mib),
                        peak_pss_mib: s.peak_pss_kb.map(mib),
                        leftover_s: s.leftover_s,
                        steps_s: s.steps_s.clone(),
                        peak_processes: s.peak_processes.clone(),
                        place: Some(place),
                    });
                    if best[k].as_ref().map_or(true, |bs| s.wall_s < bs.wall_s) {
                        best[k] = Some(s);
                    }
                }
                Err((e, first)) => {
                    results[k].error = Some(e);
                    results[k].first_error = Some(first);
                }
            }
        }
    }
    for (r, s) in results.iter_mut().zip(best) {
        if let (None, Some(s)) = (&r.error, s) {
            r.ok = true;
            r.wall_s = s.wall_s;
            r.user_s = s.user_s;
            r.sys_s = s.sys_s;
            r.max_rss_mib = mib(s.max_rss_kb);
            // Memory is the highest peak of the runs, as wall time is the lowest time.
            let high = |f: fn(&SampleOut) -> Option<f64>| r.samples.iter().filter_map(f).reduce(f64::max);
            r.peak_anon_mib = high(|x| x.peak_anon_mib);
            r.peak_pss_mib = high(|x| x.peak_pss_mib);
        }
    }
    results
}

fn report_line(r: &BenchResult) -> String {
    if r.ok {
        let all: Vec<String> = r.samples.iter().map(|s| format!("{:.2}", s.wall_s)).collect();
        let faults: Vec<String> = r.samples.iter().filter_map(|s| s.major_faults).map(|f| f.to_string()).collect();
        let growth: Vec<String> = r
            .samples
            .iter()
            .filter_map(|s| s.rss_growth_mib.map(|g| match s.rss_settled_growth_mib {
                Some(st) => format!("{g:+.0}/{st:+.0}"),
                None => format!("{g:+.0}"),
            }))
            .collect();
        format!(
            "{:8.2} s  user {:8.2} s  sys {:5.2} s  rss {:7.0} MiB{}{}{}{}",
            r.wall_s,
            r.user_s,
            r.sys_s,
            r.max_rss_mib,
            match (r.peak_anon_mib, r.peak_pss_mib) {
                (Some(a), Some(p)) => format!("  anon {a:7.0} MiB  PSS {p:7.0} MiB"),
                _ => String::new(),
            },
            if r.samples.len() > 1 { format!("  runs [{}]", all.join(", ")) } else { String::new() },
            if faults.is_empty() { String::new() } else { format!("  major faults [{}]", faults.join(", ")) },
            if growth.is_empty() { String::new() } else { format!("  worker RSS growth [{}] MiB (end/settled)", growth.join(", ")) }
        )
    } else {
        format!("FAILED\n{}", r.error.as_deref().unwrap_or(""))
    }
}

pub fn run(suite: &Path, args: &RunArgs) -> Result<(), String> {
    if args.runs == 0 {
        return Err("--runs must be at least 1".into());
    }
    let n = args.setup.toolchain.len();
    let outs: Vec<PathBuf> = if let Some(dir) = &args.out_dir {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let labels = labels(&args.setup)?;
        for (i, l) in labels.iter().enumerate() {
            if labels[..i].contains(l) {
                return Err(format!("two toolchains have the label {l}; use --label or --out"));
            }
        }
        labels.iter().map(|l| dir.join(format!("{l}.json"))).collect()
    } else if args.out.is_empty() && n == 1 {
        vec![PathBuf::from("results.json")]
    } else if args.out.len() == n {
        args.out.clone()
    } else {
        return Err(format!("give one --out per --toolchain ({n} toolchains, {} outputs)", args.out.len()));
    };
    let m = manifest::load(suite)?;
    let benches = select(&m.bench, &args.setup);
    if benches.is_empty() {
        return Err("no benchmark matches --filter and --exclude".into());
    }
    let preps = prepare_all(suite, &args.setup, &benches)?;
    let (_, started_utc) = machine::now_utc();
    let start = Instant::now();
    let mut results: Vec<Vec<BenchResult>> = preps.iter().map(|_| vec![]).collect();
    let width = benches.iter().map(|b| b.name.len()).max().unwrap_or(0);
    let label_width = preps.iter().map(|p| p.label.len()).max().unwrap_or(0);
    let how = Timing { timeout: args.timeout, warm: !args.no_warm, fresh_home: args.fresh_home };
    for (i, b) in benches.iter().enumerate() {
        let rs = run_bench(suite, &preps, b, args.runs, how);
        if n == 1 {
            eprintln!("[{:2}/{}] {:width$} {}", i + 1, benches.len(), b.name, report_line(&rs[0]));
        } else {
            eprintln!("[{:2}/{}] {}", i + 1, benches.len(), b.name);
            for (p, r) in preps.iter().zip(&rs) {
                eprintln!("    {:label_width$}  {}", p.label, report_line(r));
            }
        }
        for (acc, r) in results.iter_mut().zip(rs) {
            acc.push(r);
        }
    }
    let elapsed_s = start.elapsed().as_secs_f64();
    let mut machine = machine::describe();
    machine.id = args.machine_id.clone();
    let mut failed = vec![];
    for ((p, mut rs), out_path) in preps.iter().zip(results).zip(&outs) {
        for r in rs.iter_mut() {
            r.machine = Some(machine.clone());
            r.warm_oleans = !args.no_warm && r.kind == Kind::Lean.as_str();
        }
        let total_wall_s = rs.iter().filter(|r| r.ok).map(|r| r.wall_s).sum::<f64>() + 0.0;
        for r in rs.iter().filter(|r| !r.ok) {
            failed.push(format!("{} with {}", r.name, p.label));
        }
        let out = Results {
            suite: "lean-bench".into(),
            format: 1,
            toolchain: ToolchainInfo {
                spec: p.tc.spec.clone(),
                dir: p.tc.dir.display().to_string(),
                version: p.tc.version.clone(),
                githash: p.tc.githash.clone(),
            },
            machine: machine.clone(),
            started_utc: started_utc.clone(),
            runs: args.runs,
            lean_args: p.lean_args.clone(),
            warm_oleans: !args.no_warm,
            fresh_home: args.fresh_home,
            elapsed_s,
            total_wall_s,
            benchmarks: rs,
        };
        let json = serde_json::to_string_pretty(&out).map_err(|e| e.to_string())?;
        std::fs::write(out_path, json + "\n").map_err(|e| format!("{}: {e}", out_path.display()))?;
        eprintln!(
            "lean-bench: {}: {} benchmarks, sum of best wall times {:.1} s; wrote {}",
            p.label,
            out.benchmarks.len(),
            total_wall_s,
            out_path.display()
        );
    }
    eprintln!("lean-bench: elapsed {elapsed_s:.1} s");
    if !failed.is_empty() {
        return Err(format!("{} program run(s) failed: {}", failed.len(), failed.join(", ")));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `--mathlib-from` gives the new project the prepared project's manifest, which pins the
    /// packages it copies, unless the project has its own.
    #[test]
    fn mathlib_from_copies_a_missing_manifest() {
        let root = std::env::temp_dir().join(format!("lean-bench-manifest-{}", std::process::id()));
        let (from, ws) = (root.join("from"), root.join("ws"));
        std::fs::create_dir_all(&from).unwrap();
        std::fs::create_dir_all(&ws).unwrap();
        std::fs::write(from.join("lake-manifest.json"), "pins").unwrap();
        copy_missing_manifest(&from, &ws).unwrap();
        assert_eq!(std::fs::read_to_string(ws.join("lake-manifest.json")).unwrap(), "pins");
        std::fs::write(ws.join("lake-manifest.json"), "own").unwrap();
        copy_missing_manifest(&from, &ws).unwrap();
        assert_eq!(std::fs::read_to_string(ws.join("lake-manifest.json")).unwrap(), "own");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// `measure_once` runs a benchmark in the caller's home, and with `--fresh-home` in an empty one
    /// that no later run sees. Here `lean` is `env` and the benchmark's file is `env` too, so that a
    /// run logs its own environment.
    #[cfg(unix)]
    #[test]
    fn fresh_home_hides_what_an_earlier_run_kept() {
        let root = std::env::temp_dir().join(format!("lean-bench-home-{}", std::process::id()));
        let (shared, work, bin) = (root.join("shared"), root.join("work"), root.join("tc").join("bin"));
        for d in [&shared, &work.join("logs"), &bin] {
            std::fs::create_dir_all(d).unwrap();
        }
        std::os::unix::fs::symlink("/usr/bin/env", bin.join("lean")).unwrap();
        std::os::unix::fs::symlink("/usr/bin/env", root.join("print-env")).unwrap();
        let mut b: Bench = toml::from_str("category = \"kernel\"\nkind = \"lean\"\nsource = \"test\"\ndescription = \"test\"").unwrap();
        b.name = "print-env".into();
        b.path = "print-env".into();
        let p = Prepared {
            tc: Toolchain {
                spec: "test".into(),
                dir: root.join("tc"),
                version: String::new(),
                githash: String::new(),
                env: vec![
                    ("HOME".into(), shared.to_string_lossy().into_owned()),
                    ("XDG_CACHE_HOME".into(), shared.join(".cache").to_string_lossy().into_owned()),
                ],
                id: "test".into(),
            },
            label: "test".into(),
            logs: work.join("logs"),
            work: work.clone(),
            mathlib_lean_path: None,
            lean_args: vec![],
            restore: crate::restore::RestoreSpec::for_label("test", &[], &[], &[]).unwrap(),
        };
        // Every benchmark goes through `measure_once`: which home a run of it had.
        let home_of = |b: &Bench, fresh_home: bool| {
            let how = Timing { timeout: None, warm: false, fresh_home };
            measure_once(&root, &p, b, 0, how).unwrap();
            let log = std::fs::read_to_string(p.logs.join("print-env.1.log")).unwrap();
            let var = |k: &str| PathBuf::from(log.lines().find_map(|l| l.strip_prefix(k)).unwrap());
            assert_eq!(var("XDG_CACHE_HOME="), var("HOME=").join(".cache"));
            var("HOME=")
        };
        assert_eq!(home_of(&b, false), shared);
        let own = work.join("homes").join("print-env-1");
        assert_eq!(home_of(&b, true), own);
        b.fresh_home = true;
        assert_eq!(home_of(&b, false), own, "a benchmark's own `fresh_home` needs no option");

        // Two runs that each keep a file in their home: only in a shared one is it found again.
        let visit = |q: &Prepared| {
            let home = PathBuf::from(q.tc.env.iter().rev().find(|(k, _)| k == "HOME").unwrap().1.clone());
            let found = home.join("proof").exists();
            std::fs::write(home.join("proof"), "kept").unwrap();
            (home, found)
        };
        assert!(!visit(&p).1);
        assert!(visit(&p).1);
        // The same round twice, as when an interrupted `run` is started again.
        for round in [0, 0, 1] {
            let (home, found) = in_empty_home(&p, "a/b", round, visit).unwrap();
            assert!(!found, "run {round} found what an earlier one kept");
            assert!(!home.exists(), "{} is left behind", home.display());
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The order turns by one each round: with as many rounds as toolchains each has had each place once, and a single toolchain always runs alone.
    #[test]
    fn each_toolchain_gets_each_place() {
        assert_eq!(round_order(3, 0), vec![0, 1, 2]);
        assert_eq!(round_order(3, 1), vec![1, 2, 0]);
        assert_eq!(round_order(1, 1), vec![0]);
        assert_eq!(round_order(0, 0), Vec::<usize>::new());
        for n in 1..6usize {
            for k in 0..n {
                let mut places: Vec<usize> =
                    (0..n as u32).map(|r| round_order(n, r).iter().position(|x| *x == k).unwrap()).collect();
                places.sort();
                assert_eq!(places, (0..n).collect::<Vec<_>>());
            }
        }
    }
}
