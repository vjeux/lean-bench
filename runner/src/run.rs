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
    /// program and run.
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
    work: PathBuf,
    logs: PathBuf,
    /// `LEAN_PATH` of the Mathlib Lake project, if a selected benchmark needs it.
    mathlib_lean_path: Option<String>,
}

fn prepare(
    suite: &Path,
    tc: Toolchain,
    cache: CacheMode,
    mathlib_from: Option<&Path>,
    benches: &[&Bench],
) -> Result<Prepared, String> {
    eprintln!("lean-bench: toolchain {} ({})", tc.dir.display(), tc.version);
    let work = suite.join("work").join(&tc.id);
    let logs = work.join("logs");
    std::fs::create_dir_all(&logs).map_err(|e| format!("{}: {e}", logs.display()))?;
    let mathlib_lean_path = if benches.iter().any(|b| b.kind == Kind::Mathlib) {
        Some(prepare_mathlib(suite, &tc, &work, &logs, cache, mathlib_from)?)
    } else {
        None
    };
    Ok(Prepared { tc, work, logs, mathlib_lean_path })
}

/// Prepares every toolchain of `args`, the `--mathlib-from` one first.
fn prepare_all(suite: &Path, args: &SetupArgs, benches: &[&Bench]) -> Result<Vec<Prepared>, String> {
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
            Some((githash, prepare(suite, ftc, args.mathlib_cache, None, benches)?))
        }
    };
    let mut preps = vec![];
    for tc in tcs {
        let p = match &from {
            Some((_, fp)) if fp.tc.id == tc.id => {
                prepare(suite, tc, args.mathlib_cache, None, benches)?
            }
            Some((githash, fp)) if *githash == tc.githash => {
                prepare(suite, tc, args.mathlib_cache, Some(&fp.work), benches)?
            }
            _ => prepare(suite, tc, args.mathlib_cache, None, benches)?,
        };
        preps.push(p);
    }
    Ok(preps)
}

/// Makes `work/<toolchain>/mathlib` a built copy of the suite's Mathlib Lake
/// project (Mathlib and the vendored libraries) and returns its `LEAN_PATH`.
fn prepare_mathlib(
    suite: &Path,
    tc: &Toolchain,
    work: &Path,
    logs: &Path,
    cache: CacheMode,
    mathlib_from: Option<&Path>,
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

fn new_result(b: &Bench) -> BenchResult {
    BenchResult {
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
    }
}

/// One timed run of `b` with the toolchain of `p`; the error says why it does not count.
fn measure_once(suite: &Path, p: &Prepared, b: &Bench, round: u32) -> Result<Sample, String> {
    let log = p.logs.join(format!("{}.{}.log", log_name(&b.name), round + 1));
    let mut cmd = timed_command(suite, p, b)?;
    let s = measure::run(&mut cmd, Duration::from_secs(b.timeout_s), &log)?;
    match check_run(b, &s, &log) {
        Some(e) => Err(format!("run {}: {e}", round + 1)),
        None => Ok(s),
    }
}

/// Runs `b` `runs` times with every toolchain, alternating between the toolchains, so that
/// slow drifts of the machine affect them alike.
fn run_bench(suite: &Path, preps: &[Prepared], b: &Bench, runs: u32) -> Vec<BenchResult> {
    let mut results: Vec<BenchResult> = preps.iter().map(|_| new_result(b)).collect();
    let mut best: Vec<Option<Sample>> = vec![None; preps.len()];
    if b.kind == Kind::LakeExe {
        for (p, r) in preps.iter().zip(results.iter_mut()) {
            match build_lake_exe(suite, p, b) {
                Ok(s) => r.setup_s = Some(s),
                Err(e) => r.error = Some(e),
            }
        }
    }
    for round in 0..runs {
        for (k, p) in preps.iter().enumerate() {
            if results[k].error.is_some() {
                continue;
            }
            match measure_once(suite, p, b, round) {
                Ok(s) => {
                    results[k].samples.push(SampleOut {
                        wall_s: s.wall_s,
                        user_s: s.user_s,
                        sys_s: s.sys_s,
                        max_rss_mib: mib(s.max_rss_kb),
                    });
                    if best[k].map_or(true, |bs| s.wall_s < bs.wall_s) {
                        best[k] = Some(s);
                    }
                }
                Err(e) => results[k].error = Some(e),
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
        format!(
            "{:8.2} s  user {:8.2} s  rss {:7.0} MiB{}",
            r.wall_s,
            r.user_s,
            r.max_rss_mib,
            if r.samples.len() > 1 { format!("  runs [{}]", all.join(", ")) } else { String::new() }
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
    let outs: Vec<PathBuf> = if args.out.is_empty() && n == 1 {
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
    let label_width = args.setup.toolchain.iter().map(|s| s.len()).max().unwrap_or(0);
    for (i, b) in benches.iter().enumerate() {
        let rs = run_bench(suite, &preps, b, args.runs);
        if n == 1 {
            eprintln!("[{:2}/{}] {:width$} {}", i + 1, benches.len(), b.name, report_line(&rs[0]));
        } else {
            eprintln!("[{:2}/{}] {}", i + 1, benches.len(), b.name);
            for (spec, r) in args.setup.toolchain.iter().zip(&rs) {
                eprintln!("    {:label_width$}  {}", spec, report_line(r));
            }
        }
        for (acc, r) in results.iter_mut().zip(rs) {
            acc.push(r);
        }
    }
    let elapsed_s = start.elapsed().as_secs_f64();
    let machine = machine::describe();
    let mut failed = vec![];
    for ((p, rs), out_path) in preps.iter().zip(results).zip(&outs) {
        let total_wall_s = rs.iter().filter(|r| r.ok).map(|r| r.wall_s).sum();
        for r in rs.iter().filter(|r| !r.ok) {
            failed.push(format!("{} with {}", r.name, p.tc.spec));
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
            elapsed_s,
            total_wall_s,
            benchmarks: rs,
        };
        let json = serde_json::to_string_pretty(&out).map_err(|e| e.to_string())?;
        std::fs::write(out_path, json + "\n").map_err(|e| format!("{}: {e}", out_path.display()))?;
        eprintln!(
            "lean-bench: {}: {} benchmarks, sum of best wall times {:.1} s; wrote {}",
            p.tc.spec,
            out.benchmarks.len(),
            total_wall_s,
            out_path.display()
        );
    }
    eprintln!("lean-bench: elapsed {elapsed_s:.1} s");
    if !failed.is_empty() {
        return Err(format!("{} run(s) failed: {}", failed.len(), failed.join(", ")));
    }
    Ok(())
}
