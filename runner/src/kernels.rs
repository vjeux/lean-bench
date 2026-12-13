//! `kernels`: the suite's programs as exports for independent Lean kernels (proof checkers),
//! and the results of running the checkers of the Lean Kernel Arena on them.
//!
//! - `export` compiles every program with a toolchain, lists the constants that the program's
//!   own modules declare, and exports those and their dependency closure in the NDJSON format
//!   of lean4export, with the toolchain's own `leanexport`.
//! - `arena-tests` writes the exports as the test group `tests/lean-bench/` of a Lean Kernel
//!   Arena checkout, whose harness (`lka.py run`) runs and measures the checkers.
//! - `collect` gathers the arena's results on one machine, with the descriptions of the
//!   checkers and of the machine, into one JSON file; `merge` combines those of several
//!   machines.
//! - `table` renders merged results as the Markdown tables of the README.

use crate::fsutil::{copy_tree, remove_tree};
use crate::machine::{self, Machine};
use crate::manifest::{self, Bench, Kind};
use crate::measure;
use crate::toolchain::{self, Toolchain};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ffi::OsString;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[derive(clap::Args)]
pub struct KernelsArgs {
    #[command(subcommand)]
    cmd: KernelsCmd,
}

#[derive(clap::Subcommand)]
enum KernelsCmd {
    /// Export every program (the constants of its own modules and their dependency closure)
    /// in lean4export's NDJSON format.
    Export(ExportArgs),
    /// Export the own constants of modules of any Lake project (a program outside the suite).
    ExportModule(ExportModuleArgs),
    /// Write the exports as the test group `tests/lean-bench/` of a Lean Kernel Arena checkout.
    ArenaTests(ArenaTestsArgs),
    /// Gather the arena's results on the lean-bench tests on this machine into one JSON file.
    Collect(CollectArgs),
    /// Combine files written by `collect` on several machines into one.
    Merge(MergeArgs),
    /// Print merged results as the Markdown tables of the README.
    Table(TableArgs),
}

/// `export` and `arena-tests` need the suite (bench.toml); the other subcommands only read and
/// write the files they are given, so they also run on machines without a checkout.
pub fn kernels(suite: Result<PathBuf, String>, args: &KernelsArgs) -> Result<(), String> {
    match &args.cmd {
        KernelsCmd::Export(a) => export(&suite?, a),
        KernelsCmd::ExportModule(a) => export_module(a),
        KernelsCmd::ArenaTests(a) => arena_tests(&suite?, a),
        KernelsCmd::Collect(a) => collect(a),
        KernelsCmd::Merge(a) => merge(a),
        KernelsCmd::Table(a) => table(a),
    }
}

// ---------------------------------------------------------------------------------------------
// export
// ---------------------------------------------------------------------------------------------

#[derive(clap::Args)]
pub struct ExportArgs {
    /// Toolchain that compiles the programs and exports them with its `leanexport` (an elan
    /// name such as `leanprover/lean4:v4.35.0`, or a toolchain directory). The Mathlib programs
    /// need its Mathlib project prepared first (`lean-bench setup --filter mathlib/`).
    #[arg(long)]
    pub toolchain: String,
    /// Directory for the exports (`core-simp.ndjson`, …) and their description `exports.json`.
    #[arg(long)]
    pub out_dir: PathBuf,
    /// Only export programs whose name contains one of these substrings.
    #[arg(long)]
    pub filter: Vec<String>,
    /// Skip programs whose name contains one of these substrings.
    #[arg(long)]
    pub exclude: Vec<String>,
}

/// One export, as recorded in `exports.json`.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ExportInfo {
    /// The program, as named in bench.toml (`core/simp`).
    pub program: String,
    /// The export's file name (`core-simp.ndjson`).
    pub file: String,
    pub category: String,
    /// Where a program from outside the suite comes from (`export-module --source`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// The modules whose constants were exported.
    pub modules: Vec<String>,
    /// How the root constants were chosen.
    pub roots_from: String,
    /// Number of root constants given to `leanexport`; the rest of the export is their
    /// dependency closure.
    pub roots: usize,
    /// Constants of the modules with internal names (compiler and elaborator helpers such as
    /// `_unsafe_rec`, `_sunfold` or macro implementations), which are not roots, as with
    /// `leanexport`'s own default; they are in the export only if a root uses them.
    pub internal_not_roots: usize,
    /// `example`s that were given names so that their terms are constants of the module and
    /// get exported: `theorem lean_bench_example_<line>`, or `noncomputable def …` for an
    /// example without a type.
    pub examples_named: usize,
    pub bytes: u64,
    pub lines: u64,
    pub sha256: String,
    /// Declaration records in the export by kind (`def`, `thm`, `inductive` blocks, …).
    pub declarations: BTreeMap<String, u64>,
    /// The axioms declared in the export.
    pub axioms: Vec<String>,
    pub lean_version: String,
    pub lean_githash: String,
    pub format_version: String,
    /// Wall time of compiling the program and of exporting it (setup, not measured further).
    pub compile_s: f64,
    pub export_s: f64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ExportsFile {
    pub suite: String,
    pub format: u32,
    pub toolchain: String,
    pub lean_version: String,
    pub lean_githash: String,
    pub exports: Vec<ExportInfo>,
}

/// Lists the constants that the modules given as arguments declare themselves (their
/// `ModuleData.constNames`, not their imports'), one per line: `R <name>` for a root of the
/// export, `I <name>` for an internal name, `U <name>` for a name that `leanexport`'s command
/// line cannot express (it parses each name with `Syntax.decodeNameLit`, so a name is printed
/// only if that gives it back).
const LISTER: &str = r#"import Lean
open Lean

def main (args : List String) : IO UInt32 := do
  initSearchPath (← findSysroot)
  let mods := args.toArray.map fun m => (Syntax.decodeNameLit ("`" ++ m)).get!
  let env ← importModules (mods.map fun m => { module := m }) {} (loadExts := false)
  for m in mods do
    let some idx := env.getModuleIdx? m
      | throw (IO.userError s!"module {m} is not imported")
    for n in env.header.moduleData[idx.toNat]!.constNames do
      let s := n.toString (escape := true)
      if n.isInternal then
        IO.println s!"I {s}"
      else if Syntax.decodeNameLit ("`" ++ s) == some n then
        IO.println s!"R {s}"
      else
        IO.println s!"U {repr n}"
  return 0
"#;

const STEP_TIMEOUT: Duration = Duration::from_secs(4 * 3600);

/// The toolchain's `bin` first on `PATH`, and no inherited Lean/Lake/elan variables.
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

fn join_paths(ps: &[PathBuf]) -> OsString {
    let mut s = OsString::new();
    for (i, p) in ps.iter().enumerate() {
        if i > 0 {
            s.push(":");
        }
        s.push(p);
    }
    s
}

/// The export's file stem for a program: `core/simp` → `core-simp`.
pub fn stem(program: &str) -> String {
    program.replace('/', "-")
}

/// Gives every top-level `example` a name, so that its term becomes a constant of the
/// module: a line whose first token is `example` (outside block comments) becomes
/// `theorem lean_bench_example_<line>` (`noncomputable def …` if the example has no type).
/// Returns the new text and how many were renamed.
pub fn name_examples(text: &str) -> (String, usize) {
    let mut out = String::with_capacity(text.len() + 1024);
    let mut depth = 0usize; // nesting of /- … -/ at the start of the line
    let mut n = 0;
    for (i, line) in text.split_inclusive('\n').enumerate() {
        let trimmed = line.trim_start();
        let indent = &line[..line.len() - trimmed.len()];
        let is_example = depth == 0
            && trimmed.starts_with("example")
            && trimmed["example".len()..].chars().next().map_or(true, |c| c.is_whitespace() || "({[:".contains(c));
        if is_example {
            // An example with a type is a proof here (every one in the suite states a
            // proposition): a theorem. One without (`example := @f.match_1.splitter`) is a
            // term the program has elaborated and checked: a noncomputable definition.
            let rest = &trimmed["example".len()..];
            let kind = if rest.trim_start().starts_with(":=") { "noncomputable def" } else { "theorem" };
            out.push_str(indent);
            out.push_str(&format!("{kind} lean_bench_example_{}", i + 1));
            out.push_str(rest);
            n += 1;
        } else {
            out.push_str(line);
        }
        // Track block comments for the next line (strings and line comments are skipped so
        // that `--` and string contents do not count).
        let b = line.as_bytes();
        let mut k = 0;
        while k < b.len() {
            if depth == 0 && b[k] == b'-' && k + 1 < b.len() && b[k + 1] == b'-' {
                break;
            } else if depth == 0 && b[k] == b'"' {
                k += 1;
                while k < b.len() && b[k] != b'"' {
                    if b[k] == b'\\' {
                        k += 1;
                    }
                    k += 1;
                }
            } else if b[k] == b'/' && k + 1 < b.len() && b[k + 1] == b'-' {
                depth += 1;
                k += 1;
            } else if depth > 0 && b[k] == b'-' && k + 1 < b.len() && b[k + 1] == b'/' {
                depth -= 1;
                k += 1;
            }
            k += 1;
        }
    }
    (out, n)
}

/// For a program that hands copies of theorems of its imports to the kernel with a
/// `#kernel_recheck` command (`mathlib/kernel-grh`): its imports and those theorems.
fn kernel_recheck(text: &str) -> Option<(Vec<String>, Vec<String>)> {
    let lines: Vec<&str> = text.lines().collect();
    let start = lines.iter().position(|l| l.trim_end() == "#kernel_recheck" || l.starts_with("#kernel_recheck "))?;
    let mut ids: Vec<String> = lines[start]["#kernel_recheck".len()..].split_whitespace().map(String::from).collect();
    for l in &lines[start + 1..] {
        if l.trim().is_empty() || !l.starts_with(char::is_whitespace) {
            break;
        }
        ids.extend(l.split_whitespace().map(String::from));
    }
    let imports = lines
        .iter()
        .filter_map(|l| l.strip_prefix("import "))
        .map(|m| m.trim().to_string())
        .collect();
    Some((imports, ids))
}

/// Module names of the `.lean` files of a Lake project (`A/B.lean` → `A.B`), without the
/// configuration file.
fn project_modules(root: &Path) -> Result<Vec<String>, String> {
    fn walk(dir: &Path, root: &Path, out: &mut Vec<String>) -> Result<(), String> {
        let mut entries: Vec<_> = std::fs::read_dir(dir)
            .map_err(|e| format!("{}: {e}", dir.display()))?
            .collect::<Result<_, _>>()
            .map_err(|e| e.to_string())?;
        entries.sort_by_key(|e| e.file_name());
        for e in entries {
            let p = e.path();
            if e.file_name() == ".lake" {
                continue;
            }
            if p.is_dir() {
                walk(&p, root, out)?;
            } else if p.extension().is_some_and(|x| x == "lean") {
                let rel = p.strip_prefix(root).unwrap().with_extension("");
                let m = rel.to_string_lossy().replace('/', ".");
                if m != "lakefile" {
                    out.push(m);
                }
            }
        }
        Ok(())
    }
    let mut out = vec![];
    walk(root, root, &mut out)?;
    Ok(out)
}

/// Names the examples of every `.lean` file under `root`.
fn name_examples_in_tree(root: &Path) -> Result<usize, String> {
    let mut n = 0;
    for m in project_modules(root)? {
        let p = root.join(m.replace('.', "/")).with_extension("lean");
        let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        let (new, k) = name_examples(&text);
        if k > 0 {
            std::fs::write(&p, new).map_err(|e| format!("{}: {e}", p.display()))?;
            n += k;
        }
    }
    Ok(n)
}

/// `LEAN_PATH` of the toolchain's prepared Mathlib project (`lean-bench setup`).
fn mathlib_lean_path(suite: &Path, tc: &Toolchain) -> Result<Vec<PathBuf>, String> {
    let ws = suite.join("work").join(&tc.id).join("mathlib");
    if !ws.join(".lean-bench-ready").is_file() {
        return Err(format!(
            "{} is not prepared: run `lean-bench setup --toolchain {} --filter mathlib/` first",
            ws.display(),
            tc.spec
        ));
    }
    let mut cmd = Command::new(tc.bin("lake"));
    cmd.args(["env", "printenv", "LEAN_PATH"]).current_dir(&ws);
    toolchain_env(&mut cmd, tc);
    let out = cmd.output().map_err(|e| format!("lake env printenv LEAN_PATH: {e}"))?;
    if !out.status.success() {
        return Err(format!("lake env printenv LEAN_PATH failed: {}", String::from_utf8_lossy(&out.stderr)));
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() {
        return Err("lake env printed an empty LEAN_PATH".into());
    }
    Ok(s.split(':').map(PathBuf::from).collect())
}

/// Runs the lister on `modules`: the roots (sorted) and the number of internal names.
fn list_constants(
    tc: &Toolchain,
    lister: &Path,
    modules: &[String],
    lean_path: &[PathBuf],
    log: &Path,
) -> Result<(Vec<String>, usize), String> {
    let mut cmd = Command::new(tc.bin("lean"));
    cmd.arg("--run").arg(lister).args(modules);
    toolchain_env(&mut cmd, tc);
    cmd.env("LEAN_PATH", join_paths(lean_path));
    let out = cmd.output().map_err(|e| format!("lean --run {}: {e}", lister.display()))?;
    std::fs::write(log, [&out.stdout[..], &out.stderr[..]].concat()).map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!(
            "listing the constants of {} failed ({}): {}",
            modules.join(" "),
            out.status,
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    let (mut roots, mut internal, mut bad) = (vec![], 0, vec![]);
    for l in String::from_utf8_lossy(&out.stdout).lines() {
        match l.split_once(' ') {
            Some(("R", n)) => roots.push(n.to_string()),
            Some(("I", _)) => internal += 1,
            Some(("U", n)) => bad.push(n.to_string()),
            _ => return Err(format!("unexpected line from the lister: {l}")),
        }
    }
    if !bad.is_empty() {
        return Err(format!(
            "{} constant(s) of {} have names leanexport's command line cannot express: {}",
            bad.len(),
            modules.join(" "),
            bad.join(", ")
        ));
    }
    if roots.is_empty() {
        return Err(format!("{} declare no exportable constants", modules.join(" ")));
    }
    roots.sort();
    Ok((roots, internal))
}

struct Stats {
    bytes: u64,
    lines: u64,
    sha256: String,
    declarations: BTreeMap<String, u64>,
    axioms: Vec<String>,
    lean_version: String,
    lean_githash: String,
    format_version: String,
}

const DECL_KINDS: [&str; 6] = ["axiom", "def", "thm", "opaque", "quot", "inductive"];

/// Size, hash and contents of an export: declarations by kind, axioms, the header.
fn export_stats(path: &Path) -> Result<Stats, String> {
    let f = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut r = BufReader::with_capacity(1 << 20, f);
    let mut hasher = Sha256::new();
    let (mut bytes, mut lines) = (0u64, 0u64);
    let mut names: HashMap<u64, String> = HashMap::new();
    let mut declarations = BTreeMap::new();
    let mut axioms = vec![];
    let (mut lean_version, mut lean_githash, mut format_version) = (String::new(), String::new(), String::new());
    let mut buf = Vec::new();
    loop {
        buf.clear();
        let n = r.read_until(b'\n', &mut buf).map_err(|e| format!("{}: {e}", path.display()))?;
        if n == 0 {
            break;
        }
        bytes += n as u64;
        lines += 1;
        hasher.update(&buf);
        let key_end = buf.iter().skip(2).position(|&c| c == b'"').map(|p| p + 2);
        let key = match key_end {
            Some(e) if buf.starts_with(b"{\"") => &buf[2..e],
            _ => return Err(format!("{}:{lines}: not a JSON object", path.display())),
        };
        match key {
            b"in" => {
                let v: serde_json::Value = serde_json::from_slice(&buf).map_err(|e| format!("{}:{lines}: {e}", path.display()))?;
                let id = v["in"].as_u64().unwrap_or(0);
                let name = if let Some(s) = v.get("str") {
                    let pre = names.get(&s["pre"].as_u64().unwrap_or(0)).cloned().unwrap_or_default();
                    let c = s["str"].as_str().unwrap_or("");
                    if pre.is_empty() { c.to_string() } else { format!("{pre}.{c}") }
                } else if let Some(s) = v.get("num") {
                    let pre = names.get(&s["pre"].as_u64().unwrap_or(0)).cloned().unwrap_or_default();
                    format!("{pre}.{}", s["i"])
                } else {
                    String::new()
                };
                names.insert(id, name);
            }
            b"meta" => {
                let v: serde_json::Value = serde_json::from_slice(&buf).map_err(|e| format!("{}:{lines}: {e}", path.display()))?;
                lean_version = v["meta"]["lean"]["version"].as_str().unwrap_or("").to_string();
                lean_githash = v["meta"]["lean"]["githash"].as_str().unwrap_or("").to_string();
                format_version = v["meta"]["format"]["version"].as_str().unwrap_or("").to_string();
            }
            k => {
                let k = String::from_utf8_lossy(k).to_string();
                if DECL_KINDS.contains(&k.as_str()) {
                    if k == "axiom" {
                        let v: serde_json::Value =
                            serde_json::from_slice(&buf).map_err(|e| format!("{}:{lines}: {e}", path.display()))?;
                        let id = v["axiom"]["name"].as_u64().unwrap_or(0);
                        axioms.push(names.get(&id).cloned().unwrap_or_else(|| format!("#{id}")));
                    }
                    *declarations.entry(k).or_insert(0) += 1;
                }
            }
        }
    }
    axioms.sort();
    Ok(Stats {
        bytes,
        lines,
        sha256: format!("{:x}", hasher.finalize()),
        declarations,
        axioms,
        lean_version,
        lean_githash,
        format_version,
    })
}

fn export_one(
    suite: &Path,
    tc: &Toolchain,
    work: &Path,
    lister: &Path,
    mathlib: Option<&[PathBuf]>,
    b: &Bench,
    out_dir: &Path,
) -> Result<ExportInfo, String> {
    let st = stem(&b.name);
    let dir = work.join(&st);
    remove_tree(&dir)?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut lean_path: Vec<PathBuf> = vec![];
    let modules: Vec<String>;
    let mut explicit_roots: Option<Vec<String>> = None;
    let mut examples_named = 0;
    let t0 = Instant::now();
    match b.kind {
        Kind::Lean | Kind::Mathlib | Kind::LspEdit | Kind::CliEdit | Kind::ProofSearch | Kind::MultiClient => {
            let file = suite.join(&b.path);
            let mut text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
            for edit in &b.edits {
                text = text.replacen(&edit.find, &edit.replace, 1);
            }
            for probe in &b.probes {
                if probe.keep {
                    text = text.replacen(&probe.find, &probe.replace, 1);
                }
            }
            if b.kind == Kind::Mathlib || b.mathlib {
                lean_path.extend(mathlib.unwrap_or_default().iter().cloned());
            }
            if let Some((imports, ids)) = kernel_recheck(&text) {
                // The program re-checks theorems of its imports (built by setup): export those.
                modules = imports;
                explicit_roots = Some(ids);
            } else {
                // The program becomes the module `LeanBench.<file name>`, so that it cannot clash
                // with a module of its imports (`mathlib/aesop` is `Aesop.lean`).
                let file_stem = file
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .ok_or_else(|| format!("{}: no file name", file.display()))?;
                let module = format!("LeanBench.{file_stem}");
                let src = dir.join("src");
                std::fs::create_dir_all(src.join("LeanBench")).map_err(|e| e.to_string())?;
                let (new, k) = name_examples(&text);
                examples_named = k;
                let lean_file = src.join("LeanBench").join(format!("{file_stem}.lean"));
                std::fs::write(&lean_file, new).map_err(|e| format!("{}: {e}", lean_file.display()))?;
                lean_path.insert(0, src.clone());
                let mut cmd = Command::new(tc.bin("lean"));
                cmd.args(&b.args)
                    .arg("-R")
                    .arg(&src)
                    .arg("-o")
                    .arg(src.join("LeanBench").join(format!("{file_stem}.olean")))
                    .arg(&lean_file)
                    .current_dir(&src);
                toolchain_env(&mut cmd, tc);
                cmd.env("LEAN_PATH", join_paths(&lean_path));
                let log = dir.join("compile.log");
                measure::run_checked(&mut cmd, STEP_TIMEOUT, &log, &format!("compiling {}", b.name))?;
                let out = std::fs::read_to_string(&log).unwrap_or_default();
                if out.contains("declaration uses 'sorry'") || out.contains("declaration uses `sorry`") {
                    return Err(format!("{} uses sorry after naming its examples; log {}", b.name, log.display()));
                }
                modules = vec![module];
            }
        }
        Kind::Tool | Kind::CacheRestore => {
            return Err(format!("{}: a {} benchmark runs no program of its own to export", b.name, b.kind.as_str()))
        }
        Kind::LakeBuild | Kind::LakeExe | Kind::LakeInc => {
            let proj = dir.join("proj");
            copy_tree(&suite.join(&b.path), &proj)?;
            examples_named = name_examples_in_tree(&proj)?;
            let mut cmd = Command::new(tc.bin("lake"));
            cmd.arg("build").current_dir(&proj);
            toolchain_env(&mut cmd, tc);
            measure::run_checked(&mut cmd, STEP_TIMEOUT, &dir.join("compile.log"), &format!("lake build for {}", b.name))?;
            modules = project_modules(&proj)?;
            lean_path.push(proj.join(".lake").join("build").join("lib").join("lean"));
        }
    }
    let compile_s = t0.elapsed().as_secs_f64();
    let (roots, internal, roots_from) = match explicit_roots {
        Some(ids) => (ids, 0, "the theorems the program re-checks with `#kernel_recheck`".to_string()),
        None => {
            let (r, i) = list_constants(tc, lister, &modules, &lean_path, &dir.join("constants.log"))?;
            (r, i, "every constant of the program's modules whose name is not internal".to_string())
        }
    };
    let (s, export_s) = run_export(tc, &tc.bin("leanexport"), &modules, &roots, &lean_path, &dir, out_dir, &st)?;
    Ok(ExportInfo {
        program: b.name.clone(),
        file: format!("{st}.ndjson"),
        category: b.category.clone(),
        source: None,
        modules,
        roots_from,
        roots: roots.len(),
        internal_not_roots: internal,
        examples_named,
        bytes: s.bytes,
        lines: s.lines,
        sha256: s.sha256,
        declarations: s.declarations,
        axioms: s.axioms,
        lean_version: s.lean_version,
        lean_githash: s.lean_githash,
        format_version: s.format_version,
        compile_s,
        export_s,
    })
}

/// Exports `roots` of `modules` and their dependency closure with `exporter` to
/// `<out_dir>/<st>.ndjson`, and describes the result.
#[allow(clippy::too_many_arguments)]
fn run_export(
    tc: &Toolchain,
    exporter: &Path,
    modules: &[String],
    roots: &[String],
    lean_path: &[PathBuf],
    dir: &Path,
    out_dir: &Path,
    st: &str,
) -> Result<(Stats, f64), String> {
    std::fs::write(dir.join("roots.txt"), roots.join("\n") + "\n").map_err(|e| e.to_string())?;
    let out = out_dir.join(format!("{st}.ndjson"));
    let tmp = out_dir.join(format!("{st}.ndjson.tmp"));
    let t1 = Instant::now();
    let mut cmd = Command::new(exporter);
    cmd.args(modules).arg("--").args(roots).current_dir(dir);
    toolchain_env(&mut cmd, tc);
    cmd.env("LEAN_PATH", join_paths(lean_path));
    let stdout = File::create(&tmp).map_err(|e| format!("{}: {e}", tmp.display()))?;
    let errlog = dir.join("export.log");
    let stderr = File::create(&errlog).map_err(|e| format!("{}: {e}", errlog.display()))?;
    let status = cmd
        .stdin(Stdio::null())
        .stdout(stdout)
        .stderr(stderr)
        .status()
        .map_err(|e| format!("{}: {e}", exporter.display()))?;
    if !status.success() {
        return Err(format!("{} failed for {st} ({status}); log {}:\n{}", exporter.display(), errlog.display(), measure::tail(&errlog, 20)));
    }
    let export_s = t1.elapsed().as_secs_f64();
    std::fs::rename(&tmp, &out).map_err(|e| format!("{}: {e}", out.display()))?;
    let s = export_stats(&out)?;
    if s.lean_githash != tc.githash {
        return Err(format!("{}: exported by Lean {} but the toolchain is {}", out.display(), s.lean_githash, tc.githash));
    }
    let decls: u64 = s.declarations.values().sum();
    if decls == 0 {
        return Err(format!("{}: the export holds no declarations", out.display()));
    }
    Ok((s, export_s))
}

/// Adds (or replaces) an export in `<out_dir>/exports.json`, which holds exports of one Lean build.
fn record_export(out_dir: &Path, tc: &Toolchain, info: ExportInfo, order: &dyn Fn(&str) -> usize) -> Result<(), String> {
    let manifest_path = out_dir.join("exports.json");
    let mut file = if manifest_path.is_file() {
        let f: ExportsFile = read_json(&manifest_path)?;
        if f.lean_githash != tc.githash {
            return Err(format!("{} holds exports of Lean {}, not of {}", manifest_path.display(), f.lean_githash, tc.githash));
        }
        f
    } else {
        ExportsFile {
            suite: "lean-bench".into(),
            format: 1,
            toolchain: tc.spec.clone(),
            lean_version: tc.version.clone(),
            lean_githash: tc.githash.clone(),
            exports: vec![],
        }
    };
    file.exports.retain(|e| e.program != info.program);
    file.exports.push(info);
    file.exports.sort_by_key(|e| order(&e.program));
    write_json(&manifest_path, &file)
}

fn report_export(info: &ExportInfo) {
    let decls: u64 = info.declarations.values().sum();
    eprintln!(
        "        {} roots, {} declarations, {:.1} MB, compile {:.1} s, export {:.1} s{}",
        info.roots,
        decls,
        info.bytes as f64 / 1e6,
        info.compile_s,
        info.export_s,
        if info.axioms.is_empty() { String::new() } else { format!(", axioms {}", info.axioms.join(" ")) }
    );
}

fn read_json<T: for<'de> Deserialize<'de>>(p: &Path) -> Result<T, String> {
    let text = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", p.display()))
}

fn write_json<T: Serialize>(p: &Path, v: &T) -> Result<(), String> {
    let json = serde_json::to_string_pretty(v).map_err(|e| e.to_string())?;
    std::fs::write(p, json + "\n").map_err(|e| format!("{}: {e}", p.display()))
}

fn export(suite: &Path, args: &ExportArgs) -> Result<(), String> {
    let m = manifest::load(suite)?;
    let benches: Vec<&Bench> = m
        .bench
        .iter()
        .filter(|b| args.filter.is_empty() || args.filter.iter().any(|f| b.name.contains(f.as_str())))
        .filter(|b| !args.exclude.iter().any(|f| b.name.contains(f.as_str())))
        .collect();
    if benches.is_empty() {
        return Err("no program matches --filter and --exclude".into());
    }
    let tc = toolchain::resolve(&args.toolchain)?;
    std::fs::create_dir_all(&args.out_dir).map_err(|e| format!("{}: {e}", args.out_dir.display()))?;
    let out_dir = args.out_dir.canonicalize().map_err(|e| e.to_string())?;
    let work = suite.join("work").join(&tc.id).join("kernels");
    std::fs::create_dir_all(&work).map_err(|e| format!("{}: {e}", work.display()))?;
    let lister = work.join("Lister.lean");
    std::fs::write(&lister, LISTER).map_err(|e| e.to_string())?;
    let mathlib = if benches.iter().any(|b| b.kind == Kind::Mathlib) { Some(mathlib_lean_path(suite, &tc)?) } else { None };
    let order = |n: &str| m.bench.iter().position(|b| b.name == n).unwrap_or(usize::MAX);
    let mut failed = vec![];
    for (i, b) in benches.iter().enumerate() {
        eprintln!("[{:2}/{}] {}", i + 1, benches.len(), b.name);
        match export_one(suite, &tc, &work, &lister, mathlib.as_deref(), b, &out_dir) {
            Ok(info) => {
                report_export(&info);
                record_export(&out_dir, &tc, info, &order)?;
            }
            Err(e) => {
                eprintln!("        FAILED: {e}");
                failed.push(b.name.clone());
            }
        }
    }
    eprintln!("lean-bench: wrote {}", out_dir.join("exports.json").display());
    if !failed.is_empty() {
        return Err(format!("{} export(s) failed: {}", failed.len(), failed.join(", ")));
    }
    Ok(())
}

#[derive(clap::Args)]
pub struct ExportModuleArgs {
    /// Toolchain of the project (an elan name or a toolchain directory).
    #[arg(long)]
    pub toolchain: String,
    /// Lake project that holds the modules; `lake build <modules>` builds them first.
    #[arg(long)]
    pub project: PathBuf,
    /// Module whose own constants are exported, with their dependency closure (repeatable).
    #[arg(long, required = true)]
    pub module: Vec<String>,
    /// Name of the program in the results (`lts/arxiv-2609.15081`); the export is that name
    /// with `/` replaced by `-`, plus `.ndjson`.
    #[arg(long)]
    pub name: String,
    #[arg(long, default_value = "kernel")]
    pub category: String,
    /// Where the program comes from, recorded with the export.
    #[arg(long)]
    pub source: Option<String>,
    /// Exporter to use instead of the toolchain's `leanexport`, e.g. a `lean4export` built for a
    /// toolchain older than v4.35.0 (which ships none).
    #[arg(long)]
    pub exporter: Option<PathBuf>,
    /// Directory for the export and `exports.json` (which holds exports of one Lean build).
    #[arg(long)]
    pub out_dir: PathBuf,
}

/// Exports the own constants of modules of any Lake project (a program outside the suite).
fn export_module(args: &ExportModuleArgs) -> Result<(), String> {
    let tc = toolchain::resolve(&args.toolchain)?;
    let project = args.project.canonicalize().map_err(|e| format!("{}: {e}", args.project.display()))?;
    std::fs::create_dir_all(&args.out_dir).map_err(|e| format!("{}: {e}", args.out_dir.display()))?;
    let out_dir = args.out_dir.canonicalize().map_err(|e| e.to_string())?;
    let st = stem(&args.name);
    let dir = out_dir.join(format!("{st}.work"));
    remove_tree(&dir)?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let t0 = Instant::now();
    let mut cmd = Command::new(tc.bin("lake"));
    cmd.arg("build").args(&args.module).current_dir(&project);
    toolchain_env(&mut cmd, &tc);
    measure::run_checked(&mut cmd, STEP_TIMEOUT, &dir.join("build.log"), &format!("lake build {}", args.module.join(" ")))?;
    let compile_s = t0.elapsed().as_secs_f64();
    let mut cmd = Command::new(tc.bin("lake"));
    cmd.args(["env", "printenv", "LEAN_PATH"]).current_dir(&project);
    toolchain_env(&mut cmd, &tc);
    let out = cmd.output().map_err(|e| format!("lake env printenv LEAN_PATH: {e}"))?;
    if !out.status.success() {
        return Err(format!("lake env printenv LEAN_PATH failed: {}", String::from_utf8_lossy(&out.stderr)));
    }
    let lean_path: Vec<PathBuf> = String::from_utf8_lossy(&out.stdout).trim().split(':').map(PathBuf::from).collect();
    let lister = dir.join("Lister.lean");
    std::fs::write(&lister, LISTER).map_err(|e| e.to_string())?;
    let (roots, internal) = list_constants(&tc, &lister, &args.module, &lean_path, &dir.join("constants.log"))?;
    let exporter = args.exporter.clone().unwrap_or_else(|| tc.bin("leanexport"));
    let (s, export_s) = run_export(&tc, &exporter, &args.module, &roots, &lean_path, &dir, &out_dir, &st)?;
    let info = ExportInfo {
        program: args.name.clone(),
        file: format!("{st}.ndjson"),
        category: args.category.clone(),
        source: args.source.clone(),
        modules: args.module.clone(),
        roots_from: "every constant of the program's modules whose name is not internal".into(),
        roots: roots.len(),
        internal_not_roots: internal,
        examples_named: 0,
        bytes: s.bytes,
        lines: s.lines,
        sha256: s.sha256,
        declarations: s.declarations,
        axioms: s.axioms,
        lean_version: s.lean_version,
        lean_githash: s.lean_githash,
        format_version: s.format_version,
        compile_s,
        export_s,
    };
    report_export(&info);
    record_export(&out_dir, &tc, info, &|_| 0)
}

// ---------------------------------------------------------------------------------------------
// arena-tests
// ---------------------------------------------------------------------------------------------

#[derive(clap::Args)]
pub struct ArenaTestsArgs {
    /// Directory written by `kernels export`.
    #[arg(long)]
    pub exports: PathBuf,
    /// Checkout of the Lean Kernel Arena (https://github.com/leanprover/lean-kernel-arena).
    #[arg(long)]
    pub arena: PathBuf,
    /// The arena's result files of the official checker on these tests (its `_results/`), to
    /// set each test's timeout from the official checker's wall time `t`, in the spirit of the
    /// arena's own timeouts (generous for small tests, about 2–3× for the largest):
    /// `factor × t`, but at most the larger of `large-floor` and `large-factor × t`, and at
    /// least `min-timeout`. Without it every test gets `--min-timeout`.
    #[arg(long)]
    pub official_results: Option<PathBuf>,
    /// Name of the official checker in those results.
    #[arg(long, default_value = "official")]
    pub official: String,
    #[arg(long, default_value_t = 10.0)]
    pub factor: f64,
    #[arg(long, default_value_t = 3.0)]
    pub large_factor: f64,
    #[arg(long, default_value_t = 600.0)]
    pub large_floor: f64,
    /// Smallest timeout, in seconds.
    #[arg(long, default_value_t = 60)]
    pub min_timeout: u64,
    /// The lean-bench commit the exports were made from, for the test descriptions.
    #[arg(long)]
    pub commit: Option<String>,
    /// The arena test group (directory under `tests/`) to write.
    #[arg(long, default_value = "lean-bench")]
    pub group: String,
    /// The same timeout, in seconds, for every test (instead of one derived from the official
    /// checker's results).
    #[arg(long)]
    pub timeout: Option<u64>,
}

/// The fields of an arena result file (`_results/<checker>_<test>.json`) that are used here.
#[derive(Deserialize, Clone, Debug)]
struct ArenaResult {
    checker: String,
    test: String,
    status: String,
    #[serde(default)]
    exit_code: Option<i64>,
    #[serde(default)]
    wall_time: f64,
    #[serde(default)]
    cpu_time: f64,
    #[serde(default)]
    max_rss: f64,
    #[serde(default)]
    instructions: f64,
    #[serde(default)]
    timeout: Option<f64>,
    #[serde(default)]
    stdout: Option<String>,
    #[serde(default)]
    stderr: Option<String>,
    #[serde(default)]
    date: Option<String>,
}

/// The arena result files in `dir` of tests in the test group `group`.
fn arena_results(dir: &Path, group: &str) -> Result<Vec<ArenaResult>, String> {
    let mut out = vec![];
    let entries = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for e in entries {
        let p = e.map_err(|e| e.to_string())?.path();
        if p.extension().is_some_and(|x| x == "json") {
            let r: ArenaResult = read_json(&p)?;
            if r.test.starts_with(&format!("{group}/")) {
                out.push(r);
            }
        }
    }
    out.sort_by(|a, b| (&a.checker, &a.test).cmp(&(&b.checker, &b.test)));
    Ok(out)
}

fn arena_tests(suite: &Path, args: &ArenaTestsArgs) -> Result<(), String> {
    let exports: ExportsFile = read_json(&args.exports.join("exports.json"))?;
    let m = manifest::load(suite)?;
    let group = &args.group;
    let official: HashMap<String, f64> = match &args.official_results {
        None => HashMap::new(),
        Some(dir) => arena_results(dir, group)?
            .into_iter()
            .filter(|r| r.checker == args.official)
            .map(|r| {
                if r.status != "accepted" {
                    Err(format!("the official checker did not accept {} ({})", r.test, r.status))
                } else {
                    Ok((r.test, r.wall_time))
                }
            })
            .collect::<Result<_, _>>()?,
    };
    let dir = args.arena.join("tests").join(group);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for e in &exports.exports {
        let st = stem(&e.program);
        let test = format!("{group}/{st}");
        let timeout = match (args.timeout, official.get(&test)) {
            (Some(t), _) => t,
            (None, Some(w)) => {
                let t = (w * args.factor).min((w * args.large_factor).max(args.large_floor));
                (t.ceil() as u64).max(args.min_timeout)
            }
            (None, None) if args.official_results.is_some() => {
                return Err(format!("no result of {} on {test}", args.official))
            }
            (None, None) => args.min_timeout,
        };
        let src = args.exports.join(&e.file);
        let dst = dir.join(&e.file);
        if !dst.exists() || std::fs::metadata(&dst).map(|md| md.len()).unwrap_or(0) != e.bytes {
            let _ = std::fs::remove_file(&dst);
            if std::fs::hard_link(&src, &dst).is_err() {
                std::fs::copy(&src, &dst).map_err(|err| format!("copy {} -> {}: {err}", src.display(), dst.display()))?;
            }
        }
        let decls: u64 = e.declarations.values().sum();
        let (what, how) = match (&e.source, m.bench.iter().find(|b| b.name == e.program)) {
            (Some(src), _) => (
                format!("The program `{}`: {src}.", e.program),
                format!("Exported with `lean-bench kernels export-module --toolchain {}`", exports.toolchain),
            ),
            (None, Some(b)) => {
                let at = args.commit.as_deref().map(|c| format!(" at {c}")).unwrap_or_default();
                (
                    format!(
                        "The [lean-bench](https://github.com/vjeux/lean-bench) program `{}`{at},\n  {} ({}): {}.",
                        e.program, b.path, b.category, b.description
                    ),
                    format!("Exported with `lean-bench kernels export --toolchain {}`", exports.toolchain),
                )
            }
            (None, None) => return Err(format!("{} is neither a program of the suite nor has a source", e.program)),
        };
        let yaml = format!(
            "description: |\n  {what}\n\n  {how} (Lean {ver}, export\n  format {fmt}): \
             {roots} root constants ({roots_from}) and their\n  dependency closure, {decls} declarations, {bytes} bytes, \
             SHA-256 `{sha}`.\nfile: tests/{group}/{file}\noutcome: accept\ntimeout: {timeout}\n",
            ver = e.lean_version,
            fmt = e.format_version,
            roots = e.roots,
            roots_from = e.roots_from,
            bytes = e.bytes,
            sha = e.sha256,
            file = e.file,
        );
        let y = dir.join(format!("{st}.yaml"));
        std::fs::write(&y, yaml).map_err(|err| format!("{}: {err}", y.display()))?;
        eprintln!("{test}: timeout {timeout} s");
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// collect / merge
// ---------------------------------------------------------------------------------------------

#[derive(clap::Args)]
pub struct CollectArgs {
    /// The Lean Kernel Arena checkout the checkers ran in (its `_results/` and `checkers/`).
    #[arg(long)]
    pub arena: PathBuf,
    /// `exports.json` of the exports the tests were made from.
    #[arg(long)]
    pub exports: PathBuf,
    /// Name of this machine in the results (`M1`, `M2`, …); host names are not recorded.
    #[arg(long)]
    pub machine_id: String,
    /// Checkers to leave out (results of trial runs).
    #[arg(long)]
    pub exclude_checker: Vec<String>,
    /// The arena test group the results are of.
    #[arg(long, default_value = "lean-bench")]
    pub group: String,
    #[arg(long)]
    pub out: PathBuf,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct CheckerInfo {
    pub name: String,
    pub language: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub git_ref: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rev: Option<String>,
    /// Worker threads the checker declares to the arena (1 if it declares none).
    pub threads: u64,
    /// Where the checker's description comes from: `arena` (the arena's own checkers/*.yaml at
    /// the recorded commit) or `local` (added for this benchmark, in kernels/checkers/).
    pub source: String,
    pub run: String,
    pub description: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct KernelResult {
    pub checker: String,
    pub program: String,
    pub machine: String,
    /// The arena's status: accepted, rejected, declined, timeout or error.
    pub status: String,
    pub exit_code: Option<i64>,
    pub wall_s: f64,
    pub cpu_s: f64,
    pub instructions: u64,
    pub max_rss_mib: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_s: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    /// The end of the checker's output, for results other than `accepted`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct KernelsFile {
    pub suite: String,
    pub kind: String,
    pub format: u32,
    /// What is measured.
    pub note: String,
    pub arena_repo: String,
    pub arena_commit: String,
    pub collected_utc: String,
    pub exports: ExportsFile,
    pub machines: Vec<Machine>,
    pub checkers: Vec<CheckerInfo>,
    pub results: Vec<KernelResult>,
}

const NOTE: &str = "Kernel re-checking only: every checker reads an export (lean4export NDJSON) of a \
program's own declarations and their dependency closure and type checks all of it; elaboration, \
tactics and compilation are not measured. Measured by the Lean Kernel Arena's harness (`lka.py run`): \
wall time, CPU time and instructions from `perf stat` (all threads and child processes), peak RSS from \
GNU time.";

fn yaml_str(v: &serde_yaml::Value, k: &str) -> Option<String> {
    match v.get(k)? {
        serde_yaml::Value::String(s) => Some(s.clone()),
        serde_yaml::Value::Number(n) => Some(n.to_string()),
        serde_yaml::Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

/// The first sentence of the first paragraph of a checker's Markdown description.
fn first_line(desc: &str) -> String {
    let para: Vec<&str> = desc
        .lines()
        .map(str::trim)
        .skip_while(|l| l.is_empty())
        .take_while(|l| !l.is_empty())
        .collect();
    let para = para.join(" ");
    let end = para
        .match_indices(". ")
        .map(|(i, _)| i + 1)
        .find(|&i| i >= 20)
        .unwrap_or(para.len());
    let s = &para[..end];
    if s.chars().count() <= 300 {
        return s.to_string();
    }
    // Too long: cut at a word boundary.
    let cut: String = s.chars().take(300).collect();
    let cut = cut.rsplit_once(' ').map(|(a, _)| a).unwrap_or(&cut);
    format!("{}…", cut.trim_end_matches([',', ';', ':']))
}

/// How the arena's language identifiers are written in prose.
fn lang_name(id: &str) -> String {
    match id {
        "rust" => "Rust",
        "cpp" => "C++",
        "csharp" => "C#",
        "common-lisp" => "Common Lisp",
        "python" => "RPython",
        "lean" => "Lean",
        "haskell" => "Haskell",
        "java" => "Java",
        "fortran" => "Fortran",
        "cobol" => "COBOL",
        "x86" => "x86 assembly",
        "solidity" => "Solidity",
        "tex" => "TeX",
        "aver" => "Aver",
        "vow" => "Vow",
        "ocaml" => "OCaml",
        other => other,
    }
    .to_string()
}

fn checker_info(arena: &Path, name: &str) -> Result<CheckerInfo, String> {
    let p = arena.join("checkers").join(format!("{name}.yaml"));
    let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    let v: serde_yaml::Value = serde_yaml::from_str(&text).map_err(|e| format!("{}: {e}", p.display()))?;
    let tracked = Command::new("git")
        .args(["ls-files", "--error-unmatch"])
        .arg(format!("checkers/{name}.yaml"))
        .current_dir(arena)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    let rev = yaml_str(&v, "rev");
    let version = yaml_str(&v, "version").or_else(|| rev.as_ref().map(|r| r.chars().take(7).collect()));
    Ok(CheckerInfo {
        name: name.to_string(),
        language: yaml_str(&v, "language").unwrap_or_default(),
        version,
        url: yaml_str(&v, "url").or_else(|| {
            // A checker built from a package registry gives its repository in its description.
            let d = yaml_str(&v, "description").unwrap_or_default();
            let start = d.find("https://")?;
            Some(d[start..].split(|c: char| c.is_whitespace() || ")`,".contains(c)).next()?.to_string())
        }),
        git_ref: yaml_str(&v, "ref"),
        rev,
        threads: v.get("threads").and_then(|t| t.as_u64()).unwrap_or(1),
        source: if tracked { "arena".into() } else { "local".into() },
        run: yaml_str(&v, "run").unwrap_or_default().trim().to_string(),
        description: first_line(&yaml_str(&v, "description").unwrap_or_default()),
    })
}

/// The last lines of a checker's output, at most 600 characters.
fn tail_text(stdout: &str, stderr: &str) -> String {
    let all = format!("{}\n{}", stderr.trim_end(), stdout.trim_end());
    let lines: Vec<&str> = all.lines().filter(|l| !l.trim().is_empty()).collect();
    let tail = lines[lines.len().saturating_sub(6)..].join("\n");
    let n = tail.chars().count();
    if n > 600 {
        tail.chars().skip(n - 600).collect()
    } else {
        tail
    }
}

fn collect(args: &CollectArgs) -> Result<(), String> {
    let exports: ExportsFile = read_json(&args.exports)?;
    let by_file: HashMap<String, String> = exports.exports.iter().map(|e| (stem(&e.program), e.program.clone())).collect();
    let mut results = vec![];
    let mut names = BTreeSet::new();
    let arena_dir = args.arena.canonicalize().map_err(|e| format!("{}: {e}", args.arena.display()))?.display().to_string();
    let group = &args.group;
    for r in arena_results(&args.arena.join("_results"), group)? {
        if args.exclude_checker.contains(&r.checker) {
            continue;
        }
        let st = r.test.trim_start_matches(&format!("{group}/")).to_string();
        let program = by_file.get(&st).cloned().ok_or_else(|| format!("{}: not one of the exports", r.test))?;
        names.insert(r.checker.clone());
        let message = if r.status == "accepted" {
            None
        } else {
            // Paths into the local arena checkout say nothing about the run.
            Some(tail_text(r.stdout.as_deref().unwrap_or(""), r.stderr.as_deref().unwrap_or("")).replace(&arena_dir, "<arena>"))
        };
        results.push(KernelResult {
            checker: r.checker,
            program,
            machine: args.machine_id.clone(),
            status: r.status,
            exit_code: r.exit_code,
            wall_s: r.wall_time,
            cpu_s: r.cpu_time,
            instructions: r.instructions.max(0.0) as u64,
            max_rss_mib: (r.max_rss / 1024.0 / 1024.0 * 10.0).round() / 10.0,
            timeout_s: r.timeout,
            date: r.date,
            message,
        });
    }
    if results.is_empty() {
        return Err(format!("no results on {group}/ tests in {}", args.arena.join("_results").display()));
    }
    let checkers = names.iter().map(|n| checker_info(&args.arena, n)).collect::<Result<Vec<_>, _>>()?;
    let commit = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(&args.arena)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    let mut machine = machine::describe();
    machine.id = Some(args.machine_id.clone());
    let file = KernelsFile {
        suite: "lean-bench".into(),
        kind: "kernels".into(),
        format: 1,
        note: NOTE.into(),
        arena_repo: "https://github.com/leanprover/lean-kernel-arena".into(),
        arena_commit: commit,
        collected_utc: machine::now_utc().1,
        exports,
        machines: vec![machine],
        checkers,
        results,
    };
    write_json(&args.out, &file)?;
    eprintln!("lean-bench: {} results of {} checkers; wrote {}", file.results.len(), file.checkers.len(), args.out.display());
    Ok(())
}

#[derive(clap::Args)]
pub struct MergeArgs {
    #[arg(long)]
    pub out: PathBuf,
    /// Files written by `kernels collect` (same exports, distinct machine ids).
    #[arg(required = true)]
    pub parts: Vec<PathBuf>,
}

fn merge(args: &MergeArgs) -> Result<(), String> {
    let mut merged: Option<KernelsFile> = None;
    for p in &args.parts {
        let f: KernelsFile = read_json(p)?;
        match &mut merged {
            None => merged = Some(f),
            Some(m) => {
                let sha = |f: &KernelsFile| f.exports.exports.iter().map(|e| (e.program.clone(), e.sha256.clone())).collect::<Vec<_>>();
                if sha(m) != sha(&f) {
                    return Err(format!("{} was measured on other exports", p.display()));
                }
                if m.arena_commit != f.arena_commit {
                    return Err(format!("{} used arena commit {}, not {}", p.display(), f.arena_commit, m.arena_commit));
                }
                for mach in f.machines {
                    if m.machines.iter().any(|x| x.id == mach.id) {
                        return Err(format!("machine {:?} appears twice", mach.id));
                    }
                    m.machines.push(mach);
                }
                for c in f.checkers {
                    match m.checkers.iter().find(|x| x.name == c.name) {
                        Some(x) if x.rev != c.rev || x.run != c.run => {
                            return Err(format!("checker {} differs between machines", c.name))
                        }
                        Some(_) => {}
                        None => m.checkers.push(c),
                    }
                }
                m.results.extend(f.results);
                if f.collected_utc > m.collected_utc {
                    m.collected_utc = f.collected_utc;
                }
            }
        }
    }
    let mut m = merged.ok_or("nothing to merge")?;
    m.checkers.sort_by(|a, b| a.name.cmp(&b.name));
    let pos: HashMap<String, usize> = m.exports.exports.iter().enumerate().map(|(i, e)| (e.program.clone(), i)).collect();
    m.results.sort_by(|a, b| (&a.checker, pos.get(&a.program), &a.machine).cmp(&(&b.checker, pos.get(&b.program), &b.machine)));
    write_json(&args.out, &m)?;
    eprintln!("lean-bench: {} results from {} machines; wrote {}", m.results.len(), m.machines.len(), args.out.display());
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// table
// ---------------------------------------------------------------------------------------------

#[derive(clap::Args)]
pub struct TableArgs {
    /// File written by `kernels merge` (or `collect`).
    pub results: PathBuf,
    /// Name of the reference checker.
    #[arg(long, default_value = "official")]
    pub official: String,
    /// The arena's own `results.json` (https://arena.lean-lang.org/results.json), to add its
    /// Mathlib numbers.
    #[arg(long)]
    pub arena_results: Option<PathBuf>,
    /// Compare every result with the official checker on this machine instead of the one on
    /// the machine the result is from (when the official checker ran on one machine only).
    #[arg(long)]
    pub reference_machine: Option<String>,
    /// Substitute the tables into this template (`{{summary}}`, `{{instructions}}`, `{{wall}}`,
    /// `{{exports}}`, `{{machines}}`, `{{failures}}`, `{{checkers}}`, `{{arena-mathlib}}`,
    /// `{{arena-date}}`, `{{arena-commit}}`) instead of printing them one after the other.
    #[arg(long)]
    pub template: Option<PathBuf>,
    /// Write the result between `<!-- <marker>:begin -->` and `<!-- <marker>:end -->` in this
    /// file (the README) instead of printing it.
    #[arg(long)]
    pub readme: Option<PathBuf>,
    #[arg(long, default_value = "kernels")]
    pub marker: String,
    /// Also write the arena's metadata and its results on `mathlib` (without the checkers'
    /// output) from `--arena-results` to this file.
    #[arg(long)]
    pub arena_subset_out: Option<PathBuf>,
}

fn fmt_ratio(x: f64) -> String {
    if x >= 100.0 {
        format!("{x:.0}")
    } else if x >= 10.0 {
        format!("{x:.1}")
    } else if x >= 0.1 {
        format!("{x:.2}")
    } else {
        format!("{x:.3}")
    }
}

fn fmt_secs(x: f64) -> String {
    if x >= 100.0 {
        format!("{x:.0}")
    } else if x >= 10.0 {
        format!("{x:.1}")
    } else {
        format!("{x:.2}")
    }
}

fn fmt_ginstr(x: u64) -> String {
    let g = x as f64 / 1e9;
    if g >= 100.0 {
        format!("{g:.0}")
    } else if g >= 10.0 {
        format!("{g:.1}")
    } else {
        format!("{g:.2}")
    }
}

fn status_mark(s: &str) -> &'static str {
    match s {
        "rejected" => "✗",
        "declined" => "–",
        "timeout" => "⌛",
        _ => "💥",
    }
}

fn geomean(xs: &[f64]) -> Option<f64> {
    if xs.is_empty() {
        None
    } else {
        Some((xs.iter().map(|x| x.ln()).sum::<f64>() / xs.len() as f64).exp())
    }
}

fn table(args: &TableArgs) -> Result<(), String> {
    let f: KernelsFile = read_json(&args.results)?;
    let programs: Vec<String> = f.exports.exports.iter().map(|e| e.program.clone()).collect();
    let short = |p: &str| p.split('/').nth(1).unwrap_or(p).to_string();
    // Reference: the official checker on each machine.
    let mut official: HashMap<(String, String), &KernelResult> = HashMap::new();
    for r in f.results.iter().filter(|r| r.checker == args.official) {
        if r.status != "accepted" {
            return Err(format!("the official checker did not accept {} on {} ({})", r.program, r.machine, r.status));
        }
        official.insert((r.machine.clone(), r.program.clone()), r);
    }
    // The machine whose official run is the reference for a result on `m`.
    let refm = |m: &str| args.reference_machine.clone().unwrap_or_else(|| m.to_string());
    let get = |c: &str, p: &str| f.results.iter().find(|r| r.checker == c && r.program == p);
    struct Row {
        name: String,
        machine: String,
        accepted: usize,
        others: BTreeMap<String, usize>,
        gm_instr: Option<f64>,
        gm_wall: Option<f64>,
        instr: u64,
        wall: f64,
        rss: f64,
        cpu: f64,
        all_accepted: bool,
    }
    let mut rows = vec![];
    for c in &f.checkers {
        let rs: Vec<&KernelResult> = programs.iter().filter_map(|p| get(&c.name, p)).collect();
        // The machines the checker ran on (the reference ran on every machine).
        let machines: BTreeSet<&str> =
            f.results.iter().filter(|r| r.checker == c.name).map(|r| r.machine.as_str()).collect();
        let (mut ri, mut rw) = (vec![], vec![]);
        let mut others = BTreeMap::new();
        let (mut instr, mut wall, mut rss, mut accepted, mut cpu) = (0u64, 0.0, 0.0f64, 0, 0.0);
        for r in &rs {
            if r.status == "accepted" {
                accepted += 1;
                instr += r.instructions;
                wall += r.wall_s;
                cpu += r.cpu_s;
                rss = rss.max(r.max_rss_mib);
                if let Some(o) = official.get(&(refm(&r.machine), r.program.clone())) {
                    if r.instructions > 0 && o.instructions > 0 {
                        ri.push(r.instructions as f64 / o.instructions as f64);
                    }
                    rw.push(r.wall_s / o.wall_s);
                }
            } else {
                *others.entry(r.status.clone()).or_insert(0) += 1;
            }
        }
        rows.push(Row {
            name: c.name.clone(),
            machine: machines.into_iter().collect::<Vec<_>>().join(","),
            accepted,
            others,
            gm_instr: geomean(&ri),
            gm_wall: geomean(&rw),
            instr,
            wall,
            rss,
            cpu,
            all_accepted: accepted == programs.len(),
        });
    }
    // Checkers that accept everything first, by geometric mean of the instruction ratio.
    rows.sort_by(|a, b| {
        (b.all_accepted, b.accepted)
            .cmp(&(a.all_accepted, a.accepted))
            .then(a.gm_instr.unwrap_or(f64::MAX).partial_cmp(&b.gm_instr.unwrap_or(f64::MAX)).unwrap())
    });
    let lang = |n: &str| f.checkers.iter().find(|c| c.name == n).map(|c| c.language.clone()).unwrap_or_default();
    let threads = |n: &str| f.checkers.iter().find(|c| c.name == n).map(|c| c.threads).unwrap_or(1);
    // Every table goes into a named section, printed in order or substituted into a template.
    let mut sections: Vec<(&'static str, String)> = vec![];
    let mut s = String::new();
    macro_rules! out {
        ($($arg:tt)*) => {{
            s.push_str(&format!($($arg)*));
            s.push('\n');
        }};
    }
    // The machines.
    out!("| Machine | CPU | Cores | Memory (GiB) | OS | Linux | Checkers run there |");
    out!("|---|---|--:|--:|---|---|---|");
    for m in &f.machines {
        let id = m.id.clone().unwrap_or_default();
        let mut on: Vec<&str> = f
            .checkers
            .iter()
            .filter(|c| c.name != args.official && f.results.iter().any(|r| r.checker == c.name && r.machine == id))
            .map(|c| c.name.as_str())
            .collect();
        on.sort();
        out!(
            "| {id} | {} | {} | {} | {} | {} | {} (and {}) |",
            m.cpu,
            m.logical_cpus,
            m.memory_gib,
            m.os,
            m.kernel,
            on.join(", "),
            args.official
        );
    }
    sections.push(("machines", std::mem::take(&mut s)));
    out!("| Checker | Language | Threads declared | CPU ÷ wall | Machine | Accepted | Not accepted | Instructions ÷ official (geo. mean) | Wall ÷ official (geo. mean) | Instructions (G, accepted) | Wall (s, accepted) | Peak RSS (MiB) |");
    out!("|---|---|--:|--:|---|--:|---|--:|--:|--:|--:|--:|");
    for r in &rows {
        let others: Vec<String> = r.others.iter().map(|(k, v)| format!("{v} {k}")).collect();
        let none = r.accepted == 0;
        out!(
            "| {} | {} | {} | {} | {} | {}/{} | {} | {} | {} | {} | {} | {} |",
            r.name,
            lang_name(&lang(&r.name)),
            threads(&r.name),
            if none || r.wall <= 0.0 { "–".into() } else { format!("{:.1}", r.cpu / r.wall) },
            r.machine,
            r.accepted,
            programs.len(),
            others.join(", "),
            r.gm_instr.map(fmt_ratio).unwrap_or_else(|| "–".into()),
            r.gm_wall.map(fmt_ratio).unwrap_or_else(|| "–".into()),
            if none { "–".into() } else { fmt_ginstr(r.instr) },
            if none { "–".into() } else { fmt_secs(r.wall) },
            if none { "–".into() } else { format!("{:.0}", r.rss) }
        );
    }
    sections.push(("summary", std::mem::take(&mut s)));
    // Checkers × programs.
    for (name, metric) in [("instructions", 0), ("wall", 1)] {
        let mut head = String::from("| Checker |");
        let mut sep = String::from("|---|");
        for p in &programs {
            head.push_str(&format!(" {} |", short(p)));
            sep.push_str("--:|");
        }
        out!("{head}");
        out!("{sep}");
        for row in &rows {
            let mut line = format!("| {} |", row.name);
            for p in &programs {
                let cell = match get(&row.name, p) {
                    None => "".to_string(),
                    Some(r) if r.status == "accepted" => match official.get(&(refm(&r.machine), p.clone())) {
                        Some(o) if metric == 0 && o.instructions > 0 && r.instructions > 0 => {
                            fmt_ratio(r.instructions as f64 / o.instructions as f64)
                        }
                        Some(o) if metric == 1 => fmt_ratio(r.wall_s / o.wall_s),
                        _ => "?".into(),
                    },
                    Some(r) => status_mark(&r.status).to_string(),
                };
                line.push_str(&format!(" {cell} |"));
            }
            out!("{line}");
        }
        sections.push((name, std::mem::take(&mut s)));
    }
    // The reference itself, per machine.
    let mut machines: Vec<String> = f.machines.iter().filter_map(|m| m.id.clone()).collect();
    machines.sort();
    let mut head = String::from("| Program | Roots | Declarations | Export (MB) | SHA-256 | Official instructions (G) |");
    let mut sep = String::from("|---|--:|--:|--:|---|--:|");
    for m in &machines {
        head.push_str(&format!(" Official wall {m} (s) |"));
        sep.push_str("--:|");
    }
    out!("{head}");
    out!("{sep}");
    let (mut tot_decls, mut tot_bytes) = (0u64, 0u64);
    let mut tot_instr: BTreeMap<String, u64> = BTreeMap::new();
    let mut tot_wall: BTreeMap<String, f64> = BTreeMap::new();
    for e in &f.exports.exports {
        let decls: u64 = e.declarations.values().sum();
        tot_decls += decls;
        tot_bytes += e.bytes;
        let instr: Vec<u64> = machines.iter().filter_map(|m| official.get(&(m.clone(), e.program.clone())).map(|r| r.instructions)).collect();
        let mut line = format!(
            "| {} | {} | {} | {:.1} | `{}…` | {} |",
            e.program,
            e.roots,
            decls,
            e.bytes as f64 / 1e6,
            &e.sha256[..12],
            instr.first().map(|i| fmt_ginstr(*i)).unwrap_or_default()
        );
        for m in &machines {
            if let Some(r) = official.get(&(m.clone(), e.program.clone())) {
                *tot_instr.entry(m.clone()).or_insert(0) += r.instructions;
                *tot_wall.entry(m.clone()).or_insert(0.0) += r.wall_s;
                line.push_str(&format!(" {} |", fmt_secs(r.wall_s)));
            } else {
                line.push_str(" |");
            }
        }
        out!("{line}");
    }
    let mut line = format!(
        "| **total** | | **{tot_decls}** | **{:.0}** | | **{}** |",
        tot_bytes as f64 / 1e6,
        machines.first().and_then(|m| tot_instr.get(m)).map(|i| fmt_ginstr(*i)).unwrap_or_default()
    );
    for m in &machines {
        line.push_str(&format!(" **{}** |", tot_wall.get(m).map(|w| fmt_secs(*w)).unwrap_or_default()));
    }
    out!("{line}");
    sections.push(("exports", std::mem::take(&mut s)));
    if let Some(p) = &args.arena_results {
        let v: serde_json::Value = read_json(p)?;
        sections.push(("arena-date", v["meta"]["timestamp"].as_str().unwrap_or("?").to_string()));
        sections.push(("arena-commit", v["meta"]["git_revision"].as_str().unwrap_or("?").to_string()));
        if let Some(out) = &args.arena_subset_out {
            // The arena's metadata, its checkers' names and versions, and its results on
            // `mathlib` without the checkers' output.
            let results: Vec<serde_json::Value> = v["results"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|r| r["test"] == "mathlib")
                .map(|r| {
                    let mut r = r.clone();
                    if let Some(o) = r.as_object_mut() {
                        o.remove("stdout");
                        o.remove("stderr");
                    }
                    r
                })
                .collect();
            let checkers: Vec<serde_json::Value> = v["checkers"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|c| serde_json::json!({"name": c["name"], "language": c["language"], "version": c["version"], "url": c["url"], "rev": c["rev"]}))
                .collect();
            let test = v["tests"].as_array().into_iter().flatten().find(|t| t["name"] == "mathlib").cloned();
            let subset = serde_json::json!({"meta": v["meta"], "test": test, "checkers": checkers, "results": results});
            write_json(out, &subset)?;
        }
        out!("| Checker | Status | Wall (s) | CPU (s) | Instructions (G) | Peak RSS (MiB) | Run on |");
        out!("|---|---|--:|--:|--:|--:|---|");
        let mut rs: Vec<&serde_json::Value> =
            v["results"].as_array().into_iter().flatten().filter(|r| r["test"] == "mathlib").collect();
        rs.sort_by(|a, b| {
            let w = |r: &serde_json::Value| if r["status"] == "accepted" { r["wall_time"].as_f64().unwrap_or(f64::MAX) } else { f64::MAX };
            w(a).partial_cmp(&w(b)).unwrap()
        });
        for r in rs {
            // A measurement of 0 means none was made (a declared decline, or a killed run).
            let num = |k: &str, f: &dyn Fn(f64) -> String| match r[k].as_f64() {
                Some(x) if x > 0.0 => f(x),
                _ => "–".to_string(),
            };
            out!(
                "| {} | {} | {} | {} | {} | {} | {} |",
                r["checker"].as_str().unwrap_or(""),
                r["status"].as_str().unwrap_or(""),
                num("wall_time", &|x| fmt_secs(x)),
                num("cpu_time", &|x| fmt_secs(x)),
                num("instructions", &|x| fmt_ginstr(x as u64)),
                num("max_rss", &|x| format!("{:.0}", x / 1024.0 / 1024.0)),
                r["date"].as_str().unwrap_or("").split(' ').next().unwrap_or("")
            );
        }
        sections.push(("arena-mathlib", std::mem::take(&mut s)));
    }
    // Why the runs that did not end in an acceptance did not.
    out!("| Checker | Program | Status | Exit | Wall (s) | Output |");
    out!("|---|---|---|--:|--:|---|");
    for row in &rows {
        for p in &programs {
            if let Some(r) = get(&row.name, p).filter(|r| r.status != "accepted") {
                let msg = r
                    .message
                    .as_deref()
                    .unwrap_or("")
                    .lines()
                    .map(str::trim)
                    .filter(|l| !l.is_empty())
                    .collect::<Vec<_>>()
                    .join(" ⏎ ")
                    .replace('|', "\\|");
                // Long output: its beginning and its end (a verdict can be at either).
                let n = msg.chars().count();
                let msg: String = if n > 180 {
                    format!(
                        "{} … {}",
                        msg.chars().take(70).collect::<String>(),
                        msg.chars().skip(n - 100).collect::<String>()
                    )
                } else {
                    msg
                };
                out!(
                    "| {} | {} | {} | {} | {} | {} |",
                    row.name,
                    short(p),
                    r.status,
                    r.exit_code.map(|c| c.to_string()).unwrap_or_default(),
                    fmt_secs(r.wall_s),
                    if msg.is_empty() { String::new() } else { format!("`{}`", msg.replace('`', "'")) }
                );
            }
        }
    }
    sections.push(("failures", std::mem::take(&mut s)));
    // One line per checker.
    for row in &rows {
        if let Some(c) = f.checkers.iter().find(|c| c.name == row.name) {
            let at = match (&c.url, &c.rev) {
                (Some(u), Some(r)) => format!("[{}]({u}) at `{}`", u.trim_start_matches("https://github.com/").trim_end_matches(".git"), &r[..r.len().min(7)]),
                (Some(u), None) => format!("[{}]({u}) {}", u.trim_start_matches("https://github.com/").trim_end_matches(".git"), c.version.as_deref().unwrap_or("")),
                (None, _) => format!("Lean {}", c.version.as_deref().unwrap_or("")),
            };
            out!(
                "- **{}** ({}{}): {} — {}",
                c.name,
                lang_name(&c.language),
                if c.source == "local" { ", added for lean-bench" } else { "" },
                at,
                if c.description.ends_with('…') { c.description.clone() } else { c.description.trim_end_matches('.').to_string() + "." }
            );
        }
    }
    sections.push(("checkers", std::mem::take(&mut s)));
    let text = match &args.template {
        None => sections.iter().map(|(n, t)| format!("<!-- {n} -->\n{t}\n")).collect::<String>(),
        Some(tp) => {
            let mut t = std::fs::read_to_string(tp).map_err(|e| format!("{}: {e}", tp.display()))?;
            for (n, body) in &sections {
                t = t.replace(&format!("{{{{{n}}}}}"), body.trim_end_matches('\n'));
            }
            if let Some(i) = t.find("{{") {
                return Err(format!("{}: no section for {}", tp.display(), &t[i..(i + 40).min(t.len())]));
            }
            t
        }
    };
    match &args.readme {
        None => print!("{text}"),
        Some(readme) => {
            // Replace what is between the markers (kept) with the filled template.
            let (begin, end) = (format!("<!-- {}:begin -->", args.marker), format!("<!-- {}:end -->", args.marker));
            let old = std::fs::read_to_string(readme).map_err(|e| format!("{}: {e}", readme.display()))?;
            let new = match (old.find(&begin), old.find(&end)) {
                (Some(b), Some(e)) if b < e => {
                    format!("{}{begin}\n{}\n{}", &old[..b], text.trim_end_matches('\n'), &old[e..])
                }
                _ => return Err(format!("{}: no {begin} … {end} region", readme.display())),
            };
            std::fs::write(readme, new).map_err(|e| format!("{}: {e}", readme.display()))?;
            eprintln!("lean-bench: updated {}", readme.display());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_examples_outside_comments() {
        let src = "/-!\nexample in a doc\n-/\nexample : True := trivial\n  example (h : p) : p := h\nexamples\n-- example\nexample := @f.match_1.splitter\n";
        let (out, n) = name_examples(src);
        assert_eq!(n, 3);
        assert!(out.contains("theorem lean_bench_example_4 : True"));
        assert!(out.contains("  theorem lean_bench_example_5 (h : p)"));
        assert!(out.contains("noncomputable def lean_bench_example_8 := @f.match_1.splitter"));
        assert!(out.contains("example in a doc"));
        assert!(out.contains("examples\n"));
    }

    #[test]
    fn finds_kernel_recheck() {
        let src = "import A.B\n\n#kernel_recheck\n  x.y\n  z\n";
        let (imports, ids) = kernel_recheck(src).unwrap();
        assert_eq!(imports, vec!["A.B"]);
        assert_eq!(ids, vec!["x.y", "z"]);
    }
}
