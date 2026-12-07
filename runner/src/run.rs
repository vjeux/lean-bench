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
    /// Try Mathlib's prebuilt oleans (`lake exe cache get`), which exist for toolchains with
    /// the githash of a Lean release; build Mathlib from source if there are none.
    Auto,
    /// Require Mathlib's prebuilt oleans; fail if they cannot be downloaded.
    Always,
    /// Always build Mathlib from source.
    Never,
}

#[derive(clap::Args)]
pub struct SetupArgs {
    /// elan toolchain name (`leanprover/lean4:v4.35.0`, or just `v4.35.0`) or
    /// path to a toolchain directory holding bin/lean and bin/lake.
    #[arg(long)]
    pub toolchain: String,
    /// Only consider benchmarks whose name contains one of these substrings.
    #[arg(long)]
    pub filter: Vec<String>,
    /// Where Mathlib's oleans come from.
    #[arg(long, value_enum, default_value_t = CacheMode::Auto)]
    pub mathlib_cache: CacheMode,
}

#[derive(clap::Args)]
pub struct RunArgs {
    #[command(flatten)]
    pub setup: SetupArgs,
    /// Runs per benchmark; the run with the lowest wall time is reported.
    #[arg(long, default_value_t = 1)]
    pub runs: u32,
    /// Where to write the JSON results.
    #[arg(long, default_value = "results.json")]
    pub out: PathBuf,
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
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct BenchResult {
    pub name: String,
    pub category: String,
    pub kind: String,
    pub ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The best run (lowest wall time).
    pub wall_s: f64,
    pub user_s: f64,
    pub sys_s: f64,
    pub max_rss_mib: f64,
    /// Every run, in order.
    pub samples: Vec<SampleOut>,
    /// Untimed preparation (the `lake build` of a `lake-exe` benchmark).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub setup_s: Option<f64>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Results {
    pub suite: String,
    pub format: u32,
    pub toolchain: ToolchainInfo,
    pub machine: Machine,
    pub started_utc: String,
    pub runs: u32,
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
}

fn select<'a>(benches: &'a [Bench], filter: &[String]) -> Vec<&'a Bench> {
    benches
        .iter()
        .filter(|b| filter.is_empty() || filter.iter().any(|f| b.name.contains(f.as_str())))
        .collect()
}

fn log_name(name: &str) -> String {
    name.replace('/', "__")
}

struct Prepared {
    tc: Toolchain,
    work: PathBuf,
    logs: PathBuf,
    /// `LEAN_PATH` of the Mathlib Lake project, if a selected benchmark needs it.
    mathlib_lean_path: Option<String>,
}

fn prepare(suite: &Path, args: &SetupArgs, benches: &[&Bench]) -> Result<Prepared, String> {
    let tc = toolchain::resolve(&args.toolchain)?;
    eprintln!("lean-bench: toolchain {} ({})", tc.dir.display(), tc.version);
    let work = suite.join("work").join(&tc.id);
    let logs = work.join("logs");
    std::fs::create_dir_all(&logs).map_err(|e| format!("{}: {e}", logs.display()))?;
    let mathlib_lean_path = if benches.iter().any(|b| b.kind == Kind::Mathlib) {
        Some(prepare_mathlib(suite, &tc, &work, &logs, args.mathlib_cache)?)
    } else {
        None
    };
    Ok(Prepared { tc, work, logs, mathlib_lean_path })
}

/// Makes `work/<toolchain>/mathlib` a built copy of the suite's Mathlib Lake
/// project (Mathlib and the vendored libraries) and returns its `LEAN_PATH`.
fn prepare_mathlib(
    suite: &Path,
    tc: &Toolchain,
    work: &Path,
    logs: &Path,
    cache: CacheMode,
) -> Result<String, String> {
    let src = suite.join("mathlib");
    let ws = work.join("mathlib");
    let stamp_path = ws.join(".lean-bench-ready");
    // Only the project files and the vendored libraries determine what setup builds; the
    // benchmark files under bench/ are run from the suite directory.
    const FILES: [&str; 3] = ["lakefile.toml", "lake-manifest.json", "lean-toolchain"];
    const DIRS: [&str; 1] = ["grh"];
    let mut digest = String::new();
    for f in FILES {
        let p = src.join(f);
        let bytes = std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        digest.push_str(&format!("{:016x}", crate::fsutil::bytes_digest(&bytes)));
    }
    for d in DIRS {
        digest.push_str(&format!("{:016x}", tree_digest(&src.join(d))?));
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
        std::fs::copy(src.join(f), ws.join(f)).map_err(|e| format!("copy {f}: {e}"))?;
    }
    for d in DIRS {
        remove_tree(&ws.join(d))?;
        copy_tree(&src.join(d), &ws.join(d))?;
    }
    // Mathlib's cache is keyed by the Lean githash: a toolchain with the githash of a Lean
    // release (an elan release, or a fork built at a release commit) gets prebuilt oleans, any
    // other toolchain gets none and Lake builds Mathlib from source below.
    if cache != CacheMode::Never {
        eprintln!("lean-bench: downloading Mathlib oleans (lake exe cache get) in {}", ws.display());
        let log = logs.join("setup-mathlib-cache.log");
        let mut cmd = Command::new(tc.bin("lake"));
        cmd.args(["exe", "cache", "get"]).current_dir(&ws);
        toolchain_env(&mut cmd, tc);
        let s = measure::run(&mut cmd, SETUP_TIMEOUT, &log)?;
        if s.exit != Exit::Code(0) {
            if cache == CacheMode::Always {
                return Err(format!(
                    "lake exe cache get failed ({}); log {}:\n{}",
                    s.exit,
                    log.display(),
                    measure::tail(&log, 40)
                ));
            }
            eprintln!(
                "lean-bench: no usable Mathlib cache for this toolchain ({}, log {}); Lake builds Mathlib from source",
                s.exit,
                log.display()
            );
        }
    } else {
        eprintln!(
            "lean-bench: building Mathlib from source with this toolchain in {} (this takes long)",
            ws.display()
        );
    }
    eprintln!("lean-bench: lake build Mathlib GRH");
    let mut cmd = Command::new(tc.bin("lake"));
    cmd.args(["build", "Mathlib", "GRH"]).current_dir(&ws);
    toolchain_env(&mut cmd, tc);
    let s = measure::run_checked(&mut cmd, SETUP_TIMEOUT, &logs.join("setup-mathlib-build.log"), "lake build Mathlib GRH")?;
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
    let benches = select(&m.bench, &args.filter);
    let p = prepare(suite, args, &benches)?;
    for b in benches.iter().filter(|b| b.kind == Kind::LakeExe) {
        let s = build_lake_exe(suite, &p, b)?;
        eprintln!("lean-bench: built {} ({:.1} s)", b.name, s);
    }
    eprintln!("lean-bench: setup done in {}", p.work.display());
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

/// The command for one timed run (preparing a fresh project copy first for
/// `lake-build`).
fn timed_command(suite: &Path, p: &Prepared, b: &Bench) -> Result<Command, String> {
    let file = suite.join(&b.path);
    let mut cmd;
    match b.kind {
        Kind::Lean => {
            cmd = Command::new(p.tc.bin("lean"));
            cmd.args(&b.args).arg(&file).current_dir(file.parent().unwrap_or(suite));
            toolchain_env(&mut cmd, &p.tc);
        }
        Kind::Mathlib => {
            cmd = Command::new(p.tc.bin("lean"));
            cmd.args(&b.args).arg(&file).current_dir(p.work.join("mathlib"));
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
    }
    Ok(cmd)
}

/// Why a finished run does not count, if it does not.
fn check_run(b: &Bench, s: &Sample, log: &Path) -> Option<String> {
    if s.exit != Exit::Code(0) {
        return Some(format!("{}; log {}:\n{}", s.exit, log.display(), measure::tail(log, 30)));
    }
    let out = String::from_utf8_lossy(&std::fs::read(log).unwrap_or_default()).to_string();
    if out.contains("declaration uses 'sorry'") || out.contains("declaration uses `sorry`") {
        return Some(format!("the program uses sorry; log {}", log.display()));
    }
    for e in &b.expect {
        if !out.contains(e.as_str()) {
            return Some(format!(
                "expected output {e:?} missing; log {}:\n{}",
                log.display(),
                measure::tail(log, 30)
            ));
        }
    }
    None
}

fn mib(kb: u64) -> f64 {
    (kb as f64 / 1024.0 * 10.0).round() / 10.0
}

fn run_one(suite: &Path, p: &Prepared, b: &Bench, runs: u32) -> BenchResult {
    let mut r = BenchResult {
        name: b.name.clone(),
        category: b.category.clone(),
        kind: b.kind.as_str().to_string(),
        ok: false,
        error: None,
        wall_s: 0.0,
        user_s: 0.0,
        sys_s: 0.0,
        max_rss_mib: 0.0,
        samples: vec![],
        setup_s: None,
    };
    if b.kind == Kind::LakeExe {
        match build_lake_exe(suite, p, b) {
            Ok(s) => r.setup_s = Some(s),
            Err(e) => {
                r.error = Some(e);
                return r;
            }
        }
    }
    let mut best: Option<Sample> = None;
    for i in 0..runs {
        let log = p.logs.join(format!("{}.{}.log", log_name(&b.name), i + 1));
        let sample = timed_command(suite, p, b)
            .and_then(|mut cmd| measure::run(&mut cmd, Duration::from_secs(b.timeout_s), &log));
        let s = match sample {
            Ok(s) => s,
            Err(e) => {
                r.error = Some(e);
                return r;
            }
        };
        if let Some(e) = check_run(b, &s, &log) {
            r.error = Some(format!("run {}: {e}", i + 1));
            return r;
        }
        r.samples.push(SampleOut {
            wall_s: s.wall_s,
            user_s: s.user_s,
            sys_s: s.sys_s,
            max_rss_mib: mib(s.max_rss_kb),
        });
        if best.map_or(true, |bs| s.wall_s < bs.wall_s) {
            best = Some(s);
        }
    }
    if let Some(s) = best {
        r.ok = true;
        r.wall_s = s.wall_s;
        r.user_s = s.user_s;
        r.sys_s = s.sys_s;
        r.max_rss_mib = mib(s.max_rss_kb);
    }
    r
}

pub fn run(suite: &Path, args: &RunArgs) -> Result<(), String> {
    if args.runs == 0 {
        return Err("--runs must be at least 1".into());
    }
    let m = manifest::load(suite)?;
    let benches = select(&m.bench, &args.setup.filter);
    if benches.is_empty() {
        return Err("no benchmark matches --filter".into());
    }
    let p = prepare(suite, &args.setup, &benches)?;
    let (_, started_utc) = machine::now_utc();
    let start = Instant::now();
    let mut results = vec![];
    let width = benches.iter().map(|b| b.name.len()).max().unwrap_or(0);
    for (i, b) in benches.iter().enumerate() {
        eprint!("[{:2}/{}] {:width$} ", i + 1, benches.len(), b.name);
        let r = run_one(suite, &p, b, args.runs);
        if r.ok {
            let all: Vec<String> = r.samples.iter().map(|s| format!("{:.2}", s.wall_s)).collect();
            eprintln!(
                "{:8.2} s  user {:8.2} s  rss {:7.0} MiB{}",
                r.wall_s,
                r.user_s,
                r.max_rss_mib,
                if r.samples.len() > 1 { format!("  runs [{}]", all.join(", ")) } else { String::new() }
            );
        } else {
            eprintln!("FAILED\n{}", r.error.as_deref().unwrap_or(""));
        }
        results.push(r);
    }
    let elapsed_s = start.elapsed().as_secs_f64();
    let total_wall_s = results.iter().filter(|r| r.ok).map(|r| r.wall_s).sum();
    let out = Results {
        suite: "lean-bench".into(),
        format: 1,
        toolchain: ToolchainInfo {
            spec: p.tc.spec.clone(),
            dir: p.tc.dir.display().to_string(),
            version: p.tc.version.clone(),
            githash: p.tc.githash.clone(),
        },
        machine: machine::describe(),
        started_utc,
        runs: args.runs,
        elapsed_s,
        total_wall_s,
        benchmarks: results,
    };
    let json = serde_json::to_string_pretty(&out).map_err(|e| e.to_string())?;
    std::fs::write(&args.out, json + "\n").map_err(|e| format!("{}: {e}", args.out.display()))?;
    let failed: Vec<&str> = out.benchmarks.iter().filter(|r| !r.ok).map(|r| r.name.as_str()).collect();
    eprintln!(
        "lean-bench: {} benchmarks, sum of best wall times {:.1} s, elapsed {:.1} s; wrote {}",
        out.benchmarks.len(),
        total_wall_s,
        elapsed_s,
        args.out.display()
    );
    if !failed.is_empty() {
        return Err(format!("{} benchmark(s) failed: {}", failed.len(), failed.join(", ")));
    }
    Ok(())
}
