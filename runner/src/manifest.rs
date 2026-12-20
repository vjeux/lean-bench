//! The suite: one folder per benchmark under `benchmarks/`, each described by its `bench.toml`.

use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    /// `lean <args> <path>`: a file that needs nothing beyond Lean core.
    Lean,
    /// `lean <args> <path>` with the `LEAN_PATH` of the Mathlib Lake project
    /// (what `lake env lean <path>` does there).
    Mathlib,
    /// `lake build` in a fresh copy of the Lake project at `path`.
    LakeBuild,
    /// Builds the Lake project at `path` once (untimed), then times running
    /// its executable `exe` with `args`.
    LakeExe,
    /// Warm `lake build` once (untimed), then time a no-op rebuild plus incremental edits.
    LakeInc,
    /// Persistent `lean --server` session timing sequential mid-proof LSP `didChange` edits.
    LspEdit,
    /// Repeated CLI `lean` invocations timing sequential mid-proof edits (cold vs daemon).
    CliEdit,
    /// Proof-search probes (DSP portfolio / backtracking tactic tree) over `lean --server`.
    ProofSearch,
    /// `clients` concurrent `lean --server` sessions, each checking its share of the probes (the
    /// probes of every `clients`-th hole) on its own copy of the file, as an AI prover harness
    /// with several workers on one header does.
    MultiClient,
    /// `<toolchain>/bin/<tool> <args>` in the directory `path` (with Mathlib's `LEAN_PATH` when
    /// `mathlib`), e.g. `leanchecker`.
    Tool,
    /// A cold start of the Mathlib project `path` from a remote build cache served by the runner
    /// over throttled loopback HTTP (see `restore.rs`).
    CacheRestore,
    /// One `lean --server` opening `copies` copies of a file at once, timed until every copy's
    /// diagnostics are in: an editor opening several files.
    LspOpen,
    /// The program `exe` of the Lake package at `repo`@`rev` (fetched and built once per
    /// toolchain, with its Lake), driven over the JSON protocol of leanprover-community/repl:
    /// the first command of the file `path` (its imports), then each of the others in that
    /// environment, as a prover harness checks proofs.
    Repl,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Lean => "lean",
            Kind::Mathlib => "mathlib",
            Kind::LakeBuild => "lake-build",
            Kind::LakeExe => "lake-exe",
            Kind::LakeInc => "lake-inc",
            Kind::LspEdit => "lsp-edit",
            Kind::CliEdit => "cli-edit",
            Kind::ProofSearch => "proof-search",
            Kind::MultiClient => "multi-client",
            Kind::Tool => "tool",
            Kind::CacheRestore => "cache-restore",
            Kind::LspOpen => "lsp-open",
            Kind::Repl => "repl",
        }
    }
}

/// What ends the check of an edit in a `lean --server` session (`lsp-edit`, `proof-search`,
/// `multi-client`).
#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "kebab-case")]
pub enum LspWait {
    /// `textDocument/waitForDiagnostics`: every command of the version processed (Lean's meaning).
    #[default]
    Diagnostics,
    /// `$/lean/fileProgress` with nothing left processing for the version, and its diagnostics: what
    /// an editor shows as done.
    Progress,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct EditStep {
    pub find: String,
    pub replace: String,
    #[serde(default)]
    pub goal_line: Option<u32>,
    #[serde(default)]
    pub goal_col: Option<u32>,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct SearchProbe {
    pub find: String,
    pub replace: String,
    #[serde(default = "default_true")]
    pub expect_ok: bool,
    #[serde(default)]
    pub keep: bool,
    #[serde(default)]
    pub goal_line: Option<u32>,
    #[serde(default)]
    pub goal_col: Option<u32>,
}

fn default_true() -> bool {
    true
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Bench {
    /// The name of the benchmark's folder under `benchmarks/`.
    #[serde(skip_deserializing)]
    pub name: String,
    /// What the program mostly stresses; results are also aggregated per category.
    pub category: String,
    pub kind: Kind,
    /// File (for `lean`, `mathlib`, `lsp-edit`, `cli-edit`, `proof-search`, `multi-client`) or Lake
    /// project directory, relative to the benchmark's folder in its `bench.toml` (default: the folder
    /// itself) and relative to the suite once loaded.
    #[serde(default = "default_path")]
    pub path: String,
    /// Extra arguments: to `lean` for `lean`/`mathlib`/interactive, to the executable for `lake-exe`.
    #[serde(default)]
    pub args: Vec<String>,
    /// Executable target name for `lake-exe`.
    #[serde(default)]
    pub exe: Option<String>,
    /// Whether an interactive benchmark (`lsp-edit`/`cli-edit`/`proof-search`) needs Mathlib's `LEAN_PATH`.
    #[serde(default)]
    pub mathlib: bool,
    /// File inside a `lake-inc` project to modify for incremental rebuild steps.
    #[serde(default)]
    pub edit_file: Option<String>,
    /// Ordered edit steps for `lsp-edit`, `cli-edit`, or `lake-inc`.
    #[serde(default)]
    pub edits: Vec<EditStep>,
    /// Ordered proof-search probes for `proof-search`.
    #[serde(default)]
    pub probes: Vec<SearchProbe>,
    /// Substrings that must all appear in the program's output for a run to count.
    #[serde(default)]
    pub expect: Vec<String>,
    /// A file in the benchmark's folder that the program's whole output (standard output and
    /// error) must equal byte for byte for a run to count, once each `measurement: NAME ...` line
    /// is cut to its name on both sides (the timings Lean's `tests/compile_bench` programs print,
    /// which its own harness cuts the same way).
    #[serde(default)]
    pub expect_output: Option<String>,
    /// Environment variables of every timed run (for example `LEAN_STACK_SIZE_KB`, which Lean's
    /// runtime reads for the main thread's stack).
    #[serde(default)]
    pub env: std::collections::BTreeMap<String, String>,
    /// For `lsp-edit`, `proof-search` and `multi-client`: what ends the check of an edit
    /// (`LEAN_BENCH_LSP_WAIT=diagnostics|progress` overrides it for every benchmark).
    #[serde(default)]
    pub wait: LspWait,
    /// Concurrent sessions of a `multi-client` benchmark.
    #[serde(default = "default_clients")]
    pub clients: usize,
    /// For `lake-build`: also time a no-op `lake build` right after the cold one (the two are
    /// summed), as a fresh checkout followed by a second build does.
    #[serde(default)]
    pub noop: bool,
    /// For `tool`: the toolchain binary to run (`bin/<tool>`).
    #[serde(default)]
    pub tool: Option<String>,
    /// For `cache-restore`: the loopback server's bandwidth (Mbit/s) and delay per request (ms).
    #[serde(default = "default_throttle_mbps")]
    pub throttle_mbps: u64,
    #[serde(default = "default_rtt_ms")]
    pub rtt_ms: u64,
    /// For `lean`, `mathlib` and `tool`: every timed run starts from an empty home (`HOME` and
    /// `XDG_CACHE_HOME`), so that what a toolchain does on a user's first run (filling its caches)
    /// is timed.
    #[serde(default)]
    pub fresh_home: bool,
    /// For `lean` and `mathlib`: several files, each checked by a `lean` of its own, in order; a
    /// run's time is their sum. A path starting with `mathlib:` is relative to the sources of the
    /// toolchain's Mathlib (`mathlib:Mathlib/Order/Basic.lean`), as `path` can be for `lsp-edit` and
    /// `cli-edit`.
    #[serde(default)]
    pub files: Vec<String>,
    /// For `lsp-open`: how many copies of the file the session opens.
    #[serde(default = "default_copies")]
    pub copies: usize,
    /// For `repl`: the public repository of the Lake package that builds `exe`, and its commit.
    #[serde(default)]
    pub repo: Option<String>,
    #[serde(default)]
    pub rev: Option<String>,
    /// Per-run timeout in seconds.
    #[serde(default = "default_timeout")]
    pub timeout_s: u64,
    /// Where the program comes from.
    pub source: String,
    /// One line on what the program does.
    pub description: String,
}

fn default_path() -> String {
    ".".into()
}

fn default_timeout() -> u64 {
    900
}

fn default_clients() -> usize {
    4
}

fn default_copies() -> usize {
    1
}

fn default_throttle_mbps() -> u64 {
    100
}

fn default_rtt_ms() -> u64 {
    30
}

/// The directory of the benchmarks, one folder each, in the suite.
pub const BENCHMARKS: &str = "benchmarks";

/// The Lake project requiring Mathlib that the Mathlib benchmarks share (a folder name starting
/// with `_` holds no benchmark).
pub const MATHLIB_PROJECT: &str = "benchmarks/_mathlib";

/// The prefix of a path in the sources of the toolchain's Mathlib (`mathlib:Mathlib/Order/Basic.lean`),
/// for the `path` of `lsp-edit` and `cli-edit` and the `files` of `lean` and `mathlib`.
pub const MATHLIB_SOURCES: &str = "mathlib:";

/// The order of the categories in listings and results; any other category comes after them.
const CATEGORIES: [&str; 14] = [
    "tactics",
    "elaboration",
    "kernel",
    "compiler",
    "runtime",
    "compiled",
    "programs",
    "build",
    "incremental",
    "search",
    "prover",
    "mathlib",
    "workflow",
    "setup",
];

pub struct Manifest {
    pub bench: Vec<Bench>,
}

/// Loads every `benchmarks/<name>/bench.toml` of the suite, by category, then by name.
pub fn load(suite: &Path) -> Result<Manifest, String> {
    let root = suite.join(BENCHMARKS);
    let rd = std::fs::read_dir(&root).map_err(|e| format!("{}: {e}", root.display()))?;
    let mut bench = vec![];
    for e in rd {
        let e = e.map_err(|e| format!("{}: {e}", root.display()))?;
        let name = e.file_name().to_string_lossy().to_string();
        if name.starts_with('_') || name.starts_with('.') || !e.path().is_dir() {
            continue;
        }
        let file = e.path().join("bench.toml");
        let text = std::fs::read_to_string(&file).map_err(|err| format!("{}: {err}", file.display()))?;
        let mut b: Bench = toml::from_str(&text).map_err(|err| format!("{}: {err}", file.display()))?;
        b.path = if b.path == "." {
            format!("{BENCHMARKS}/{name}")
        } else if b.path.starts_with(MATHLIB_SOURCES) {
            b.path.clone()
        } else {
            format!("{BENCHMARKS}/{name}/{}", b.path)
        };
        b.name = name;
        bench.push(b);
    }
    let rank = |c: &str| CATEGORIES.iter().position(|k| *k == c).unwrap_or(CATEGORIES.len());
    bench.sort_by(|a, b| (rank(&a.category), &a.category, &a.name).cmp(&(rank(&b.category), &b.category, &b.name)));
    if bench.is_empty() {
        return Err(format!("{}: no benchmark folder with a bench.toml", root.display()));
    }
    let m = Manifest { bench };
    for b in &m.bench {
        let p = suite.join(&b.path);
        match b.kind {
            Kind::Lean | Kind::Mathlib if !b.files.is_empty() => {
                for f in b.files.iter().filter(|f| !f.starts_with(MATHLIB_SOURCES)) {
                    if !p.join(f).is_file() {
                        return Err(format!("{}: {} is not a file", b.name, p.join(f).display()));
                    }
                }
            }
            Kind::LspEdit | Kind::CliEdit if b.path.starts_with(MATHLIB_SOURCES) => {
                if !b.mathlib {
                    return Err(format!("{}: a `mathlib:` path needs `mathlib = true`", b.name));
                }
            }
            Kind::Lean | Kind::Mathlib | Kind::LspEdit | Kind::CliEdit | Kind::ProofSearch | Kind::MultiClient | Kind::LspOpen | Kind::Repl
                if !p.is_file() =>
            {
                return Err(format!("{}: {} is not a file", b.name, p.display()))
            }
            Kind::LakeBuild | Kind::LakeExe | Kind::LakeInc | Kind::CacheRestore
                if !p.join("lakefile.toml").is_file() && !p.join("lakefile.lean").is_file() =>
            {
                return Err(format!("{}: {} holds no lakefile.toml or lakefile.lean", b.name, p.display()))
            }
            Kind::Tool if !p.is_dir() => return Err(format!("{}: {} is not a directory", b.name, p.display())),
            _ => {}
        }
        if b.kind == Kind::LakeExe && b.exe.is_none() {
            return Err(format!("{}: kind lake-exe needs `exe`", b.name));
        }
        if let Some(f) = &b.expect_output {
            let file = suite.join(BENCHMARKS).join(&b.name).join(f);
            if !file.is_file() {
                return Err(format!("{}: expect_output {} is not a file", b.name, file.display()));
            }
        }
        if matches!(b.kind, Kind::LspEdit | Kind::CliEdit) && b.edits.is_empty() {
            return Err(format!("{}: kind {} needs `edits`", b.name, b.kind.as_str()));
        }
        if matches!(b.kind, Kind::ProofSearch | Kind::MultiClient) && b.probes.is_empty() {
            return Err(format!("{}: kind {} needs `probes`", b.name, b.kind.as_str()));
        }
        if b.kind == Kind::MultiClient && b.clients == 0 {
            return Err(format!("{}: kind multi-client needs `clients` > 0", b.name));
        }
        if b.kind == Kind::Tool && b.tool.is_none() {
            return Err(format!("{}: kind tool needs `tool`", b.name));
        }
        if b.noop && b.kind != Kind::LakeBuild {
            return Err(format!("{}: `noop` is for kind lake-build", b.name));
        }
        if !b.files.is_empty() && !matches!(b.kind, Kind::Lean | Kind::Mathlib) {
            return Err(format!("{}: `files` is for kinds lean and mathlib", b.name));
        }
        if b.files.iter().any(|f| f.starts_with(MATHLIB_SOURCES)) && b.kind != Kind::Mathlib {
            return Err(format!("{}: `mathlib:` files are for kind mathlib", b.name));
        }
        if b.fresh_home && !matches!(b.kind, Kind::Lean | Kind::Mathlib | Kind::Tool) {
            return Err(format!("{}: `fresh_home` is for kinds lean, mathlib and tool", b.name));
        }
        if b.kind == Kind::Repl {
            let repo = b.repo.as_deref().unwrap_or("");
            let host_ok = ["https://github.com/", "https://gitlab.com/", "https://codeberg.org/"].iter().any(|h| repo.starts_with(h));
            let rev_ok = b.rev.as_deref().is_some_and(|r| r.len() == 40 && r.chars().all(|c| c.is_ascii_hexdigit()));
            if !host_ok || !rev_ok || b.exe.is_none() {
                return Err(format!("{}: kind repl needs `repo` (a public https repository), `rev` (a full commit) and `exe`", b.name));
            }
        }
        if b.kind == Kind::LspOpen && b.copies == 0 {
            return Err(format!("{}: kind lsp-open needs `copies` > 0", b.name));
        }
        if b.kind == Kind::CacheRestore && (!b.mathlib || b.throttle_mbps == 0) {
            return Err(format!("{}: kind cache-restore needs `mathlib = true` and `throttle_mbps` > 0", b.name));
        }
    }
    Ok(m)
}

pub fn list(suite: &Path) -> Result<(), String> {
    let m = load(suite)?;
    let w = m.bench.iter().map(|b| b.name.len()).max().unwrap_or(0);
    let wc = m.bench.iter().map(|b| b.category.len()).max().unwrap_or(0);
    for b in &m.bench {
        println!(
            "{:w$}  {:wc$}  {:10}  {}",
            b.name,
            b.category,
            b.kind.as_str(),
            b.description
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_benchmark_folder_of_the_suite_loads() {
        let suite = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let m = load(suite).unwrap();
        let folders = std::fs::read_dir(suite.join(BENCHMARKS))
            .unwrap()
            .flatten()
            .filter(|e| e.path().is_dir() && !e.file_name().to_string_lossy().starts_with('_'))
            .count();
        assert_eq!(m.bench.len(), folders);
        assert!(suite.join(MATHLIB_PROJECT).join("lakefile.toml").is_file());
        for b in &m.bench {
            assert!(
                b.path.starts_with(&format!("{BENCHMARKS}/{}", b.name)) || b.path.starts_with(MATHLIB_SOURCES),
                "{}: {}",
                b.name,
                b.path
            );
            assert!(CATEGORIES.contains(&b.category.as_str()), "{}: category {}", b.name, b.category);
        }
    }
}
