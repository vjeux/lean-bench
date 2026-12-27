//! `lean-bench corpus`: real-world Lean packages, each pinned at a commit, built end to end by
//! every toolchain from one prepared tree, as their users build them (`lake build`).
//!
//! A corpus is a JSON manifest under `corpora/<Lean version>/<tier>.json`: public packages on
//! public code hosts, each at a full commit. `corpus run` fetches each package once (without
//! history, submodules included) and prepares it once with the first toolchain: dependencies
//! resolved (`lake env true`), Mathlib's prebuilt cache fetched (`lake exe cache get`) when
//! Mathlib is a dependency, the outputs of the modules a manifest asks to rebuild removed, and
//! Lake's compiled configurations removed, so that each toolchain elaborates its own. Then each
//! toolchain builds a copy of the prepared tree (`lake build`, then a no-op rebuild). Every
//! toolchain builds at the same path and runs from the same path (`<work>/toolchain`), so what
//! builds embed of paths is alike and the files they write can be compared byte for byte
//! (`--compare`).

use crate::machine::{self, Machine};
use crate::measure::{self, Exit, Sample};
use crate::run::{toolchain_env, warm_oleans};
use crate::toolchain::{self, Toolchain};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

/// The directory of the corpora, relative to the suite.
pub const CORPORA: &str = "corpora";

/// Public code hosts a manifest may name: the inputs of a benchmark are public.
const PUBLIC_HOSTS: &[&str] = &["github.com", "gitlab.com", "codeberg.org", "git.sr.ht"];

/// Bumped when what a prepared tree holds changes.
const PREPARE_VERSION: u32 = 1;

/// The round number of `--warm-home`'s untimed build (its logs are `<label>.0.*`).
const WARMUP_ROUND: u32 = u32::MAX;

/// The default time limit of one build, when the package sets none.
const DEFAULT_TIMEOUT_S: u64 = 3600;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub description: String,
    /// The toolchain the packages target (`leanprover/lean4:v4.36.0`).
    pub toolchain: String,
    /// The Mathlib revision whose prebuilt cache matches `toolchain`: a package on another Mathlib
    /// revision is moved to it before its dependencies are fetched (its `lake-manifest.json`
    /// takes that revision's dependency revisions), so that no toolchain rebuilds Mathlib. Unset:
    /// every package keeps the Mathlib its manifest locks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mathlib: Option<String>,
    pub packages: Vec<Package>,
}

/// One package: a repository at a pinned commit, and how to build it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(deny_unknown_fields)]
pub struct Package {
    /// `owner/repository`, or the project's name for a project of the suite (`path`).
    pub name: String,
    /// The repository's public HTTPS URL (empty for a project of the suite).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub url: String,
    /// The full 40-hex commit (empty for a project of the suite).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub rev: String,
    /// A Lake project of the suite instead of a repository: a directory under `corpora/`,
    /// relative to it (its `lake-manifest.json` pins its dependencies).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// What the package exercises (compiler, kernel, tactics, smt, crypto, math, docs, ...).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub category: String,
    /// The Lake workspace's directory inside the repository, when not its root.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subdir: Option<String>,
    /// `lake build` targets (the workspace's default targets when empty).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub targets: Vec<String>,
    /// Modules whose built outputs are removed after preparing (a slice of a library whose build
    /// comes from a cache, such as Mathlib's), so that every toolchain builds them again.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rebuild: Vec<String>,
    /// Extra environment of the builds (`K=V`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub env: Vec<String>,
    /// The repository's own `lean-toolchain` (every toolchain builds it whatever it says).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pinned_toolchain: Option<String>,
    /// The Mathlib revision the package's `lake-manifest.json` locks, as recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mathlib: Option<String>,
    /// Where a build that depends on Mathlib gets Mathlib's built files.
    #[serde(default, skip_serializing_if = "CacheMode::is_default")]
    pub cache: CacheMode,
    /// Time limit of each build, in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_s: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

/// Where the builds of a package that depends on Mathlib get Mathlib's built files.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum CacheMode {
    /// Fetched once while preparing the package (`lake exe cache get` with the first toolchain),
    /// untimed; every toolchain's build starts from them.
    #[default]
    Prepared,
    /// None: every build compiles Mathlib and every other dependency from source.
    None,
    /// Each toolchain fetches them itself in its timed build, from an empty home, with its cache
    /// command (`corpus run --cache-command`, default `lake exe cache get`), then builds: a new
    /// project's first build.
    Timed,
}

impl CacheMode {
    fn is_default(&self) -> bool {
        *self == CacheMode::Prepared
    }
}

impl Package {
    /// A file name for the package's directories: `owner--repo@<12 hex>` (`suite--<path>` for a
    /// project of the suite), plus the subdirectory and, for slices, a digest of the modules
    /// rebuilt.
    pub fn key(&self) -> String {
        let mut k = match &self.path {
            Some(p) => format!("suite--{}", sanitize(p)),
            None => format!("{}@{}", sanitize(&self.name), &self.rev[..12.min(self.rev.len())]),
        };
        if let Some(s) = &self.subdir {
            k.push('~');
            k.push_str(&sanitize(s));
        }
        if !self.rebuild.is_empty() {
            let h = crate::fsutil::bytes_digest(self.rebuild.join("\n").as_bytes());
            k.push_str(&format!("~r{:08x}", h as u32));
        }
        match self.cache {
            CacheMode::Prepared => {}
            CacheMode::None => k.push_str("~source"),
            CacheMode::Timed => k.push_str("~timed"),
        }
        k
    }

    /// The package's environment as pairs; fails on an entry without `=`.
    pub fn env_pairs(&self) -> Result<Vec<(String, String)>, String> {
        self.env
            .iter()
            .map(|e| {
                e.split_once('=')
                    .map(|(k, v)| (k.to_string(), v.to_string()))
                    .ok_or_else(|| format!("{}: env entry `{e}` is not K=V", self.name))
            })
            .collect()
    }
}

/// `owner/repo` -> `owner--repo`, any other character outside `[A-Za-z0-9._-]` -> `_`.
pub fn sanitize(s: &str) -> String {
    s.replace('/', "--")
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') { c } else { '_' })
        .collect()
}

fn host(url: &str) -> Option<&str> {
    url.strip_prefix("https://")?.split('/').next()
}

fn is_full_commit(rev: &str) -> bool {
    rev.len() == 40 && rev.chars().all(|c| c.is_ascii_hexdigit())
}

/// Every entry names a public HTTPS URL on a public code host and a full commit, stays inside its
/// repository, and is listed once.
pub fn validate(m: &Manifest) -> Result<(), String> {
    if let Some(r) = &m.mathlib {
        if !is_full_commit(r) {
            return Err(format!("mathlib `{r}` is not a full 40-hex commit"));
        }
    }
    let mut seen = std::collections::BTreeSet::new();
    for p in &m.packages {
        if let Some(path) = &p.path {
            if !p.url.is_empty() || !p.rev.is_empty() {
                return Err(format!("{}: a project of the suite (`path`) names no url or rev", p.name));
            }
            if path.starts_with('/') || path.split('/').any(|c| c == ".." || c.is_empty()) {
                return Err(format!("{}: path `{path}` is not a directory under {CORPORA}/", p.name));
            }
            if !seen.insert(p.key()) {
                return Err(format!("{}: listed twice", p.name));
            }
            p.env_pairs()?;
            continue;
        }
        if !is_full_commit(&p.rev) {
            return Err(format!("{}: rev `{}` is not a full 40-hex commit", p.name, p.rev));
        }
        match host(&p.url) {
            Some(h) if PUBLIC_HOSTS.contains(&h) => {}
            _ => {
                return Err(format!(
                    "{}: url `{}` is not an https URL on a public code host ({})",
                    p.name,
                    p.url,
                    PUBLIC_HOSTS.join(", ")
                ))
            }
        }
        if let Some(s) = &p.subdir {
            if s.starts_with('/') || s.split('/').any(|c| c == "..") {
                return Err(format!("{}: subdir `{s}` leaves the repository", p.name));
            }
        }
        if !seen.insert(p.key()) {
            return Err(format!("{}: listed twice", p.name));
        }
        p.env_pairs()?;
    }
    Ok(())
}

pub fn load(path: &Path) -> Result<Manifest, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let m: Manifest = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    validate(&m).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(m)
}

/// The corpora of the suite: `<version>/<tier>` and its manifest, sorted.
pub fn corpora(suite: &Path) -> Result<Vec<(String, PathBuf)>, String> {
    let dir = suite.join(CORPORA);
    let mut out = vec![];
    for v in std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?.flatten() {
        // `v<version>/`; `projects/` holds the Lake projects of the suite that corpora name.
        if !v.path().is_dir() || !v.file_name().to_string_lossy().starts_with('v') {
            continue;
        }
        for t in std::fs::read_dir(v.path()).map_err(|e| e.to_string())?.flatten() {
            let p = t.path();
            if p.extension().is_some_and(|e| e == "json") {
                let tier = p.file_stem().unwrap_or_default().to_string_lossy().to_string();
                out.push((format!("{}/{tier}", v.file_name().to_string_lossy()), p));
            }
        }
    }
    out.sort();
    Ok(out)
}

#[derive(clap::Args)]
pub struct CorpusArgs {
    #[command(subcommand)]
    pub cmd: CorpusCmd,
}

#[derive(clap::Subcommand)]
pub enum CorpusCmd {
    /// List the corpora, or with `--tier` or `--manifest` the packages of one.
    List(Select),
    /// Build a corpus's packages with each toolchain.
    Run(CorpusRunArgs),
}

#[derive(clap::Args)]
pub struct Select {
    /// A corpus of the suite: `<version>/<tier>`, e.g. `v4.36.0/tier1` (see `corpus list`).
    #[arg(long)]
    pub tier: Option<String>,
    /// A manifest file instead of a corpus of the suite.
    #[arg(long)]
    pub manifest: Option<PathBuf>,
    /// Only packages whose name contains one of these substrings.
    #[arg(long)]
    pub filter: Vec<String>,
    /// Skip packages whose name contains one of these substrings.
    #[arg(long)]
    pub exclude: Vec<String>,
}

#[derive(clap::Args)]
pub struct CorpusRunArgs {
    #[command(flatten)]
    pub select: Select,
    /// elan toolchain name or toolchain directory, as for `run` (`<spec>@KEY=VALUE` sets a
    /// variable for its builds). The first one prepares the packages (fetches their dependencies
    /// and Mathlib's cache); repeat it to build with several.
    #[arg(long, required = true)]
    pub toolchain: Vec<String>,
    /// Name of each toolchain in the report, once per `--toolchain`.
    #[arg(long)]
    pub label: Vec<String>,
    /// `LEAN_NUM_THREADS` of the builds (default: Lean's own choice, every core).
    #[arg(long)]
    pub jobs: Option<usize>,
    /// Where checkouts, prepared trees, toolchain copies and builds live.
    #[arg(long, default_value = "work/corpus")]
    pub work_dir: PathBuf,
    /// Where the report goes: `<out-dir>/corpus-<version>-<tier>.{json,md}`.
    #[arg(long, default_value = "out")]
    pub out_dir: PathBuf,
    /// Time limit of each build in seconds (default: the package's, else 3600).
    #[arg(long)]
    pub timeout_s: Option<u64>,
    /// Compare each toolchain's build with the first one's: exit code, error and warning
    /// messages, and every file the build wrote (traces excepted, which name the toolchain).
    #[arg(long)]
    pub compare: bool,
    /// Keep each build's tree under `<work-dir>/kept/<package>/<label>` (default: removed).
    #[arg(long)]
    pub keep: bool,
    /// Skip the no-op rebuild after a successful build.
    #[arg(long)]
    pub no_noop: bool,
    /// After a successful build, also time what an editor and Lake's other commands wait for in
    /// the built workspace: loading it alone (`lake env true`) and `lake setup-file` of the last
    /// module built (what opening that file costs).
    #[arg(long)]
    pub lake_probes: bool,
    /// Builds per toolchain and package, alternating the toolchains' order (ABBA): the report
    /// gives the mean time and the highest memory peak.
    #[arg(long, default_value_t = 1)]
    pub runs: u32,
    /// `LABEL=COMMAND`: how the toolchain labelled LABEL fetches a prebuilt Mathlib cache in the
    /// timed build of a package whose cache is `timed` (default `lake exe cache get`), e.g.
    /// `--cache-command fast='lake cache get'`. A word naming a tool of the toolchain's `bin`
    /// runs that tool.
    #[arg(long)]
    pub cache_command: Vec<String>,
    /// Also count the user-space instructions of every build (`perf stat -e instructions:u`):
    /// work that does not depend on the machine's load.
    #[arg(long)]
    pub instructions: bool,
    /// Each toolchain keeps one home (`HOME`, `XDG_CACHE_HOME`) across its builds, warmed by an
    /// untimed build of each package first: the builds of a user whose caches are filled (the
    /// default: every build from an empty home, as a first build on a new machine).
    #[arg(long)]
    pub warm_home: bool,
}

fn select_manifest(suite: &Path, s: &Select) -> Result<(String, Manifest), String> {
    let (name, path) = match (&s.tier, &s.manifest) {
        (Some(_), Some(_)) => return Err("give --tier or --manifest, not both".into()),
        (Some(t), None) => {
            let all = corpora(suite)?;
            let found = all.iter().find(|(n, _)| n == t).cloned();
            found.ok_or_else(|| {
                format!(
                    "no corpus `{t}` (corpora: {})",
                    all.iter().map(|c| c.0.as_str()).collect::<Vec<_>>().join(", ")
                )
            })?
        }
        (None, Some(p)) => (p.file_stem().unwrap_or_default().to_string_lossy().to_string(), p.clone()),
        (None, None) => return Err("give --tier <version>/<tier> or --manifest <file>".into()),
    };
    Ok((name, load(&path)?))
}

fn selected<'a>(m: &'a Manifest, s: &Select) -> Vec<&'a Package> {
    m.packages
        .iter()
        .filter(|p| s.filter.is_empty() || s.filter.iter().any(|f| p.name.contains(f.as_str())))
        .filter(|p| !s.exclude.iter().any(|f| p.name.contains(f.as_str())))
        .collect()
}

pub fn corpus(suite: &Path, args: &CorpusArgs) -> Result<(), String> {
    match &args.cmd {
        CorpusCmd::List(s) => list(suite, s),
        CorpusCmd::Run(a) => run(suite, a),
    }
}

fn list(suite: &Path, s: &Select) -> Result<(), String> {
    if s.tier.is_none() && s.manifest.is_none() {
        println!("| corpus | toolchain | packages | description |\n|---|---|---|---|");
        for (name, path) in corpora(suite)? {
            let m = load(&path)?;
            let descr = m.description.split(". ").next().unwrap_or("").trim_end_matches('.');
            println!("| `{name}` | {} | {} | {descr} |", m.toolchain, m.packages.len());
        }
        return Ok(());
    }
    let (_, m) = select_manifest(suite, s)?;
    println!("{} ({})", m.description, m.toolchain);
    for p in selected(&m, s) {
        let at = p.path.as_ref().map_or_else(|| p.rev[..12].to_string(), |d| format!("{CORPORA}/{d}"));
        println!("  {:50} {:12} {at}", p.name, p.category);
    }
    Ok(())
}

// ----- files -----

/// Copies `src` to `dest` (which must not exist) copy-on-write where the file system can.
fn cow_copy(src: &Path, dest: &Path) -> Result<(), String> {
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    let mut cmd = Command::new("cp");
    if cfg!(target_os = "linux") {
        cmd.args(["-a", "--reflink=auto"]);
    } else if cfg!(target_os = "macos") {
        cmd.args(["-c", "-R", "-p"]);
    } else {
        cmd.args(["-R", "-p"]);
    }
    let out = cmd.arg(src).arg(dest).output().map_err(|e| format!("cp: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "cp {} {}: {}",
            src.display(),
            dest.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(())
}

fn remove(p: &Path) -> Result<(), String> {
    crate::fsutil::remove_tree(p)
}

/// A file's identity without reading it: its length and modification time.
pub(crate) type Stamp = (u64, u128);

/// Every regular file under `root` (symbolic links not followed), by path relative to it.
pub(crate) fn stamps(root: &Path) -> BTreeMap<String, Stamp> {
    let mut out = BTreeMap::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let Ok(t) = e.file_type() else { continue };
            let path = e.path();
            if t.is_dir() {
                stack.push(path);
            } else if t.is_file() {
                let Ok(m) = e.metadata() else { continue };
                let mtime = m
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map_or(0, |d| d.as_nanos());
                if let Ok(rel) = path.strip_prefix(root) {
                    out.insert(rel.to_string_lossy().to_string(), (m.len(), mtime));
                }
            }
        }
    }
    out
}

pub(crate) fn file_digest(p: &Path) -> u64 {
    std::fs::read(p).map(|b| crate::fsutil::bytes_digest(&b)).unwrap_or(0)
}

/// The files a build wrote under `root`, from the listing taken before it: each created or changed
/// file with a digest of its bytes, each deleted one with `None`. Traces are left out: they record
/// the toolchain that built.
fn outputs(before: &BTreeMap<String, Stamp>, root: &Path) -> BTreeMap<String, Option<u64>> {
    let after = stamps(root);
    let mut out = BTreeMap::new();
    for (rel, st) in &after {
        if rel.ends_with(".trace") {
            continue;
        }
        if before.get(rel) != Some(st) {
            out.insert(rel.clone(), Some(file_digest(&root.join(rel))));
        }
    }
    for rel in before.keys() {
        if !after.contains_key(rel) && !rel.ends_with(".trace") {
            out.insert(rel.clone(), None);
        }
    }
    out
}

/// A progress line of Lake (`✔ [3/40] Built Foo.Bar (1.2s)`, `⚠ …`, `✖ [5/40] Building Foo`):
/// its verb and target.
pub(crate) fn progress_line(l: &str) -> Option<(&str, &str)> {
    let rest = l.strip_prefix(['✔', '⚠', '✖', 'ℹ'])?.trim_start();
    let rest = rest.strip_prefix('[')?;
    let (counts, rest) = rest.split_once(']')?;
    let (done, total) = counts.split_once('/')?;
    if !done.chars().all(|c| c.is_ascii_digit()) || !total.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let (verb, target) = rest.trim_start().split_once(' ')?;
    // A finished job's duration: ` (1.2s)`, ` (850ms)`, ` (1m 3s)`.
    let target = match target.rfind(" (") {
        Some(k) if target.ends_with(')') => &target[..k],
        _ => target,
    };
    Some((verb, target.trim()))
}

/// What a build's log says of each job: the messages printed after Lake's progress line of the
/// job, by target (a module's name, or `package:facet` for other jobs), without Lake's own
/// command traces (`trace: …`, which name paths) and its summary. Each module a build started has
/// an entry, empty when it printed nothing.
pub(crate) fn diagnostics(log: &Path) -> BTreeMap<String, Vec<String>> {
    let text = String::from_utf8_lossy(&std::fs::read(log).unwrap_or_default()).to_string();
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut current: Option<String> = None;
    for line in text.lines() {
        let line = strip_ansi(line);
        if let Some((_verb, target)) = progress_line(line.trim()) {
            out.entry(target.to_string()).or_default();
            current = Some(target.to_string());
            continue;
        }
        let t = line.trim_end();
        if t.starts_with("Some required targets logged failures:")
            || t.starts_with("Build completed successfully")
            || t.starts_with("error: build failed")
        {
            current = None;
            continue;
        }
        if t.trim_start().starts_with("trace:") || t.is_empty() {
            continue;
        }
        if let Some(c) = &current {
            out.get_mut(c).expect("entry made at its progress line").push(t.to_string());
        }
    }
    out
}

/// The modules a build's log reports, in the order of their progress lines.
fn diagnostics_order(log: &Path) -> Vec<String> {
    let text = String::from_utf8_lossy(&std::fs::read(log).unwrap_or_default()).to_string();
    text.lines()
        .filter_map(|l| progress_line(strip_ansi(l).trim()).map(|(_, t)| t.to_string()))
        .filter(|t| is_module(t))
        .collect()
}

/// The source file of `module` in the workspace `ws` or one of its packages, if there is one.
fn module_source(ws: &Path, module: &str) -> Option<PathBuf> {
    let rel = format!("{}.lean", module.replace('.', "/"));
    let mut roots = vec![ws.to_path_buf()];
    if let Ok(rd) = std::fs::read_dir(ws.join(".lake").join("packages")) {
        roots.extend(rd.flatten().map(|e| e.path()));
    }
    roots.into_iter().map(|r| r.join(&rel)).find(|p| p.is_file())
}

/// Whether a target is a module's (not `package:facet` or a file path).
pub(crate) fn is_module(target: &str) -> bool {
    !target.contains(':') && !target.contains('/') && !target.is_empty()
}

/// Per-module exactness of a build against the first toolchain's: the same modules built, each
/// with the same messages (warnings included).
fn exactness(base: &BTreeMap<String, Vec<String>>, other: &BTreeMap<String, Vec<String>>) -> Result<usize, String> {
    let modules = |d: &BTreeMap<String, Vec<String>>| -> BTreeMap<String, Vec<String>> {
        d.iter().filter(|(k, _)| is_module(k)).map(|(k, v)| (k.clone(), v.clone())).collect()
    };
    let (a, b) = (modules(base), modules(other));
    let keys: std::collections::BTreeSet<&String> = a.keys().chain(b.keys()).collect();
    let differing: Vec<&String> = keys.into_iter().filter(|k| a.get(*k) != b.get(*k)).collect();
    if differing.is_empty() {
        return Ok(a.len());
    }
    let shown: Vec<&str> = differing.iter().take(3).map(|k| k.as_str()).collect();
    Err(format!("{} of {} modules differ ({})", differing.len(), a.len().max(b.len()), shown.join(", ")))
}

pub(crate) fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            for d in chars.by_ref() {
                if d.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

// ----- the packages -----

/// The checkout of `pkg` at its commit under `<work>/src` (fetched alone, without history;
/// submodules too), made once.
fn fetch(pkg: &Package, work: &Path, logs: &Path) -> Result<PathBuf, String> {
    let key = format!("{}@{}", sanitize(&pkg.name), &pkg.rev[..12.min(pkg.rev.len())]);
    let dest = work.join("src").join(&key);
    let marker = work.join("src").join(format!("{key}.rev"));
    if dest.is_dir() && std::fs::read_to_string(&marker).is_ok_and(|s| s.trim() == pkg.rev) {
        return Ok(dest);
    }
    let tmp = work.join("src").join(format!("{key}.tmp"));
    remove(&tmp)?;
    remove(&dest)?;
    std::fs::create_dir_all(&tmp).map_err(|e| format!("{}: {e}", tmp.display()))?;
    let log = logs.join("fetch.log");
    let git = |args: &[&str]| {
        let mut cmd = Command::new("git");
        cmd.current_dir(&tmp).args(args);
        measure::run_checked(&mut cmd, Duration::from_secs(1800), &log, &format!("git {}", args.join(" ")))
    };
    git(&["init", "--quiet"])?;
    git(&["remote", "add", "origin", &pkg.url])?;
    git(&["fetch", "--quiet", "--depth", "1", "origin", &pkg.rev])?;
    git(&["checkout", "--quiet", "--detach", "FETCH_HEAD"])?;
    if tmp.join(".gitmodules").is_file() {
        git(&["submodule", "update", "--quiet", "--init", "--recursive", "--depth", "1"])?;
    }
    std::fs::rename(&tmp, &dest).map_err(|e| format!("{}: {e}", dest.display()))?;
    std::fs::write(&marker, &pkg.rev).map_err(|e| e.to_string())?;
    Ok(dest)
}

fn read_json(p: &Path) -> Option<serde_json::Value> {
    serde_json::from_str(&std::fs::read_to_string(p).ok()?).ok()
}

/// Whether a workspace is Mathlib or depends on it (its `lake-manifest.json`'s name or packages).
fn needs_mathlib_cache(ws: &Path) -> bool {
    let Some(v) = read_json(&ws.join("lake-manifest.json")) else { return false };
    v["name"].as_str() == Some("mathlib")
        || v["packages"].as_array().is_some_and(|a| a.iter().any(|p| p["name"].as_str() == Some("mathlib")))
}

/// The Mathlib revision a workspace's `lake-manifest.json` locks, if it depends on Mathlib.
fn mathlib_pin(ws: &Path) -> Option<String> {
    let v = read_json(&ws.join("lake-manifest.json"))?;
    v["packages"]
        .as_array()?
        .iter()
        .find(|p| p["name"].as_str() == Some("mathlib"))
        .and_then(|p| p["rev"].as_str())
        .map(str::to_string)
}

/// Moves a workspace to Mathlib `rev`: every entry of its `lake-manifest.json` that Mathlib's own
/// manifest at `rev` (`reference`) also lists, Mathlib included, takes that manifest's revision,
/// and the dependencies Mathlib's lists that the workspace's lacks are added as inherited entries.
/// The workspace's own sources are untouched.
fn retarget_mathlib(ws: &Path, reference: &Path, rev: &str) -> Result<(), String> {
    let path = ws.join("lake-manifest.json");
    let mut m = read_json(&path).ok_or_else(|| format!("{}: not JSON", path.display()))?;
    let r = read_json(reference).ok_or_else(|| format!("{}: not JSON", reference.display()))?;
    let theirs: Vec<serde_json::Value> = r["packages"].as_array().cloned().unwrap_or_default();
    let pkgs = m["packages"].as_array_mut().ok_or("lake-manifest.json: no packages")?;
    for p in pkgs.iter_mut() {
        let name = p["name"].as_str().unwrap_or("").to_string();
        if name == "mathlib" {
            p["rev"] = serde_json::Value::String(rev.into());
        } else if let Some(t) = theirs.iter().find(|t| t["name"].as_str() == Some(&name)) {
            p["rev"] = t["rev"].clone();
        }
    }
    for t in &theirs {
        if !pkgs.iter().any(|p| p["name"] == t["name"]) {
            let mut e = t.clone();
            e["inherited"] = serde_json::Value::Bool(true);
            pkgs.push(e);
        }
    }
    let text = serde_json::to_string_pretty(&m).map_err(|e| e.to_string())?;
    std::fs::write(&path, text + "\n").map_err(|e| format!("{}: {e}", path.display()))
}

/// Removes Lake's compiled configurations (`.lake/lakefile.olean` and the files beside it) of the
/// workspace and its packages, so that each toolchain elaborates them itself. Returns how many.
fn remove_compiled_configs(tree: &Path) -> Result<usize, String> {
    let mut n = 0;
    for rel in stamps(tree).keys() {
        let p = Path::new(rel);
        let in_lake_dir = p.parent().and_then(|d| d.file_name()).is_some_and(|d| d == ".lake");
        let name = p.file_name().unwrap_or_default().to_string_lossy();
        if in_lake_dir && name.starts_with("lakefile.") {
            std::fs::remove_file(tree.join(rel)).map_err(|e| format!("{rel}: {e}"))?;
            n += 1;
        }
    }
    Ok(n)
}

/// Removes the built outputs of `module` (every `<path>.*` under `lib/lean` and `ir` of each build
/// directory of the workspace and its packages). Returns how many files.
fn remove_module_outputs(ws: &Path, module: &str) -> Result<usize, String> {
    let rel = module.replace('.', "/");
    let (dir_rel, stem) = match rel.rsplit_once('/') {
        Some((d, s)) => (d.to_string(), s.to_string()),
        None => (String::new(), rel.clone()),
    };
    let mut builds = vec![ws.join(".lake").join("build")];
    if let Ok(rd) = std::fs::read_dir(ws.join(".lake").join("packages")) {
        for e in rd.flatten() {
            builds.push(e.path().join(".lake").join("build"));
        }
    }
    let prefix = format!("{stem}.");
    let mut n = 0;
    for b in builds {
        for sub in ["lib/lean", "ir"] {
            let Ok(rd) = std::fs::read_dir(b.join(sub).join(&dir_rel)) else { continue };
            for e in rd.flatten() {
                if e.file_name().to_string_lossy().starts_with(&prefix) && e.path().is_file() {
                    std::fs::remove_file(e.path()).map_err(|e| e.to_string())?;
                    n += 1;
                }
            }
        }
    }
    Ok(n)
}

/// A package ready to build.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Prepared {
    /// The prepared tree (the repository, its dependencies under `.lake/packages`).
    #[serde(skip)]
    pub base: PathBuf,
    /// The workspace's directory in the tree.
    pub workspace_rel: String,
    /// Whether Mathlib's cache was fetched.
    pub mathlib_cache: bool,
    /// The Mathlib revision the workspace locked before it was moved to the manifest's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mathlib_retargeted_from: Option<String>,
    /// Files removed for the modules to rebuild.
    pub removed: usize,
}

/// A command of `tc` (installed at `<work>/toolchain`) in `dir`, with the package's environment.
fn tool_command(installed: &Path, tc: &Toolchain, tool: &str, dir: &Path, env: &[(String, String)]) -> Command {
    command(installed, tc, tool, &[], dir, env, None)
}

/// `program args…` in `dir` with the toolchain's environment (its `bin`, the copy installed at
/// `installed`, first on PATH) and `env`: a tool of the toolchain when its `bin` has `program`,
/// else `program` as found on PATH. With `perf_out`, under `perf stat` counting the user-space
/// instructions of the whole process tree into that file.
fn command(
    installed: &Path,
    tc: &Toolchain,
    program: &str,
    args: &[String],
    dir: &Path,
    env: &[(String, String)],
    perf_out: Option<&Path>,
) -> Command {
    let tool = installed.join("bin").join(program);
    let program = if tool.is_file() { tool.into_os_string() } else { program.into() };
    let mut cmd = match perf_out {
        Some(out) => {
            let mut c = Command::new("perf");
            c.args(["stat", "-x,", "-e", "instructions:u", "-o"]).arg(out).arg("--").arg(&program);
            c
        }
        None => Command::new(&program),
    };
    cmd.args(args).current_dir(dir);
    let mut tc_at = tc.clone();
    tc_at.dir = installed.to_path_buf();
    toolchain_env(&mut cmd, &tc_at);
    for (k, v) in env {
        cmd.env(k, v);
    }
    cmd
}

/// The user-space instructions `perf stat -x,` wrote to `out`.
fn perf_instructions(out: &Path) -> Option<u64> {
    let text = std::fs::read_to_string(out).ok()?;
    text.lines().find(|l| l.contains("instructions")).and_then(|l| l.split(',').next()?.trim().parse().ok())
}

/// Prepares `pkg` once with the toolchain installed at `installed` (the first one).
#[allow(clippy::too_many_arguments)]
fn prepare(
    suite: &Path,
    m: &Manifest,
    pkg: &Package,
    work: &Path,
    installed: &Path,
    tc: &Toolchain,
    logs: &Path,
) -> Result<Prepared, String> {
    let src = match &pkg.path {
        Some(p) => suite.join(CORPORA).join(p),
        None => fetch(pkg, work, logs)?,
    };
    let key = pkg.key();
    let workspace_rel = pkg.subdir.clone().unwrap_or_default();
    let retarget = m
        .mathlib
        .as_ref()
        .and_then(|want| mathlib_pin(&src.join(&workspace_rel)).filter(|pin| pin != want).map(|pin| (pin, want.clone())));
    let base = work.join("prepared").join(&key);
    let marker = work.join("prepared").join(format!("{key}.json"));
    // A project of the suite is prepared again when any of its files changes.
    let source_id = match &pkg.path {
        Some(_) => format!("{:x}", crate::fsutil::bytes_digest(format!("{:?}", stamps(&src)).as_bytes())),
        None => pkg.rev.clone(),
    };
    let want = format!(
        "{PREPARE_VERSION}\n{}\n{}\n{}\n{}\n{}\n{}\n{:?}\n{:?}",
        tc.githash,
        pkg.url,
        source_id,
        workspace_rel,
        pkg.rebuild.join(","),
        pkg.env.join(","),
        pkg.cache,
        retarget
    );
    if base.is_dir() {
        if let Some(v) = read_json(&marker) {
            if v["key"].as_str() == Some(want.as_str()) {
                if let Ok(mut p) = serde_json::from_value::<Prepared>(v["prepared"].clone()) {
                    p.base = base;
                    return Ok(p);
                }
            }
        }
    }
    remove(&marker)?;
    remove(&base)?;
    cow_copy(&src, &base)?;
    let ws = base.join(&workspace_rel);
    if !ws.join("lakefile.lean").is_file() && !ws.join("lakefile.toml").is_file() {
        return Err(format!("no lakefile.lean or lakefile.toml in {}", ws.display()));
    }
    if let Some((_, rev)) = &retarget {
        let mathlib = Package {
            name: "leanprover-community/mathlib4".into(),
            url: "https://github.com/leanprover-community/mathlib4".into(),
            rev: rev.clone(),
            ..Default::default()
        };
        let reference = fetch(&mathlib, work, logs)?.join("lake-manifest.json");
        retarget_mathlib(&ws, &reference, rev)?;
    }
    let env = pkg.env_pairs()?;
    let lake = |args: &[&str], log: &str, extra: &[(String, String)], secs: u64| {
        let mut all = env.clone();
        all.extend(extra.iter().cloned());
        let mut cmd = tool_command(installed, tc, "lake", &ws, &all);
        cmd.args(args);
        measure::run_checked(&mut cmd, Duration::from_secs(secs), &logs.join(log), &format!("lake {}", args.join(" ")))
    };
    lake(&["env", "true"], "prepare-deps.log", &[], 3600)?;
    let mathlib_cache = pkg.cache == CacheMode::Prepared && needs_mathlib_cache(&ws);
    if mathlib_cache {
        // Mathlib's cache tool refuses a workspace whose `lean-toolchain` is not Mathlib's: every
        // toolchain builds the manifest's version, whatever the file says.
        let have = std::fs::read_to_string(ws.join("lean-toolchain")).unwrap_or_default();
        if have.trim() != m.toolchain {
            std::fs::write(ws.join("lean-toolchain"), format!("{}\n", m.toolchain)).map_err(|e| e.to_string())?;
        }
        let cache_dir = work.join("mathlib-cache");
        let extra = [("MATHLIB_CACHE_DIR".to_string(), cache_dir.to_string_lossy().to_string())];
        lake(&["exe", "cache", "get"], "prepare-mathlib-cache.log", &extra, 7200)?;
    }
    let mut removed = 0;
    for module in &pkg.rebuild {
        let n = remove_module_outputs(&ws, module)?;
        if n == 0 {
            return Err(format!("{module}: no built outputs to remove (not a module of the workspace?)"));
        }
        removed += n;
    }
    remove_compiled_configs(&base)?;
    let p = Prepared {
        base: base.clone(),
        workspace_rel,
        mathlib_cache,
        mathlib_retargeted_from: retarget.map(|r| r.0),
        removed,
    };
    let v = serde_json::json!({ "key": want, "prepared": p });
    std::fs::write(&marker, v.to_string()).map_err(|e| e.to_string())?;
    Ok(p)
}

/// One timed build.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct RunOut {
    pub exit: String,
    pub wall_s: f64,
    pub user_s: f64,
    pub sys_s: f64,
    /// The largest single process's peak resident set size.
    pub max_rss_mib: f64,
    /// The process tree's peak anonymous memory (Linux; see `measure::Sample::peak_anon_kb`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub peak_anon_mib: Option<f64>,
    /// The process tree's peak summed proportional set size (Linux).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub peak_pss_mib: Option<f64>,
    /// How long the build's background processes ran on after it exited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leftover_s: Option<f64>,
    /// The no-op rebuild after a successful build.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub noop_wall_s: Option<f64>,
    /// With `--lake-probes`: `lake env true` in the built workspace.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub env_wall_s: Option<f64>,
    /// With `--lake-probes`: `lake setup-file` of the last module built.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub setup_file_wall_s: Option<f64>,
    /// For a package whose cache is `timed`: the part of `wall_s` the cache command took.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_s: Option<f64>,
    /// With `--instructions`: the user-space instructions of the build's process tree (and of
    /// its cache command).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instructions: Option<u64>,
    /// With `LEAN_BENCH_PEAK_PROCESSES=1`: the processes at the build's peak anonymous memory.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub peak_processes: Vec<crate::measure::ProcMem>,
}

/// One toolchain's builds of one package.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SideResult {
    pub label: String,
    /// Every run succeeded.
    pub ok: bool,
    /// The first failed run's exit, else `0`.
    pub exit: String,
    /// The mean over the runs (the runs' order alternates between toolchains: ABBA).
    pub wall_s: f64,
    pub user_s: f64,
    pub sys_s: f64,
    /// The highest peak over the runs.
    pub max_rss_mib: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub peak_anon_mib: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub peak_pss_mib: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub noop_wall_s: Option<f64>,
    /// With `--lake-probes`, the means of the runs' `lake env true` and `lake setup-file`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub env_wall_s: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub setup_file_wall_s: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_error: Option<String>,
    /// The modules the first run built, and how many printed messages.
    pub modules: usize,
    pub modules_with_messages: usize,
    /// With `--compare`: the files the first run wrote.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outputs: Option<usize>,
    /// For every toolchain but the first: how its first run compares with the first toolchain's
    /// (`exact (N modules)`: the same modules built with the same messages, warnings included;
    /// with `--compare`, also the same exit and the same files written).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verdict: Option<String>,
    pub runs: Vec<RunOut>,
    #[serde(skip)]
    pub diagnostics: BTreeMap<String, Vec<String>>,
    #[serde(skip)]
    pub output_files: BTreeMap<String, Option<u64>>,
}

fn mib(kb: u64) -> f64 {
    (kb as f64 / 1024.0 * 10.0).round() / 10.0
}

fn first_error(log: &Path) -> Option<String> {
    let text = String::from_utf8_lossy(&std::fs::read(log).ok()?).to_string();
    text.lines()
        .map(strip_ansi)
        .find(|l| l.contains("error"))
        .map(|l| l.trim().chars().take(300).collect())
}

/// What one build leaves to compare: its log's diagnostics and the files it wrote.
struct Built {
    run: RunOut,
    ok: bool,
    first_error: Option<String>,
    diagnostics: BTreeMap<String, Vec<String>>,
    output_files: BTreeMap<String, Option<u64>>,
}

/// `lake build <targets>`.
fn build_args(pkg: &Package) -> Vec<String> {
    let mut args = vec!["build".to_string()];
    args.extend(pkg.targets.iter().cloned());
    args
}

/// The cache command of the toolchain labelled `label` (`--cache-command LABEL=COMMAND`), split
/// into words; `lake exe cache get` (Mathlib's cache tool) when none is given.
fn cache_command(a: &CorpusRunArgs, label: &str) -> Result<Vec<String>, String> {
    for c in &a.cache_command {
        let (l, cmd) = c.split_once('=').ok_or_else(|| format!("--cache-command `{c}` is not LABEL=COMMAND"))?;
        if l == label {
            let words: Vec<String> = cmd.split_whitespace().map(str::to_string).collect();
            if words.is_empty() {
                return Err(format!("--cache-command `{c}`: no command"));
            }
            return Ok(words);
        }
    }
    Ok(["lake", "exe", "cache", "get"].map(str::to_string).to_vec())
}

/// Builds `pkg` from its prepared tree with the toolchain installed at `installed`, at
/// `<work>/build/<key>` (the same path for every toolchain), from a fresh cache home.
#[allow(clippy::too_many_arguments)]
fn build(
    pkg: &Package,
    prepared: &Prepared,
    work: &Path,
    installed: &Path,
    tc: &Toolchain,
    label: &str,
    round: u32,
    a: &CorpusRunArgs,
    logs: &Path,
) -> Result<Built, String> {
    let key = pkg.key();
    let tree = work.join("build").join(&key);
    remove(&tree)?;
    cow_copy(&prepared.base, &tree)?;
    let ws = tree.join(&prepared.workspace_rel);
    let compare = a.compare && round == 0;
    let before = if compare { stamps(&tree) } else { BTreeMap::new() };
    // A fresh, empty home for every build: no cache of an earlier build or toolchain is found.
    let home = work.join("home").join(sanitize(label));
    if !a.warm_home {
        remove(&home)?;
    }
    std::fs::create_dir_all(&home).map_err(|e| e.to_string())?;
    let mut env = pkg.env_pairs()?;
    env.push(("HOME".into(), home.to_string_lossy().to_string()));
    env.push(("XDG_CACHE_HOME".into(), home.join(".cache").to_string_lossy().to_string()));
    if let Some(j) = a.jobs {
        env.push(("LEAN_NUM_THREADS".into(), j.to_string()));
    }
    let timeout = Duration::from_secs(a.timeout_s.or(pkg.timeout_s).unwrap_or(DEFAULT_TIMEOUT_S));
    warm_oleans(&installed.join("lib").join("lean"));
    let tag = format!("{}.{}", sanitize(label), round.wrapping_add(1));
    let perf = |step: &str| a.instructions.then(|| logs.join(format!("{tag}.{step}.perf")));
    // A `timed` cache: the toolchain's cache command first, in the same timed build.
    let cache = if pkg.cache == CacheMode::Timed {
        let words = cache_command(a, label)?;
        let out = perf("cache");
        let mut cmd = command(installed, tc, &words[0], &words[1..], &ws, &env, out.as_deref());
        let s = measure::run(&mut cmd, timeout, &logs.join(format!("{tag}.cache.log")))?;
        if s.exit != Exit::Code(0) {
            return Err(format!("{}: {}; log {}", words.join(" "), s.exit, logs.join(format!("{tag}.cache.log")).display()));
        }
        Some((s, out.as_deref().and_then(perf_instructions)))
    } else {
        None
    };
    let log = logs.join(format!("{tag}.build.log"));
    let out = perf("build");
    let mut cmd = command(installed, tc, "lake", &build_args(pkg), &ws, &env, out.as_deref());
    let mut s: Sample = measure::run(&mut cmd, timeout, &log)?;
    let mut instructions = out.as_deref().and_then(perf_instructions);
    let ok = s.exit == Exit::Code(0);
    let cache_s = cache.as_ref().map(|(c, _)| c.wall_s);
    if let Some((c, ci)) = &cache {
        s.wall_s += c.wall_s;
        s.user_s += c.user_s;
        s.sys_s += c.sys_s;
        s.max_rss_kb = s.max_rss_kb.max(c.max_rss_kb);
        s.max_peaks(c);
        instructions = instructions.zip(*ci).map(|(a, b)| a + b);
    }
    let noop_wall_s = if ok && !a.no_noop {
        let noop_log = logs.join(format!("{tag}.noop.log"));
        let mut cmd = command(installed, tc, "lake", &build_args(pkg), &ws, &env, None);
        let n = measure::run(&mut cmd, timeout, &noop_log)?;
        (n.exit == Exit::Code(0)).then_some(n.wall_s)
    } else {
        None
    };
    let diagnostics = diagnostics(&log);
    let (env_wall_s, setup_file_wall_s) = if ok && a.lake_probes {
        let probe = |args: Vec<String>, step: &str| -> Result<Option<f64>, String> {
            let mut cmd = command(installed, tc, "lake", &args, &ws, &env, None);
            let n = measure::run(&mut cmd, timeout, &logs.join(format!("{tag}.{step}.log")))?;
            Ok((n.exit == Exit::Code(0)).then_some(n.wall_s))
        };
        let env_s = probe(vec!["env".into(), "true".into()], "env")?;
        // The last module the build reported, by its source file in the workspace or a package.
        let last = diagnostics_order(&log).into_iter().rev().find_map(|m| module_source(&ws, &m));
        let setup_s = match last {
            Some(file) => probe(vec!["setup-file".into(), file.to_string_lossy().to_string()], "setup-file")?,
            None => None,
        };
        (env_s, setup_s)
    } else {
        (None, None)
    };
    let output_files = if compare { outputs(&before, &tree) } else { BTreeMap::new() };
    if a.keep {
        let kept = work.join("kept").join(&key).join(&tag);
        remove(&kept)?;
        std::fs::create_dir_all(kept.parent().unwrap()).map_err(|e| e.to_string())?;
        std::fs::rename(&tree, &kept).map_err(|e| format!("{}: {e}", kept.display()))?;
    } else {
        remove(&tree)?;
    }
    if !a.warm_home {
        remove(&home)?;
    }
    Ok(Built {
        run: RunOut {
            exit: s.exit.to_string(),
            wall_s: s.wall_s,
            user_s: s.user_s,
            sys_s: s.sys_s,
            max_rss_mib: mib(s.max_rss_kb),
            peak_anon_mib: s.peak_anon_kb.map(mib),
            peak_pss_mib: s.peak_pss_kb.map(mib),
            leftover_s: s.leftover_s,
            noop_wall_s,
            env_wall_s,
            setup_file_wall_s,
            cache_s,
            instructions,
            peak_processes: s.peak_processes.clone(),
        },
        ok,
        first_error: if ok { None } else { first_error(&log) },
        diagnostics,
        output_files,
    })
}

fn side(label: &str, builds: Vec<Built>, compare: bool) -> SideResult {
    let n = builds.len().max(1) as f64;
    let mean = |f: fn(&RunOut) -> f64| builds.iter().map(|b| f(&b.run)).sum::<f64>() / n;
    let high = |f: fn(&RunOut) -> Option<f64>| builds.iter().filter_map(|b| f(&b.run)).reduce(f64::max);
    let failed = builds.iter().find(|b| !b.ok);
    let first = builds.first();
    let diagnostics = first.map(|b| b.diagnostics.clone()).unwrap_or_default();
    let modules: Vec<&Vec<String>> = diagnostics.iter().filter(|(k, _)| is_module(k)).map(|(_, v)| v).collect();
    let noops: Vec<f64> = builds.iter().filter_map(|b| b.run.noop_wall_s).collect();
    let mean_of = |f: fn(&RunOut) -> Option<f64>| {
        let v: Vec<f64> = builds.iter().filter_map(|b| f(&b.run)).collect();
        (!v.is_empty()).then(|| v.iter().sum::<f64>() / v.len() as f64)
    };
    SideResult {
        label: label.to_string(),
        ok: failed.is_none() && !builds.is_empty(),
        exit: failed.map_or_else(|| "0".to_string(), |b| b.run.exit.clone()),
        wall_s: mean(|r| r.wall_s),
        user_s: mean(|r| r.user_s),
        sys_s: mean(|r| r.sys_s),
        max_rss_mib: builds.iter().map(|b| b.run.max_rss_mib).fold(0.0, f64::max),
        peak_anon_mib: high(|r| r.peak_anon_mib),
        peak_pss_mib: high(|r| r.peak_pss_mib),
        noop_wall_s: (!noops.is_empty()).then(|| noops.iter().sum::<f64>() / noops.len() as f64),
        env_wall_s: mean_of(|r| r.env_wall_s),
        setup_file_wall_s: mean_of(|r| r.setup_file_wall_s),
        first_error: failed.and_then(|b| b.first_error.clone()),
        modules: modules.len(),
        modules_with_messages: modules.iter().filter(|m| !m.is_empty()).count(),
        outputs: if compare { first.map(|b| b.output_files.len()) } else { None },
        verdict: None,
        runs: builds.iter().map(|b| b.run.clone()).collect(),
        output_files: first.map(|b| b.output_files.clone()).unwrap_or_default(),
        diagnostics,
    }
}

/// How a toolchain's first build compares with the first toolchain's.
fn verdict(base: &SideResult, other: &SideResult, compare: bool) -> String {
    let mut diffs = vec![];
    if base.runs.first().map(|r| &r.exit) != other.runs.first().map(|r| &r.exit) {
        diffs.push(format!(
            "exit {} vs {}",
            other.runs.first().map_or("-", |r| r.exit.as_str()),
            base.runs.first().map_or("-", |r| r.exit.as_str())
        ));
    }
    match exactness(&base.diagnostics, &other.diagnostics) {
        Ok(n) => diffs.push(format!("exact ({n} modules)")),
        Err(e) => diffs.push(e),
    }
    let exact = diffs.len() == 1 && diffs[0].starts_with("exact");
    if compare {
        let keys: std::collections::BTreeSet<&String> = base.output_files.keys().chain(other.output_files.keys()).collect();
        let differing: Vec<&&String> = keys.iter().filter(|k| base.output_files.get(**k) != other.output_files.get(**k)).collect();
        if !differing.is_empty() {
            let shown: Vec<&str> = differing.iter().take(3).map(|k| k.as_str()).collect();
            diffs.push(format!("{} of {} output files differ ({})", differing.len(), keys.len(), shown.join(", ")));
        }
    }
    if exact && compare && diffs.len() == 1 {
        diffs.push("same files".into());
    }
    diffs.join("; ")
}

/// A copy of a toolchain, made once, renamed to `<work>/toolchain` for each of its builds.
struct Installed {
    parked: PathBuf,
}

/// An identity of a directory's contents without reading them: every entry's path with, for a
/// file, its length and modification time, and for a symbolic link, its target.
fn tree_id(root: &Path) -> String {
    let mut entries = vec![];
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let path = e.path();
            let rel = path.strip_prefix(root).unwrap_or(&path).to_string_lossy().to_string();
            let Ok(m) = std::fs::symlink_metadata(&path) else { continue };
            if m.is_dir() {
                stack.push(path);
            } else if m.file_type().is_symlink() {
                entries.push(format!("{rel} -> {}", std::fs::read_link(&path).map(|t| t.display().to_string()).unwrap_or_default()));
            } else {
                let mtime = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos());
                entries.push(format!("{rel} {} {mtime}", m.len()));
            }
        }
    }
    entries.sort();
    format!("{:016x}", crate::fsutil::bytes_digest(entries.join("\n").as_bytes()))
}

fn install(work: &Path, tc: &Toolchain) -> Result<Installed, String> {
    let parked = work.join("toolchains").join(&tc.id);
    let marker = work.join("toolchains").join(format!("{}.source", tc.id));
    let dir = tc.dir.canonicalize().map_err(|e| format!("{}: {e}", tc.dir.display()))?;
    // Copied again when anything in the toolchain changed (a rebuild in place).
    let source = format!("{} {}", dir.display(), tree_id(&dir));
    if parked.is_dir() && std::fs::read_to_string(&marker).is_ok_and(|s| s == source) {
        return Ok(Installed { parked });
    }
    remove(&parked)?;
    cow_copy(&dir, &parked)?;
    std::fs::write(&marker, source).map_err(|e| e.to_string())?;
    Ok(Installed { parked })
}

/// Runs `f` with `inst` renamed to `<work>/toolchain`, and renames it back.
fn with_installed<T>(work: &Path, inst: &Installed, f: impl FnOnce(&Path) -> T) -> Result<T, String> {
    let at = work.join("toolchain");
    if at.exists() {
        return Err(format!("{} is in use (another corpus run, or one interrupted: remove it)", at.display()));
    }
    std::fs::rename(&inst.parked, &at).map_err(|e| format!("{}: {e}", at.display()))?;
    let r = f(&at);
    std::fs::rename(&at, &inst.parked).map_err(|e| format!("{}: {e}", inst.parked.display()))?;
    Ok(r)
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct PackageReport {
    pub name: String,
    pub url: String,
    pub rev: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subdir: Option<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub category: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prepared: Option<Prepared>,
    /// Why the package was not built (its fetch or preparation failed).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    pub builds: Vec<SideResult>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ToolchainOut {
    pub label: String,
    pub spec: String,
    pub version: String,
    pub githash: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct CorpusReport {
    pub corpus: String,
    pub description: String,
    pub toolchain: String,
    pub machine: Machine,
    pub started_utc: String,
    /// Runs per toolchain, in ABBA order.
    pub runs: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jobs: Option<usize>,
    pub toolchains: Vec<ToolchainOut>,
    pub packages: Vec<PackageReport>,
}

fn ratio(base: Option<f64>, x: Option<f64>) -> String {
    match (base, x) {
        (Some(b), Some(x)) if x > 0.0 => format!(" ({:.2}×)", b / x),
        _ => String::new(),
    }
}

/// The report as Markdown: one row per package, with each toolchain's mean wall time and highest
/// peak anonymous memory and PSS, the first toolchain first; a ratio is the first toolchain's
/// figure divided by this one's (above 1: faster or lighter).
fn markdown(r: &CorpusReport) -> String {
    let mut s = format!("# corpus `{}`\n\n{}\n\n", r.corpus, r.description);
    let labels: Vec<&str> = r.toolchains.iter().map(|t| t.label.as_str()).collect();
    s.push_str(&format!(
        "{} run(s) per toolchain in ABBA order on {} ({} logical CPUs, {:.0} GiB); wall time is the mean of the runs, memory the highest peak of the process tree (anonymous memory / PSS, MiB).\n\n",
        r.runs, r.machine.cpu, r.machine.logical_cpus, r.machine.memory_gib
    ));
    s.push_str("| package | modules |");
    for l in &labels {
        s.push_str(&format!(" {l} s | {l} anon / PSS |"));
    }
    s.push_str(" compatibility |\n|---|--:|");
    for _ in &labels {
        s.push_str("--:|--:|");
    }
    s.push_str("---|\n");
    for p in &r.packages {
        let name = if p.rev.is_empty() {
            p.name.clone()
        } else {
            let short = &p.rev[..10.min(p.rev.len())];
            match &p.subdir {
                Some(d) => format!("[{} @ {short}]({}/tree/{}/{d})", p.name, p.url, p.rev),
                None => format!("[{} @ {short}]({}/tree/{})", p.name, p.url, p.rev),
            }
        };
        let b0 = p.builds.first().filter(|b| b.ok);
        s.push_str(&format!("| {name} | {} |", b0.map_or("".into(), |b| b.modules.to_string())));
        for (k, l) in labels.iter().enumerate() {
            match p.builds.iter().find(|b| b.label == *l) {
                Some(b) if b.ok => {
                    let rt = if k == 0 { String::new() } else { ratio(b0.map(|b| b.wall_s), Some(b.wall_s)) };
                    let mem = match (b.peak_anon_mib, b.peak_pss_mib) {
                        (Some(a), Some(p)) => format!("{a:.0} / {p:.0}"),
                        _ => format!("{:.0} (max RSS)", b.max_rss_mib),
                    };
                    s.push_str(&format!(" {:.1}{rt} | {mem} |", b.wall_s));
                }
                Some(b) => s.push_str(&format!(" failed ({}) | |", b.exit)),
                None => s.push_str(" - | - |"),
            }
        }
        let result = match &p.error {
            Some(e) => format!("not built: {}", e.lines().next().unwrap_or("")),
            None => p
                .builds
                .iter()
                .skip(1)
                .filter_map(|b| b.verdict.as_ref().map(|v| if labels.len() > 2 { format!("{}: {v}", b.label) } else { v.clone() }))
                .collect::<Vec<_>>()
                .join("; "),
        };
        s.push_str(&format!(" {} |\n", result.replace('|', "\\|")));
    }
    s
}

fn run(suite: &Path, a: &CorpusRunArgs) -> Result<(), String> {
    let (name, m) = select_manifest(suite, &a.select)?;
    let pkgs = selected(&m, &a.select);
    if pkgs.is_empty() {
        return Err("no package matches --filter and --exclude".into());
    }
    if a.runs == 0 {
        return Err("--runs must be at least 1".into());
    }
    let n = a.toolchain.len();
    let labels: Vec<String> = match a.label.len() {
        0 => a.toolchain.iter().map(|s| toolchain::label(s)).collect(),
        k if k == n => a.label.clone(),
        k => return Err(format!("give --label once per --toolchain ({n} toolchains, {k} labels)")),
    };
    for (i, l) in labels.iter().enumerate() {
        if labels[..i].contains(l) {
            return Err(format!("two toolchains have the label {l}; use --label"));
        }
    }
    let tcs: Vec<Toolchain> = a.toolchain.iter().map(|s| toolchain::resolve(s)).collect::<Result<_, _>>()?;
    let work = if a.work_dir.is_absolute() { a.work_dir.clone() } else { suite.join(&a.work_dir) };
    std::fs::create_dir_all(&work).map_err(|e| format!("{}: {e}", work.display()))?;
    let work = work.canonicalize().map_err(|e| e.to_string())?;
    let installed: Vec<Installed> = tcs.iter().map(|tc| install(&work, tc)).collect::<Result<_, _>>()?;
    std::fs::create_dir_all(&a.out_dir).map_err(|e| format!("{}: {e}", a.out_dir.display()))?;
    let file = format!("corpus-{}", name.replace('/', "-"));
    let (json, md) = (a.out_dir.join(format!("{file}.json")), a.out_dir.join(format!("{file}.md")));
    let (_, started_utc) = machine::now_utc();
    let mut report = CorpusReport {
        corpus: name.clone(),
        description: m.description.clone(),
        toolchain: m.toolchain.clone(),
        machine: machine::describe(),
        started_utc,
        runs: a.runs,
        jobs: a.jobs,
        toolchains: tcs
            .iter()
            .zip(&labels)
            .map(|(t, l)| ToolchainOut { label: l.clone(), spec: t.spec.clone(), version: t.version.clone(), githash: t.githash.clone() })
            .collect(),
        packages: vec![],
    };
    for (i, pkg) in pkgs.iter().enumerate() {
        eprintln!("[{:3}/{}] {}{}", i + 1, pkgs.len(), pkg.name, pkg.subdir.as_ref().map_or(String::new(), |d| format!(" ({d})")));
        let logs = work.join("logs").join(pkg.key());
        std::fs::create_dir_all(&logs).map_err(|e| e.to_string())?;
        let mut pr = PackageReport {
            name: pkg.name.clone(),
            url: pkg.url.clone(),
            rev: pkg.rev.clone(),
            subdir: pkg.subdir.clone(),
            category: pkg.category.clone(),
            prepared: None,
            error: None,
            builds: vec![],
        };
        match with_installed(&work, &installed[0], |at| prepare(suite, &m, pkg, &work, at, &tcs[0], &logs))? {
            Err(e) => {
                eprintln!("    not built: {}", e.lines().next().unwrap_or(""));
                pr.error = Some(e);
            }
            Ok(prepared) => {
                // ABBA: the toolchains in order on even rounds, in reverse on odd ones, so that
                // drifts of the machine and the position in a round weigh on them alike.
                let mut builds: Vec<Vec<Built>> = (0..n).map(|_| vec![]).collect();
                // `--warm-home`: one untimed build per toolchain fills its home first.
                if a.warm_home {
                    for j in 0..n {
                        with_installed(&work, &installed[j], |at| {
                            build(pkg, &prepared, &work, at, &tcs[j], &labels[j], WARMUP_ROUND, a, &logs)
                        })??;
                    }
                }
                'rounds: for round in 0..a.runs {
                    let order: Vec<usize> = if round % 2 == 0 { (0..n).collect() } else { (0..n).rev().collect() };
                    for j in order {
                        let r = with_installed(&work, &installed[j], |at| {
                            build(pkg, &prepared, &work, at, &tcs[j], &labels[j], round, a, &logs)
                        })?;
                        match r {
                            Ok(b) => {
                                eprintln!(
                                    "    {:12} run {} {:>8.1} s  anon {:>7} MiB  PSS {:>7} MiB  {}{}",
                                    labels[j],
                                    round + 1,
                                    b.run.wall_s,
                                    b.run.peak_anon_mib.map_or("-".into(), |x| format!("{x:.0}")),
                                    b.run.peak_pss_mib.map_or("-".into(), |x| format!("{x:.0}")),
                                    if b.ok { "ok".to_string() } else { b.run.exit.clone() },
                                    b.run.noop_wall_s.map_or(String::new(), |w| format!("  (no-op {w:.1} s)"))
                                );
                                builds[j].push(b);
                            }
                            Err(e) => {
                                pr.error = Some(format!("{}: {e}", labels[j]));
                                break 'rounds;
                            }
                        }
                    }
                }
                pr.builds = builds.into_iter().zip(&labels).map(|(b, l)| side(l, b, a.compare)).collect();
                if pr.builds.len() > 1 {
                    let base = pr.builds[0].clone();
                    for b in pr.builds.iter_mut().skip(1) {
                        let v = verdict(&base, b, a.compare);
                        eprintln!("    {:12} {v}", b.label);
                        b.verdict = Some(v);
                    }
                }
                pr.prepared = Some(prepared);
            }
        }
        report.packages.push(pr);
        // Rewritten after every package: an interrupted run keeps what it measured.
        std::fs::write(&json, serde_json::to_string_pretty(&report).unwrap() + "\n").map_err(|e| format!("{}: {e}", json.display()))?;
        std::fs::write(&md, markdown(&report)).map_err(|e| format!("{}: {e}", md.display()))?;
    }
    eprintln!("wrote {} and {}", json.display(), md.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pkg(name: &str, rev: &str, url: &str) -> Package {
        Package { name: name.into(), url: url.into(), rev: rev.into(), ..Default::default() }
    }

    fn manifest(packages: Vec<Package>) -> Manifest {
        Manifest { description: "d".into(), toolchain: "leanprover/lean4:v4.36.0".into(), mathlib: None, packages }
    }

    const REV: &str = "0123456789abcdef0123456789abcdef01234567";

    #[test]
    fn manifests_name_public_hosts_and_full_commits() {
        assert!(validate(&manifest(vec![pkg("a/b", REV, "https://github.com/a/b")])).is_ok());
        assert!(validate(&manifest(vec![pkg("a/b", "0123abc", "https://github.com/a/b")])).is_err());
        assert!(validate(&manifest(vec![pkg("a/b", REV, "https://example.internal/a/b")])).is_err());
        assert!(validate(&manifest(vec![pkg("a/b", REV, "http://github.com/a/b")])).is_err());
        let mut p = pkg("a/b", REV, "https://github.com/a/b");
        p.subdir = Some("../x".into());
        assert!(validate(&manifest(vec![p])).is_err());
        let twice = vec![pkg("a/b", REV, "https://github.com/a/b"), pkg("a/b", REV, "https://github.com/a/b")];
        assert!(validate(&manifest(twice)).is_err());
    }

    #[test]
    fn every_corpus_of_the_suite_is_valid() {
        let suite = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let all = corpora(suite).unwrap();
        assert!(!all.is_empty());
        for (name, path) in all {
            let m = load(&path).unwrap_or_else(|e| panic!("{name}: {e}"));
            let version = name.split('/').next().unwrap();
            assert_eq!(m.toolchain, format!("leanprover/lean4:{version}"), "{name}: its directory names its toolchain");
            for p in m.packages.iter().filter_map(|p| p.path.as_ref()) {
                let dir = suite.join(CORPORA).join(p);
                assert!(dir.join("lakefile.toml").is_file() || dir.join("lakefile.lean").is_file(), "{name}: {p} is no Lake project");
                assert!(dir.join("lake-manifest.json").is_file(), "{name}: {p} pins no dependencies");
            }
        }
    }

    #[test]
    fn diagnostics_are_per_module_without_progress_or_timings() {
        let dir = std::env::temp_dir().join(format!("lean-bench-corpus-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("a.log");
        std::fs::write(
            &log,
            "info: w: no previous manifest, creating one from scratch\n\u{1b}[32m✔ [3/9] Built A (1.2s)\u{1b}[0m\n⚠ [4/9] Built B (3.4s)\nwarning: B.lean:3:4: unused variable `x`\n✖ [5/9] Building C\ntrace: .> LEAN_PATH=/x/y lean C.lean\nerror: C.lean:1:0: unknown identifier 'y'\nerror: Lean exited with code 1\nSome required targets logged failures:\n- C\nerror: build failed\n",
        )
        .unwrap();
        let log2 = dir.join("b.log");
        std::fs::write(
            &log2,
            "⚠ [4/9] Built B (9.9s)\nwarning: B.lean:3:4: unused variable `x`\n✔ [3/9] Built A (850ms)\n✖ [5/9] Building C (1m 3s)\ntrace: .> LEAN_PATH=/other lean C.lean\nerror: C.lean:1:0: unknown identifier 'y'\nerror: Lean exited with code 1\n",
        )
        .unwrap();
        let (a, b) = (diagnostics(&log), diagnostics(&log2));
        assert_eq!(a, b);
        assert_eq!(a["A"], Vec::<String>::new());
        assert_eq!(a["B"], vec!["warning: B.lean:3:4: unused variable `x`"]);
        assert_eq!(exactness(&a, &b), Ok(3));
        let log3 = dir.join("c.log");
        std::fs::write(&log3, "✔ [3/9] Built A (1.2s)\n✔ [4/9] Built B (3.4s)\n✔ [5/9] Built C\n").unwrap();
        assert_eq!(exactness(&a, &diagnostics(&log3)), Err("2 of 3 modules differ (B, C)".to_string()));
        assert_eq!(progress_line("✔ [12/40] Built Mathlib.Order.Basic (1.2s)"), Some(("Built", "Mathlib.Order.Basic")));
        assert_eq!(progress_line("✔ [2/3] Ran mathlib:extraDep"), Some(("Ran", "mathlib:extraDep")));
        assert!(!is_module("mathlib:extraDep"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn outputs_are_the_files_a_build_wrote_but_traces() {
        let dir = std::env::temp_dir().join(format!("lean-bench-outputs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(".lake/build")).unwrap();
        std::fs::write(dir.join("kept.lean"), "x").unwrap();
        std::fs::write(dir.join("gone.olean"), "y").unwrap();
        let before = stamps(&dir);
        std::fs::write(dir.join(".lake/build/A.olean"), "a").unwrap();
        std::fs::write(dir.join(".lake/build/A.trace"), "t").unwrap();
        std::fs::remove_file(dir.join("gone.olean")).unwrap();
        let out = outputs(&before, &dir);
        assert_eq!(out.keys().cloned().collect::<Vec<_>>(), vec![".lake/build/A.olean", "gone.olean"]);
        assert!(out["gone.olean"].is_none());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn retargeting_takes_mathlibs_dependency_revisions() {
        let dir = std::env::temp_dir().join(format!("lean-bench-retarget-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("lake-manifest.json"),
            r#"{"name": "w", "packages": [{"name": "mathlib", "rev": "old"}, {"name": "batteries", "rev": "b1"}, {"name": "own", "rev": "o"}]}"#,
        )
        .unwrap();
        let reference = dir.join("ref.json");
        std::fs::write(&reference, r#"{"packages": [{"name": "batteries", "rev": "b2"}, {"name": "aesop", "rev": "a2"}]}"#).unwrap();
        retarget_mathlib(&dir, &reference, "new").unwrap();
        let v = read_json(&dir.join("lake-manifest.json")).unwrap();
        let revs: Vec<(String, String)> = v["packages"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| (p["name"].as_str().unwrap().into(), p["rev"].as_str().unwrap().into()))
            .collect();
        assert_eq!(
            revs,
            vec![
                ("mathlib".into(), "new".into()),
                ("batteries".into(), "b2".into()),
                ("own".into(), "o".into()),
                ("aesop".into(), "a2".into())
            ]
        );
        assert_eq!(mathlib_pin(&dir).as_deref(), Some("new"));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
