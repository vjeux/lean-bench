//! `run` and `setup`.

use crate::fsutil::{copy_tree, remove_tree, tree_digest};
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
    /// The Mathlib Lake project to use instead of `mathlib/`, for a toolchain that needs
    /// another Mathlib: once for every toolchain, or once per `--toolchain`, in the same order.
    /// The `mathlib/…` programs are then run from the same paths in this directory.
    #[arg(long)]
    pub mathlib_dir: Vec<String>,
    /// Extra argument for `lean` in every timed run of a single-file program (the `core/…` files
    /// run with `lean` and the `mathlib/…` programs), e.g. `--lean-arg=--tstack=1048576`;
    /// repeat it for several. Applies to every toolchain of the run.
    #[arg(long, allow_hyphen_values = true)]
    pub lean_arg: Vec<String>,
    /// Name of each toolchain in the output (the `--out-dir` file name and the progress
    /// lines): once per `--toolchain`, in the same order. Default: the toolchain's short name
    /// (`v4.35.0`, `nightly-2026-12-07`, a directory's name). Needed to run one toolchain
    /// twice, with two Mathlib projects.
    #[arg(long)]
    pub label: Vec<String>,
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
    /// `core/…` file. By default they are read first (untimed), so that the run measures Lean
    /// rather than the disk.
    #[arg(long)]
    pub no_warm: bool,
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
    /// The Mathlib Lake project the `mathlib/…` programs ran in, if not `mathlib/`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mathlib_dir: Option<String>,
    /// Extra arguments given to `lean` in the timed runs (`run --lean-arg`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lean_args: Vec<String>,
    /// Whether the toolchain's `.olean` files were read before each timed run of a `core/…` file
    /// (`run --no-warm` turns it off; results without this field predate it).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub warm_oleans: bool,
    /// Wall time of the whole `run` command after setup (all runs of all benchmarks).
    pub elapsed_s: f64,
    /// Sum of the best wall times of the benchmarks that succeeded.
    pub total_wall_s: f64,
    pub benchmarks: Vec<BenchResult>,
}

const SETUP_TIMEOUT: Duration = Duration::from_secs(8 * 3600);

/// Environment for every child: the toolchain's `bin` first on `PATH`, and no
/// inherited Lean/Lake/elan variables that could redirect it elsewhere.
fn toolchain_env(cmd: &mut Command, tc: &Toolchain) {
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

struct Prepared {
    tc: Toolchain,
    /// Short name of the toolchain (see `toolchain::label`).
    label: String,
    work: PathBuf,
    logs: PathBuf,
    /// The Mathlib Lake project of this toolchain, relative to the suite (`mathlib` by default).
    mathlib_dir: String,
    /// `LEAN_PATH` of the Mathlib Lake project, if a selected benchmark needs it.
    mathlib_lean_path: Option<String>,
    /// Extra arguments for `lean` in timed runs (`--lean-arg`).
    lean_args: Vec<String>,
}

fn prepare(
    suite: &Path,
    tc: Toolchain,
    label: String,
    mathlib_dir: String,
    cache: CacheMode,
    mathlib_from: Option<&Path>,
    benches: &[&Bench],
) -> Result<Prepared, String> {
    eprintln!("lean-bench: toolchain {} ({})", tc.dir.display(), tc.version);
    let work = suite.join("work").join(&tc.id);
    // Logs of one toolchain run with two Mathlib projects must not overwrite each other.
    let logs = if mathlib_dir == "mathlib" { work.join("logs") } else { work.join(format!("logs-{mathlib_dir}")) };
    std::fs::create_dir_all(&logs).map_err(|e| format!("{}: {e}", logs.display()))?;
    let mathlib_lean_path = if benches.iter().any(|b| b.kind == Kind::Mathlib || b.mathlib) {
        let lp = prepare_mathlib(suite, &tc, &work, &logs, &mathlib_dir, cache, mathlib_from)?;
        warm_mathlib(&tc, &work.join(&mathlib_dir), &lp, &logs)?;
        Some(lp)
    } else {
        None
    };
    Ok(Prepared { tc, label, work, logs, mathlib_dir, mathlib_lean_path, lean_args: vec![] })
}

/// One untimed `import Mathlib` per toolchain before any Mathlib program is timed: a toolchain's
/// first import of a module set can do one-time work (slean writes its import image in a child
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
    // A child process may still be writing what the first run left to it (slean's image).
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
    let n = args.toolchain.len();
    let dirs: Vec<String> = match args.mathlib_dir.len() {
        0 => vec!["mathlib".to_string(); n],
        1 => vec![args.mathlib_dir[0].trim_end_matches('/').to_string(); n],
        k if k == n => args.mathlib_dir.iter().map(|d| d.trim_end_matches('/').to_string()).collect(),
        k => return Err(format!("give --mathlib-dir once or once per --toolchain ({n} toolchains, {k} directories)")),
    };
    let needs_mathlib = benches.iter().any(|b| b.kind == Kind::Mathlib || b.mathlib);
    for d in &dirs {
        if needs_mathlib && (d.contains('/') || !suite.join(d).join("lakefile.toml").is_file()) {
            return Err(format!("--mathlib-dir {d}: not a Lake project directory at the top of the suite"));
        }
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
            // The source toolchain uses the Mathlib project of the first toolchain sharing its
            // githash.
            let dir = tcs
                .iter()
                .zip(&dirs)
                .find(|(t, _)| t.githash == ftc.githash)
                .map(|(_, d)| d.clone())
                .unwrap_or_else(|| "mathlib".into());
            let githash = ftc.githash.clone();
            let label = toolchain::label(spec);
            Some((githash, prepare(suite, ftc, label, dir, args.mathlib_cache, None, benches)?))
        }
    };
    let mut preps: Vec<Prepared> = vec![];
    for (((tc, spec), dir), label) in tcs.into_iter().zip(&args.toolchain).zip(dirs).zip(labels(args)?) {
        if let Some(q) = preps.iter().find(|q| q.tc.id == tc.id && q.mathlib_dir == dir) {
            return Err(format!("{spec} is given twice with the Mathlib project {dir} ({} and {label})", q.label));
        }
        if preps.iter().any(|q| q.label == label) {
            return Err(format!("two toolchains have the label {label}; use --label"));
        }
        let p = match &from {
            Some((githash, fp)) if *githash == tc.githash && fp.tc.id != tc.id && fp.mathlib_dir == dir => {
                prepare(suite, tc, label, dir, args.mathlib_cache, Some(&fp.work), benches)?
            }
            _ => prepare(suite, tc, label, dir, args.mathlib_cache, None, benches)?,
        };
        preps.push(Prepared { lean_args: args.lean_arg.clone(), ..p });
    }
    Ok(preps)
}

/// Makes `work/<toolchain>/<mathlib_dir>` a built copy of the suite's Mathlib Lake project
/// `<mathlib_dir>` (Mathlib and the vendored libraries) and returns its `LEAN_PATH`.
fn prepare_mathlib(
    suite: &Path,
    tc: &Toolchain,
    work: &Path,
    logs: &Path,
    mathlib_dir: &str,
    cache: CacheMode,
    mathlib_from: Option<&Path>,
) -> Result<String, String> {
    let src = suite.join(mathlib_dir);
    let ws = work.join(mathlib_dir);
    let stamp_path = ws.join(".lean-bench-ready");
    // Only the project files and the vendored libraries determine what setup builds; the
    // benchmark files under bench/ are run from the suite directory.
    const FILES: [&str; 3] = ["lakefile.toml", "lake-manifest.json", "lean-toolchain"];
    const DIRS: [&str; 1] = ["grh"];
    let mut digest = String::new();
    for f in FILES {
        let p = src.join(f);
        if p.is_file() {
            let bytes = std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?;
            digest.push_str(&format!("{:016x}", crate::fsutil::bytes_digest(&bytes)));
        }
    }
    for d in DIRS {
        if src.join(d).is_dir() {
            digest.push_str(&format!("{:016x}", tree_digest(&src.join(d))?));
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
    let mut has_grh = false;
    for d in DIRS {
        if src.join(d).is_dir() {
            has_grh = true;
            remove_tree(&ws.join(d))?;
            copy_tree(&src.join(d), &ws.join(d))?;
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
            let src_pkgs = from.join(mathlib_dir).join(".lake").join("packages");
            eprintln!("lean-bench: copying Mathlib's packages from {}", src_pkgs.display());
            std::fs::create_dir_all(ws.join(".lake")).map_err(|e| e.to_string())?;
            let mut cmd = Command::new("cp");
            cmd.args(["-a", "--reflink=auto"]).arg(&src_pkgs).arg(&pkgs);
            measure::run_checked(&mut cmd, SETUP_TIMEOUT, &logs.join("setup-mathlib-copy.log"), "copying Mathlib's packages")?;
        }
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
    let build_targets: &[&str] = if has_grh { &["build", "Mathlib", "GRH"] } else { &["build", "Mathlib"] };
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
    Ok(dir)
}

fn build_lake_exe(suite: &Path, p: &Prepared, b: &Bench) -> Result<f64, String> {
    let dir = fresh_project(suite, p, b)?;
    let exe = b.exe.as_deref().unwrap_or_default();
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

/// The file or project of `b` for the toolchain of `p`: `mathlib/…` programs come from the
/// toolchain's Mathlib project directory.
fn bench_path(suite: &Path, p: &Prepared, b: &Bench) -> PathBuf {
    match (b.kind == Kind::Mathlib || b.mathlib, b.path.strip_prefix("mathlib/")) {
        (true, Some(rest)) => suite.join(&p.mathlib_dir).join(rest),
        _ => suite.join(&b.path),
    }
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
            cmd.args(&p.lean_args).args(&b.args).arg(&file).current_dir(p.work.join(&p.mathlib_dir));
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
        Kind::LakeInc | Kind::LspEdit | Kind::CliEdit | Kind::ProofSearch | Kind::MultiClient | Kind::CacheRestore => {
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
    None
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
fn warm_oleans(dir: &Path) {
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

fn measure_once(
    suite: &Path,
    p: &Prepared,
    b: &Bench,
    round: u32,
    timeout: Option<u64>,
    warm: bool,
) -> Result<Sample, (String, String)> {
    let log = p.logs.join(format!("{}.{}.log", log_name(&b.name), round + 1));
    let secs = timeout.unwrap_or(b.timeout_s);
    if warm && matches!(b.kind, Kind::Lean | Kind::LspEdit | Kind::CliEdit | Kind::ProofSearch | Kind::MultiClient | Kind::Tool) && !b.mathlib {
        warm_oleans(&p.tc.dir.join("lib").join("lean"));
    }
    match b.kind {
        Kind::LspEdit => {
            let file = bench_path(suite, p, b);
            let cwd = if b.mathlib { p.work.join(&p.mathlib_dir) } else { file.parent().unwrap_or(suite).to_path_buf() };
            let lp = if b.mathlib { p.mathlib_lean_path.as_deref() } else { None };
            return crate::interactive::run_lsp_edit(&p.tc, &file, &cwd, lp, &p.lean_args, b, secs, &log, toolchain_env)
                .map_err(|e| (format!("run {}: {e}", round + 1), e));
        }
        Kind::CliEdit => {
            let file = bench_path(suite, p, b);
            let scratch = p.work.join("edits").join(format!("{}-{}", log_name(&b.name), round + 1));
            let cwd = if b.mathlib { p.work.join(&p.mathlib_dir) } else { scratch.clone() };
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
            let cwd = if b.mathlib { p.work.join(&p.mathlib_dir) } else { file.parent().unwrap_or(suite).to_path_buf() };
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
        Kind::LakeBuild if b.noop => {
            return lake_build_then_noop(suite, p, b, secs, &log).map_err(|e| (format!("run {}: {e}", round + 1), e));
        }
        Kind::CacheRestore => {
            let scratch = p.work.join("restore").join(format!("{}-{}", log_name(&b.name), round + 1));
            let mathlib_project = p.work.join(&p.mathlib_dir);
            return crate::restore::run_cache_restore(
                &p.tc,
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
    let mut cmd = timed_command(suite, p, b).map_err(|e| (e.clone(), e))?;
    let s = measure::run(&mut cmd, Duration::from_secs(secs), &log).map_err(|e| (e.clone(), e))?;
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

/// The order in which the toolchains run in round `round` (0-based): as given on even rounds,
/// reversed on odd ones. On these machines the second of two back-to-back runs measures about
/// 1.3% fewer cycles (an A/A test of one toolchain against itself), so a fixed order would favor
/// the toolchains listed later; alternating the order gives each position to each toolchain.
fn round_order(n: usize, round: u32) -> Vec<usize> {
    if round % 2 == 0 { (0..n).collect() } else { (0..n).rev().collect() }
}

/// Runs `b` `runs` times with every toolchain, alternating between the toolchains (in reverse
/// order on odd rounds, see [`round_order`]), so that slow drifts of the machine and the position
/// within a round affect them alike.
fn run_bench(suite: &Path, preps: &[Prepared], b: &Bench, runs: u32, timeout: Option<u64>, warm: bool) -> Vec<BenchResult> {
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
        for k in round_order(preps.len(), round) {
            let p = &preps[k];
            if results[k].error.is_some() {
                continue;
            }
            match measure_once(suite, p, b, round, timeout, warm) {
                Ok(s) => {
                    results[k].samples.push(SampleOut {
                        wall_s: s.wall_s,
                        user_s: s.user_s,
                        sys_s: s.sys_s,
                        max_rss_mib: mib(s.max_rss_kb),
                        major_faults: Some(s.major_faults),
                        rss_growth_mib: s.rss_growth_kb.map(|k| (k as f64 / 1024.0 * 10.0).round() / 10.0),
                        rss_settled_growth_mib: s.rss_settled_growth_kb.map(|k| (k as f64 / 1024.0 * 10.0).round() / 10.0),
                    });
                    if best[k].map_or(true, |bs| s.wall_s < bs.wall_s) {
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
            "{:8.2} s  user {:8.2} s  sys {:5.2} s  rss {:7.0} MiB{}{}{}",
            r.wall_s,
            r.user_s,
            r.sys_s,
            r.max_rss_mib,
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
    let uses_mathlib = benches.iter().any(|b| b.kind == Kind::Mathlib || b.mathlib);
    for (i, b) in benches.iter().enumerate() {
        let rs = run_bench(suite, &preps, b, args.runs, args.timeout, !args.no_warm);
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
            mathlib_dir: if uses_mathlib && p.mathlib_dir != "mathlib" { Some(p.mathlib_dir.clone()) } else { None },
            lean_args: p.lean_args.clone(),
            warm_oleans: !args.no_warm,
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
    use super::round_order;

    /// Each toolchain takes each position as often as the others over two rounds, and a
    /// single toolchain always runs alone.
    #[test]
    fn rounds_alternate_the_toolchain_order() {
        assert_eq!(round_order(2, 0), vec![0, 1]);
        assert_eq!(round_order(2, 1), vec![1, 0]);
        assert_eq!(round_order(2, 2), vec![0, 1]);
        assert_eq!(round_order(3, 1), vec![2, 1, 0]);
        assert_eq!(round_order(1, 1), vec![0]);
        assert_eq!(round_order(0, 0), Vec::<usize>::new());
    }
}
