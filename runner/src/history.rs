//! `lean-bench history`: a project's own commits, one after another, each checked out over the one before and built with
//! `lake build`, as somebody does who works on the project. Every commit of the range counts, whatever it changes.
//!
//! For each commit: the build's wall and processor time, its peak memory, the modules that it built and those that failed, and
//! what the commit changed ([`crate::edits`]). With `--needed` also how many of the built modules had to be: those whose files came
//! out otherwise than they were. At the end the project is built from nothing, and every file is held against the one that
//! the builds after the edits left (`--check-every N`: every N commits, too), so that a fast build that left something stale shows.

use crate::edits::{self, Kind};
use crate::measure::{self, Exit};
use crate::run::toolchain_env;
use crate::toolchain::{self, Toolchain};
use clap::{Args, Subcommand};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

#[derive(Args)]
pub struct HistoryArgs {
    #[command(subcommand)]
    cmd: HistoryCmd,
}

#[derive(Subcommand)]
enum HistoryCmd {
    /// Build each commit of a range over the one before, and write what each took.
    Run(RunArgs),
    /// Two such runs of the same commits side by side, as Markdown.
    Compare(CompareArgs),
    /// What each commit of a range changes, and how many files stand above it; builds nothing.
    Kinds(KindsArgs),
    /// Edits by hand, one of each kind in files with many, some and no importers: each is made, built, taken back and built again.
    Edits(EditsArgs),
}

#[derive(Args)]
struct RunArgs {
    /// The project's working tree, with its packages in place (`.lake/packages`) and a `.git` that has the commits. Its files are
    /// overwritten.
    #[arg(long)]
    project: PathBuf,
    /// A toolchain directory, or an elan toolchain name; `@KEY=VALUE` sets a variable for it.
    #[arg(long)]
    toolchain: String,
    /// The project's name in the reports, such as `leanprover-community/mathlib4`.
    #[arg(long)]
    name: String,
    /// The toolchain's name in the reports.
    #[arg(long)]
    label: Option<String>,
    /// The commit before the first one that's timed: it's built first, untimed.
    #[arg(long)]
    base: String,
    /// The last commit.
    #[arg(long)]
    last: String,
    /// Where the results go (JSON), written after each commit.
    #[arg(long)]
    out: PathBuf,
    /// Directory of the builds' logs (default: the results' name with `.logs`).
    #[arg(long)]
    logs: Option<PathBuf>,
    /// Go on after the last commit that the results already have.
    #[arg(long)]
    resume: bool,
    /// Also count, for each commit, the built modules whose files came out otherwise than they were.
    #[arg(long)]
    needed: bool,
    /// Build from nothing every N commits and compare every file (it's always done after the last one).
    #[arg(long)]
    check_every: Option<usize>,
    /// Skip the build from nothing after the last commit.
    #[arg(long)]
    no_check: bool,
    /// Seconds that one build may take.
    #[arg(long, default_value_t = 7200)]
    timeout_s: u64,
    /// What `lake build` is given (targets).
    #[arg(last = true)]
    targets: Vec<String>,
}

#[derive(Args)]
struct CompareArgs {
    /// The results of the toolchain to compare with (stock Lean's).
    base: PathBuf,
    other: PathBuf,
    /// How many of the slowest commits to list.
    #[arg(long, default_value_t = 10)]
    slowest: usize,
}

#[derive(Args)]
struct KindsArgs {
    /// The project's git directory.
    #[arg(long)]
    repo: PathBuf,
    #[arg(long)]
    base: String,
    #[arg(long)]
    last: String,
}

#[derive(Args)]
struct EditsArgs {
    /// The project's working tree, built, with its packages in place. Its files are edited and put back.
    #[arg(long)]
    project: PathBuf,
    /// A toolchain directory, or an elan toolchain name; `@KEY=VALUE` sets a variable for it.
    #[arg(long)]
    toolchain: String,
    #[arg(long)]
    name: String,
    /// The toolchain's name in the reports.
    #[arg(long)]
    label: Option<String>,
    /// The edits (TOML): `[[edit]]` with `kind`, `file`, `find` (once in the file) and `replace`; `[[edit]]` with `new_file` and
    /// `text` also makes a file.
    #[arg(long)]
    edits: PathBuf,
    #[arg(long)]
    out: PathBuf,
    #[arg(long, default_value_t = 7200)]
    timeout_s: u64,
    #[arg(last = true)]
    targets: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EditList {
    edit: Vec<HandEdit>,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
struct HandEdit {
    /// What kind of edit it is, in words.
    kind: String,
    file: String,
    #[serde(default)]
    find: String,
    #[serde(default)]
    replace: String,
    /// A second place in the same file that the edit changes, too.
    #[serde(default)]
    and_find: String,
    #[serde(default)]
    and_replace: String,
    #[serde(default)]
    new_file: Option<String>,
    #[serde(default)]
    text: String,
    /// What somebody who reads the list should know, such as that files above don't compile with it.
    #[serde(default)]
    note: String,
}

/// One edit by hand: made and built, then taken back and built.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Made {
    pub kind: String,
    pub file: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
    pub above: usize,
    pub wall_s: f64,
    pub cpu_s: f64,
    pub peak_anon_kb: Option<u64>,
    pub exit: String,
    pub built: usize,
    /// Of the built modules those whose files came out otherwise.
    pub needed: usize,
    pub failed: Vec<String>,
    /// A digest of what the build said of each module that failed.
    pub errors: u64,
    pub back_wall_s: f64,
    pub back_cpu_s: f64,
    pub back_exit: String,
    pub back_built: usize,
    /// Modules whose files aren't what they were before the edit, once it's taken back: anything here is a wrong build.
    pub otherwise_after: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Edits {
    pub schema: u32,
    pub name: String,
    pub toolchain: String,
    pub version: String,
    pub machine: crate::machine::Machine,
    pub started_utc: String,
    pub nothing_to_do_s: f64,
    pub made: Vec<Made>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct History {
    pub schema: u32,
    pub name: String,
    pub toolchain: String,
    pub version: String,
    pub machine: crate::machine::Machine,
    pub started_utc: String,
    pub base: String,
    pub targets: Vec<String>,
    /// A `lake build` right after the untimed build of the base commit.
    pub nothing_to_do_s: Option<f64>,
    pub steps: Vec<Step>,
    pub checks: Vec<Check>,
}

/// One commit, built over the one before.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Step {
    pub commit: String,
    pub subject: String,
    /// What it changes, the strongest kind first.
    pub kinds: Vec<Kind>,
    pub lean_files: usize,
    /// Files of the project that import a changed one, directly or through others.
    pub above: usize,
    pub wall_s: f64,
    pub cpu_s: f64,
    pub max_rss_kb: u64,
    pub peak_anon_kb: Option<u64>,
    pub exit: String,
    pub built: usize,
    pub failed: Vec<String>,
    /// Of the built modules those whose files came out otherwise, or that weren't there before (`--needed`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub needed: Option<usize>,
}

/// A build from nothing beside what the builds after the edits left.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Check {
    pub commit: String,
    pub wall_s: f64,
    pub cpu_s: f64,
    pub peak_anon_kb: Option<u64>,
    pub exit: String,
    pub files: usize,
    /// Files that the build from nothing wrote and the others don't have, or have otherwise.
    pub different: Vec<String>,
    /// Files that only the builds after the edits have: Lake doesn't delete what a module that's gone has left.
    pub left_over: usize,
}

pub fn history(args: &HistoryArgs) -> Result<(), String> {
    match &args.cmd {
        HistoryCmd::Run(a) => run(a),
        HistoryCmd::Compare(a) => compare(a),
        HistoryCmd::Kinds(a) => kinds(a),
        HistoryCmd::Edits(a) => by_hand(a),
    }
}

fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git").arg("-C").arg(dir).args(args).output().map_err(|e| format!("git: {e}"))?;
    if !out.status.success() {
        return Err(format!("git {}: {}", args.join(" "), String::from_utf8_lossy(&out.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

/// The commits after `base` up to `last` on the line of first parents, oldest first.
fn commits(repo: &Path, base: &str, last: &str) -> Result<Vec<String>, String> {
    let range = format!("{base}..{last}");
    let all: Vec<String> = git(repo, &["rev-list", "--first-parent", "--reverse", &range])?.lines().map(str::to_string).collect();
    match all.first() {
        None => Err(format!("{range}: no commits")),
        Some(first) if git(repo, &["rev-parse", &format!("{first}^1")])?.trim() != git(repo, &["rev-parse", base])?.trim() => {
            Err(format!("{base} isn't on the line of first parents of {last}"))
        }
        Some(_) => Ok(all),
    }
}

/// What a commit changes against its first parent, and the files above it.
struct Changed {
    kinds: Vec<Kind>,
    lean_files: usize,
    above: usize,
}

fn changed(repo: &Path, commit: &str) -> Result<Changed, String> {
    let parent = format!("{commit}^1");
    let list = git(repo, &["diff", "--name-status", "--no-renames", "-z", &parent, commit])?;
    let mut fields = list.split('\0').filter(|f| !f.is_empty());
    let mut kinds = BTreeSet::new();
    let mut files = vec![];
    while let (Some(status), Some(path)) = (fields.next(), fields.next()) {
        if !path.ends_with(".lean") {
            continue;
        }
        files.push(path.to_string());
        if matches!(path, "lakefile.lean") {
            kinds.insert(Kind::Setup);
            continue;
        }
        let text = |at: &str| git(repo, &["show", &format!("{at}:{path}")]);
        match status {
            "A" => {
                kinds.insert(Kind::Files);
            }
            "D" => {
                kinds.insert(Kind::Files);
            }
            _ => kinds.extend(edits::kinds(&text(&parent)?, &text(commit)?)),
        }
    }
    for f in ["lakefile.toml", "lake-manifest.json", "lean-toolchain"] {
        if list.split('\0').any(|p| p == f) {
            kinds.insert(Kind::Setup);
        }
    }
    if kinds.is_empty() {
        kinds.insert(Kind::NoLean);
    }
    let above = if files.is_empty() { 0 } else { above(repo, commit, &files)? };
    Ok(Changed { kinds: kinds.into_iter().rev().collect(), lean_files: files.len(), above })
}

/// How many files of the tree at `commit` import one of `files`, directly or through others.
fn above(repo: &Path, commit: &str, files: &[String]) -> Result<usize, String> {
    // `git grep` over the import lines of the whole tree: one process, whatever the project's size.
    let pattern = r"^\(public \|private \|meta \)*import ";
    let out = Command::new("git").arg("-C").arg(repo).args(["grep", "-I", "-e", pattern, commit, "--", "*.lean"]).output().map_err(|e| format!("git: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let mut importers: HashMap<String, Vec<String>> = HashMap::new();
    for line in text.lines() {
        let Some(rest) = line.split_once(':').map(|x| x.1) else { continue };
        let Some((path, import)) = rest.split_once(':') else { continue };
        let Some((_, names)) = import.split_once("import ") else { continue };
        for name in names.split_whitespace().filter(|n| *n != "all").take_while(|n| !n.starts_with("--") && !n.starts_with("/-")) {
            importers.entry(name.replace(['«', '»'], "")).or_default().push(path.to_string());
        }
    }
    let module = |path: &str| path.trim_end_matches(".lean").replace('/', ".");
    let mut seen: BTreeSet<String> = files.iter().cloned().collect();
    let mut stack: Vec<String> = files.to_vec();
    let mut above = 0;
    while let Some(path) = stack.pop() {
        // A library may lie in a directory of its own (`src/Foo.lean` is `Foo`): every ending of the path is tried.
        let whole = module(&path);
        let mut names = vec![whole.as_str()];
        names.extend(whole.match_indices('.').map(|(i, _)| &whole[i + 1..]));
        for name in names {
            for p in importers.get(name).into_iter().flatten() {
                if seen.insert(p.clone()) {
                    above += 1;
                    stack.push(p.clone());
                }
            }
        }
    }
    Ok(above)
}

fn kinds(a: &KindsArgs) -> Result<(), String> {
    let mut by_kind: BTreeMap<Kind, (usize, usize)> = BTreeMap::new();
    for c in commits(&a.repo, &a.base, &a.last)? {
        let ch = changed(&a.repo, &c)?;
        let subject = git(&a.repo, &["log", "-1", "--format=%s", &c])?;
        let names: Vec<&str> = ch.kinds.iter().map(|k| k.name()).collect();
        println!("{} {:4} files, {:5} above  {}  | {}", &c[..10], ch.lean_files, ch.above, names.join("; "), subject.trim());
        let e = by_kind.entry(ch.kinds[0]).or_default();
        e.0 += 1;
        e.1 += ch.above;
    }
    println!();
    for (k, (n, above)) in by_kind.iter().rev() {
        println!("{n:5} commits, {above:7} files above them: {}", k.name());
    }
    Ok(())
}

/// The modules' files of a build directory by path, each with its length and modification time.
type Stamps = BTreeMap<String, (u64, u128)>;

fn build_dir(project: &Path) -> PathBuf {
    project.join(".lake").join("build")
}

/// What a module's file is counted by: not Lake's own records, which name what they were made from.
fn is_output(rel: &str) -> bool {
    !(rel.ends_with(".trace") || rel.ends_with(".hash") || rel.ends_with(".log") || rel.ends_with(".rsp") || rel.contains("/.") || rel.starts_with('.'))
}

/// The module whose file `rel` (below `.lake/build`) is, if it's one of `lib/lean` or `ir`.
fn module_of(rel: &str) -> Option<String> {
    let rest = rel.strip_prefix("lib/lean/").or_else(|| rel.strip_prefix("lib/")).or_else(|| rel.strip_prefix("ir/"))?;
    let (dir, file) = rest.rsplit_once('/').map_or(("", rest), |(d, f)| (d, f));
    let stem = file.split('.').next()?;
    Some(if dir.is_empty() { stem.to_string() } else { format!("{}.{stem}", dir.replace('/', ".")) })
}

/// What a module's file says, as a digest. Two builds of one text give the same `.olean` files byte for byte. A `.slean` file (slean's,
/// one for a module) also holds what Lake recorded of its build, with the time, so there it's the content's own id that counts: 32
/// bytes at 48 of the header, which slean checks against the content when it opens the file. It covers what the module is, not the
/// editor's index, the C code, or Lake's records.
fn content(p: &Path) -> u64 {
    use std::io::Read;
    if p.extension().is_some_and(|e| e == "slean") {
        let mut head = [0u8; 80];
        let read = std::fs::File::open(p).and_then(|mut f| f.read_exact(&mut head));
        if read.is_ok() && head.starts_with(b"SLEANPK") {
            return crate::fsutil::bytes_digest(&head[48..]);
        }
    }
    crate::corpus::file_digest(p)
}

/// The digests of a build's output files, kept from one build to the next: only files with another stamp are read again.
#[derive(Default)]
struct Digests {
    stamps: Stamps,
    digests: BTreeMap<String, u64>,
}

impl Digests {
    /// Reads what's new or changed below `root`; the modules of which a file came out otherwise, or wasn't there.
    fn update(&mut self, root: &Path) -> BTreeSet<String> {
        let now: Stamps = crate::corpus::stamps(root).into_iter().filter(|(k, _)| is_output(k)).collect();
        let changed: Vec<&String> = now.iter().filter(|(k, v)| self.stamps.get(*k) != Some(v)).map(|(k, _)| k).collect();
        let threads = std::thread::available_parallelism().map_or(8, |n| n.get()).min(64);
        let next = std::sync::atomic::AtomicUsize::new(0);
        let read: Vec<(String, u64)> = std::thread::scope(|s| {
            let workers: Vec<_> = (0..threads)
                .map(|_| {
                    s.spawn(|| {
                        let mut out = vec![];
                        loop {
                            let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            let Some(k) = changed.get(i) else { break out };
                            out.push(((*k).clone(), content(&root.join(k))));
                        }
                    })
                })
                .collect();
            workers.into_iter().flat_map(|w| w.join().unwrap_or_default()).collect()
        });
        let mut otherwise = BTreeSet::new();
        for (k, d) in read {
            if self.digests.get(&k) != Some(&d) {
                otherwise.extend(module_of(&k));
            }
            self.digests.insert(k, d);
        }
        self.digests.retain(|k, _| now.contains_key(k));
        self.stamps = now;
        otherwise
    }
}

/// The modules that a build's log says were built, and those that failed.
fn built(log: &Path) -> (BTreeSet<String>, Vec<String>) {
    let text = String::from_utf8_lossy(&std::fs::read(log).unwrap_or_default()).to_string();
    let (mut ok, mut failed) = (BTreeSet::new(), vec![]);
    for line in text.lines() {
        let line = crate::corpus::strip_ansi(line);
        let line = line.trim();
        let Some((verb, target)) = crate::corpus::progress_line(line) else { continue };
        if !crate::corpus::is_module(target) {
            continue;
        }
        if line.starts_with('✖') {
            failed.push(target.to_string());
        } else if verb == "Built" {
            ok.insert(target.to_string());
        }
    }
    (ok, failed)
}

struct Builder<'a> {
    tc: &'a Toolchain,
    project: &'a Path,
    targets: &'a [String],
    timeout: Duration,
}

impl Builder<'_> {
    fn build(&self, log: &Path) -> Result<measure::Sample, String> {
        self.build_with(log, &[])
    }

    fn build_with(&self, log: &Path, env: &[(&str, &Path)]) -> Result<measure::Sample, String> {
        let mut cmd = Command::new(self.tc.bin("lake"));
        cmd.arg("build").args(self.targets).current_dir(self.project);
        toolchain_env(&mut cmd, self.tc);
        cmd.envs(env.iter().copied());
        measure::run(&mut cmd, self.timeout, log)
    }
}

fn checkout(project: &Path, commit: &str) -> Result<(), String> {
    // (`--force`: the tree is this command's; files that git doesn't know, `.lake` above all, stay)
    git(project, &["checkout", "--quiet", "--force", "--detach", commit]).map(|_| ())
}

fn save(h: &History, out: &Path) -> Result<(), String> {
    let tmp = out.with_extension("json.new");
    let text = serde_json::to_string_pretty(h).map_err(|e| e.to_string())?;
    std::fs::write(&tmp, text + "\n").map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, out).map_err(|e| format!("{}: {e}", out.display()))
}

/// Builds the project from nothing beside what's there, and compares every file. What was there is put back.
fn check(b: &Builder, commit: &str, log: &Path) -> Result<Check, String> {
    let dir = build_dir(b.project);
    let kept = dir.with_file_name("build-kept");
    crate::fsutil::remove_tree(&kept)?;
    std::fs::rename(&dir, &kept).map_err(|e| format!("{}: {e}", dir.display()))?;
    // (where the project turns on Lake's cache of build results, it's an empty one: nothing comes from an earlier build)
    let cache = log.with_extension("cache");
    crate::fsutil::remove_tree(&cache)?;
    std::fs::create_dir_all(&cache).map_err(|e| format!("{}: {e}", cache.display()))?;
    let s = b.build_with(log, &[("LAKE_CACHE_DIR", &cache)]);
    crate::fsutil::remove_tree(&cache)?;
    let clean: Stamps = crate::corpus::stamps(&dir).into_iter().filter(|(k, _)| is_output(k)).collect();
    let after: Stamps = crate::corpus::stamps(&kept).into_iter().filter(|(k, _)| is_output(k)).collect();
    let mut different = vec![];
    for (k, st) in &clean {
        let same = after.get(k).is_some_and(|o| o.0 == st.0 || k.ends_with(".slean")) && content(&dir.join(k)) == content(&kept.join(k));
        if !same {
            different.push(k.clone());
        }
    }
    let left_over = after.keys().filter(|k| !clean.contains_key(*k)).count();
    // (what differs is kept for a look)
    if different.is_empty() {
        crate::fsutil::remove_tree(&dir)?;
    } else {
        let aside = dir.with_file_name(format!("build-clean-{}", &commit[..10]));
        crate::fsutil::remove_tree(&aside)?;
        std::fs::rename(&dir, &aside).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    std::fs::rename(&kept, &dir).map_err(|e| format!("{}: {e}", kept.display()))?;
    let s = s?;
    Ok(Check {
        commit: commit.to_string(),
        wall_s: s.wall_s,
        cpu_s: s.user_s + s.sys_s,
        peak_anon_kb: s.peak_anon_kb,
        exit: s.exit.to_string(),
        files: clean.len(),
        different,
        left_over,
    })
}

fn run(a: &RunArgs) -> Result<(), String> {
    let tc = toolchain::resolve(&a.toolchain)?;
    let project = a.project.canonicalize().map_err(|e| format!("{}: {e}", a.project.display()))?;
    let logs = a.logs.clone().unwrap_or_else(|| a.out.with_extension("logs"));
    std::fs::create_dir_all(&logs).map_err(|e| format!("{}: {e}", logs.display()))?;
    let all = commits(&project, &a.base, &a.last)?;
    let b = Builder { tc: &tc, project: &project, targets: &a.targets, timeout: Duration::from_secs(a.timeout_s) };
    let mut h = History {
        schema: 1,
        name: a.name.clone(),
        toolchain: a.label.clone().unwrap_or_else(|| toolchain::label(&a.toolchain)),
        version: tc.version.clone(),
        machine: crate::machine::describe(),
        started_utc: crate::machine::now_utc().1,
        base: a.base.clone(),
        targets: a.targets.clone(),
        nothing_to_do_s: None,
        steps: vec![],
        checks: vec![],
    };
    if a.resume && a.out.is_file() {
        let text = std::fs::read_to_string(&a.out).map_err(|e| format!("{}: {e}", a.out.display()))?;
        h = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", a.out.display()))?;
    }
    let done = h.steps.len();
    if h.steps.iter().zip(&all).any(|(s, c)| s.commit != *c) {
        return Err(format!("{}: has other commits than {}..{}", a.out.display(), a.base, a.last));
    }
    println!("{}: {} commits, {} ({})", a.name, all.len(), h.toolchain, h.version);
    // The commit before the first one that's timed now, untimed; and once more with nothing to do.
    let before = if done == 0 { a.base.clone() } else { all[done - 1].clone() };
    checkout(&project, &before)?;
    let s = b.build(&logs.join("base.log"))?;
    println!("  before the first commit: {:.1} s, {}", s.wall_s, s.exit);
    if h.nothing_to_do_s.is_none() {
        let s = b.build(&logs.join("nothing-to-do.log"))?;
        h.nothing_to_do_s = Some(s.wall_s);
        println!("  nothing to do: {:.2} s", s.wall_s);
    }
    let mut digests = Digests::default();
    if a.needed {
        digests.update(&build_dir(&project));
    }
    for (i, c) in all.iter().enumerate().skip(done) {
        let ch = changed(&project, c)?;
        let subject = git(&project, &["log", "-1", "--format=%s", c])?.trim().to_string();
        checkout(&project, c)?;
        let log = logs.join(format!("{:04}-{}.log", i + 1, &c[..10]));
        let s = b.build(&log)?;
        let (ok, failed) = built(&log);
        let needed = a.needed.then(|| {
            let otherwise = digests.update(&build_dir(&project));
            ok.iter().filter(|m| otherwise.contains(*m)).count()
        });
        println!(
            "  {:4}/{} {} {:8.1} s {:8.0} s cpu, built {:5}{}{}, {} files, {} above; {}{}",
            i + 1,
            all.len(),
            &c[..10],
            s.wall_s,
            s.user_s + s.sys_s,
            ok.len(),
            needed.map_or(String::new(), |n| format!(" (needed {n})")),
            if failed.is_empty() { String::new() } else { format!(", failed {}", failed.len()) },
            ch.lean_files,
            ch.above,
            ch.kinds[0].name(),
            if s.exit == Exit::Code(0) { String::new() } else { format!("  [{}]", s.exit) },
        );
        h.steps.push(Step {
            commit: c.clone(),
            subject,
            kinds: ch.kinds,
            lean_files: ch.lean_files,
            above: ch.above,
            wall_s: s.wall_s,
            cpu_s: s.user_s + s.sys_s,
            max_rss_kb: s.max_rss_kb,
            peak_anon_kb: s.peak_anon_kb,
            exit: s.exit.to_string(),
            built: ok.len(),
            failed,
            needed,
        });
        save(&h, &a.out)?;
        let last = i + 1 == all.len();
        if (last && !a.no_check) || (!last && a.check_every.is_some_and(|n| n > 0 && (i + 1) % n == 0)) {
            let ck = check(&b, c, &logs.join(format!("{:04}-{}.from-nothing.log", i + 1, &c[..10])))?;
            println!(
                "  from nothing at {}: {:.1} s, {}, {} files, {} different, {} left over",
                &c[..10],
                ck.wall_s,
                ck.exit,
                ck.files,
                ck.different.len(),
                ck.left_over
            );
            h.checks.push(ck);
            save(&h, &a.out)?;
        }
    }
    let total: f64 = h.steps.iter().map(|s| s.wall_s).sum();
    println!("{}: {} commits in {:.1} s", a.name, h.steps.len(), total);
    Ok(())
}

/// The text with the edit made.
fn edited(e: &HandEdit, text: &str) -> Result<String, String> {
    let once = |text: &str, find: &str, replace: &str| match text.matches(find).count() {
        1 => Ok(text.replacen(find, replace, 1)),
        n => Err(format!("{}, {}: {n} places have {find:?}, not one", e.file, e.kind)),
    };
    let mut text = if e.find.is_empty() { text.to_string() } else { once(text, &e.find, &e.replace)? };
    if !e.and_find.is_empty() {
        text = once(&text, &e.and_find, &e.and_replace)?;
    }
    Ok(text)
}

/// The files above `file` in a working tree, by their import lines.
fn above_in_tree(project: &Path, file: &str) -> usize {
    git(project, &["rev-parse", "HEAD"]).ok().and_then(|c| above(project, c.trim(), &[file.to_string()]).ok()).unwrap_or(0)
}

fn by_hand(a: &EditsArgs) -> Result<(), String> {
    let tc = toolchain::resolve(&a.toolchain)?;
    let project = a.project.canonicalize().map_err(|e| format!("{}: {e}", a.project.display()))?;
    let text = std::fs::read_to_string(&a.edits).map_err(|e| format!("{}: {e}", a.edits.display()))?;
    let list: EditList = toml::from_str(&text).map_err(|e| format!("{}: {e}", a.edits.display()))?;
    let logs = a.out.with_extension("logs");
    std::fs::create_dir_all(&logs).map_err(|e| format!("{}: {e}", logs.display()))?;
    // Every edit has to fit before the first one is made.
    for e in &list.edit {
        let text = std::fs::read_to_string(project.join(&e.file)).map_err(|x| format!("{}: {x}", e.file))?;
        if edited(e, &text)? == text && e.new_file.is_none() {
            return Err(format!("{}, {}: changes nothing", e.file, e.kind));
        }
    }
    let b = Builder { tc: &tc, project: &project, targets: &a.targets, timeout: Duration::from_secs(a.timeout_s) };
    let ok = |s: &measure::Sample, what: &str, log: &Path| match s.exit {
        Exit::Code(0) => Ok(()),
        x => Err(format!("{what}: {x}; log {}:\n{}", log.display(), measure::tail(log, 30))),
    };
    let log = logs.join("base.log");
    let s = b.build(&log)?;
    ok(&s, "the project as it is", &log)?;
    println!("{}: {} edits, before the first one: {:.1} s", a.name, list.edit.len(), s.wall_s);
    let log = logs.join("nothing-to-do.log");
    let s = b.build(&log)?;
    ok(&s, "with nothing to do", &log)?;
    let mut h = Edits {
        schema: 1,
        name: a.name.clone(),
        toolchain: a.label.clone().unwrap_or_else(|| toolchain::label(&a.toolchain)),
        version: tc.version.clone(),
        machine: crate::machine::describe(),
        started_utc: crate::machine::now_utc().1,
        nothing_to_do_s: s.wall_s,
        made: vec![],
    };
    let root = build_dir(&project);
    let mut now = Digests::default();
    now.update(&root);
    let first = now.digests.clone();
    for (i, e) in list.edit.iter().enumerate() {
        let path = project.join(&e.file);
        let before = std::fs::read_to_string(&path).map_err(|x| format!("{}: {x}", e.file))?;
        std::fs::write(&path, edited(e, &before)?).map_err(|x| format!("{}: {x}", e.file))?;
        if let Some(f) = &e.new_file {
            std::fs::write(project.join(f), &e.text).map_err(|x| format!("{f}: {x}"))?;
        }
        let log = logs.join(format!("{:03}.log", i + 1));
        let s = b.build(&log)?;
        let (done, failed) = built(&log);
        let otherwise = now.update(&root);
        let said = crate::corpus::diagnostics(&log);
        let errors: String = failed.iter().map(|m| format!("{m}\n{}\n", said.get(m).map(|l| l.join("\n")).unwrap_or_default())).collect();
        std::fs::write(&path, &before).map_err(|x| format!("{}: {x}", e.file))?;
        if let Some(f) = &e.new_file {
            crate::fsutil::remove_tree(&project.join(f))?;
        }
        let log = logs.join(format!("{:03}.back.log", i + 1));
        let r = b.build(&log)?;
        let (back, _) = built(&log);
        now.update(&root);
        // (a file that the edit's own new module left is nobody's fault: Lake doesn't delete it)
        let otherwise_after: BTreeSet<String> =
            first.iter().filter(|(k, d)| now.digests.get(*k) != Some(d)).filter_map(|(k, _)| module_of(k)).collect();
        let m = Made {
            kind: e.kind.clone(),
            file: e.file.clone(),
            note: e.note.clone(),
            above: above_in_tree(&project, &e.file),
            wall_s: s.wall_s,
            cpu_s: s.user_s + s.sys_s,
            peak_anon_kb: s.peak_anon_kb,
            exit: s.exit.to_string(),
            built: done.len(),
            needed: done.iter().filter(|m| otherwise.contains(*m)).count(),
            failed,
            errors: crate::fsutil::bytes_digest(errors.as_bytes()),
            back_wall_s: r.wall_s,
            back_cpu_s: r.user_s + r.sys_s,
            back_exit: r.exit.to_string(),
            back_built: back.len(),
            otherwise_after: otherwise_after.into_iter().collect(),
        };
        println!(
            "  {:3}/{} {:8.1} s and {:8.1} s back; built {} (needed {}) and {}{}{}; {}: {}",
            i + 1,
            list.edit.len(),
            m.wall_s,
            m.back_wall_s,
            m.built,
            m.needed,
            m.back_built,
            if m.failed.is_empty() { String::new() } else { format!(", failed {}", m.failed.len()) },
            if m.otherwise_after.is_empty() { String::new() } else { format!("  WRONG AFTERWARDS: {:?}", m.otherwise_after) },
            m.file,
            m.kind
        );
        h.made.push(m);
        let text = serde_json::to_string_pretty(&h).map_err(|x| x.to_string())?;
        std::fs::write(&a.out, text + "\n").map_err(|x| format!("{}: {x}", a.out.display()))?;
        if r.exit != Exit::Code(0) {
            return Err(format!("{}, {}: taken back, the project doesn't build ({}); log {}", e.file, e.kind, r.exit, log.display()));
        }
    }
    let total: f64 = h.made.iter().map(|m| m.wall_s + m.back_wall_s).sum();
    println!("{}: {} edits, made and taken back, in {total:.1} s", a.name, h.made.len());
    Ok(())
}

fn load(p: &Path) -> Result<History, String> {
    let text = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", p.display()))
}

fn time(s: f64) -> String {
    if s >= 3600.0 {
        format!("{}h {:02}m", (s / 3600.0) as u64, (s % 3600.0 / 60.0) as u64)
    } else if s >= 60.0 {
        format!("{}m {:02}s", (s / 60.0) as u64, (s % 60.0) as u64)
    } else {
        format!("{s:.1}s")
    }
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    match v.len() {
        0 => 0.0,
        n if n % 2 == 1 => v[n / 2],
        n => (v[n / 2 - 1] + v[n / 2]) / 2.0,
    }
}

/// Two runs of the same edits by hand side by side.
fn compare_edits(x: &Edits, y: &Edits) {
    let pairs: Vec<(&Made, &Made)> = x.made.iter().zip(&y.made).take_while(|(p, q)| p.kind == q.kind && p.file == q.file).collect();
    println!("{}: {} edits by hand, each made, built, taken back and built again\n", x.name, pairs.len());
    println!("| edit | file | files above | {} | {} | ratio | modules built | by {} | had to be |", x.toolchain, y.toolchain, y.toolchain);
    println!("|---|---|--:|--:|--:|--:|--:|--:|--:|");
    let both = |m: &Made| m.wall_s + m.back_wall_s;
    for (p, q) in &pairs {
        println!(
            "| {} | `{}` | {} | {} | {} | {:.2} | {} | {} | {} |",
            p.kind,
            p.file,
            p.above,
            time(both(p)),
            time(both(q)),
            both(q) / both(p),
            p.built,
            q.built,
            p.needed
        );
    }
    let sum = |f: &dyn Fn(&(&Made, &Made)) -> f64| pairs.iter().map(f).sum::<f64>();
    let (s, t) = (sum(&|p| both(p.0)), sum(&|p| both(p.1)));
    println!("| **all of them** | | | {} | {} | {:.2} | | | |", time(s), time(t), t / s);
    println!("\nWith nothing to do: {:.2} and {:.2} s.", x.nothing_to_do_s, y.nothing_to_do_s);
    for (p, q) in &pairs {
        if p.exit != q.exit || p.failed.iter().collect::<BTreeSet<_>>() != q.failed.iter().collect::<BTreeSet<_>>() {
            println!("NOT ALIKE: {} in {}: {} {:?} and {} {:?}", p.kind, p.file, p.exit, p.failed, q.exit, q.failed);
        }
    }
    for h in [x, y] {
        for m in h.made.iter().filter(|m| !m.otherwise_after.is_empty()) {
            println!("WRONG with {}: {} in {}, taken back: {:?}", h.toolchain, m.kind, m.file, m.otherwise_after);
        }
    }
}

fn compare(a: &CompareArgs) -> Result<(), String> {
    let edits = |p: &Path| std::fs::read_to_string(p).ok().and_then(|t| serde_json::from_str::<Edits>(&t).ok());
    if let (Some(x), Some(y)) = (edits(&a.base), edits(&a.other)) {
        compare_edits(&x, &y);
        return Ok(());
    }
    let (x, y) = (load(&a.base)?, load(&a.other)?);
    let pairs: Vec<(&Step, &Step)> = x.steps.iter().zip(&y.steps).take_while(|(p, q)| p.commit == q.commit).collect();
    if pairs.is_empty() || x.name != y.name {
        return Err("not two runs of the same commits".into());
    }
    let sum = |f: &dyn Fn(&(&Step, &Step)) -> f64, sel: &[&(&Step, &Step)]| -> f64 { sel.iter().map(|p| f(p)).sum() };
    let line = |what: &str, sel: &[&(&Step, &Step)]| {
        let (s, t) = (sum(&|p| p.0.wall_s, sel), sum(&|p| p.1.wall_s, sel));
        let needed: Option<usize> = sel.iter().map(|p| p.0.needed).sum();
        println!(
            "| {what} | {} | {} | {} | {:.2} | {} | {} | {} |",
            sel.len(),
            time(s),
            time(t),
            t / s,
            sel.iter().map(|p| p.0.built).sum::<usize>(),
            sel.iter().map(|p| p.1.built).sum::<usize>(),
            needed.map_or("-".into(), |n| n.to_string()),
        );
    };
    let every: Vec<&(&Step, &Step)> = pairs.iter().collect();
    println!("{}: {} commits, one after another, `lake build` after each\n", x.name, pairs.len());
    println!("| commits that change | commits | {} | {} | ratio | modules built | by {} | had to be |", x.toolchain, y.toolchain, y.toolchain);
    println!("|---|--:|--:|--:|--:|--:|--:|--:|");
    line("**all of them**", &every);
    let mut groups: BTreeMap<Kind, Vec<&(&Step, &Step)>> = BTreeMap::new();
    for p in &pairs {
        groups.entry(p.0.kinds[0]).or_default().push(p);
    }
    for (k, sel) in groups.iter().rev() {
        line(k.name(), sel);
    }
    let ratio = |p: &(&Step, &Step)| p.1.wall_s / p.0.wall_s;
    println!("\nIn the middle a commit takes {} with {} and {} with {}.", time(median(pairs.iter().map(|p| p.0.wall_s).collect())), x.toolchain, time(median(pairs.iter().map(|p| p.1.wall_s).collect())), y.toolchain);
    println!("{} of {} commits take longer with {}.", pairs.iter().filter(|p| ratio(p) > 1.0).count(), pairs.len(), y.toolchain);
    let cpu = |f: &dyn Fn(&(&Step, &Step)) -> f64| pairs.iter().map(f).sum::<f64>();
    println!("Processor time: {} and {}.", time(cpu(&|p| p.0.cpu_s)), time(cpu(&|p| p.1.cpu_s)));
    let peak = |f: &dyn Fn(&(&Step, &Step)) -> Option<u64>| pairs.iter().filter_map(f).max().unwrap_or(0) as f64 / 1024.0 / 1024.0;
    println!("The most memory at once: {:.1} and {:.1} GiB.", peak(&|p| p.0.peak_anon_kb), peak(&|p| p.1.peak_anon_kb));
    if let (Some(p), Some(q)) = (x.nothing_to_do_s, y.nothing_to_do_s) {
        println!("With nothing to do: {p:.2} and {q:.2} s.");
    }
    for h in [&x, &y] {
        for c in &h.checks {
            println!("{}: from nothing at {}: {}, {}; {} files, {} otherwise than after the edits.", h.toolchain, &c.commit[..10], time(c.wall_s), c.exit, c.files, c.different.len());
        }
    }
    for (p, q) in &pairs {
        if p.exit != q.exit || p.failed.iter().collect::<BTreeSet<_>>() != q.failed.iter().collect::<BTreeSet<_>>() {
            println!("NOT ALIKE at {}: {} {:?} and {} {:?}", &p.commit[..10], p.exit, p.failed, q.exit, q.failed);
        }
    }
    let mut slow = every.clone();
    slow.sort_by(|p, q| q.1.wall_s.total_cmp(&p.1.wall_s));
    println!("\nThe slowest with {}:\n", y.toolchain);
    for p in slow.iter().take(a.slowest) {
        println!("- `{}` {} ({}, {} files, {} above): {} for {}, {} modules", &p.0.commit[..10], p.0.subject, p.0.kinds[0].name(), p.0.lean_files, p.0.above, time(p.1.wall_s), time(p.0.wall_s), p.1.built);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_files_module() {
        assert_eq!(module_of("lib/lean/A/B.olean.private").as_deref(), Some("A.B"));
        assert_eq!(module_of("ir/A/B.c").as_deref(), Some("A.B"));
        assert_eq!(module_of("lib/lean/A.slean").as_deref(), Some("A"));
        assert_eq!(module_of("bin/tool"), None);
        assert!(is_output("lib/lean/A.olean") && !is_output("lib/lean/A.trace") && !is_output("lib/lean/A.olean.hash"));
    }

    #[test]
    fn only_what_came_out_otherwise_counts() {
        let dir = std::env::temp_dir().join(format!("lean-bench-history-{}", std::process::id()));
        let lib = dir.join("lib/lean");
        std::fs::create_dir_all(&lib).unwrap();
        let mut d = Digests::default();
        std::fs::write(lib.join("A.olean"), "a").unwrap();
        std::fs::write(lib.join("B.olean"), "b").unwrap();
        assert_eq!(d.update(&dir).len(), 2);
        // written again, the same bytes: another stamp, no other content
        std::thread::sleep(Duration::from_millis(20));
        std::fs::write(lib.join("A.olean"), "a").unwrap();
        std::fs::write(lib.join("B.olean"), "c").unwrap();
        assert_eq!(d.update(&dir).into_iter().collect::<Vec<_>>(), ["B"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_log_says_what_was_built() {
        let log = std::env::temp_dir().join(format!("lean-bench-history-{}.log", std::process::id()));
        std::fs::write(&log, "✔ [2/9] Built A.B (1.2s)\nℹ [3/9] Replayed A.C\n⚠ [4/9] Built A.D (3s)\nwarning: x\n✖ [5/9] Building A.E (2s)\n✔ [6/9] Built A:static\n").unwrap();
        let (ok, failed) = built(&log);
        assert_eq!(ok.into_iter().collect::<Vec<_>>(), ["A.B", "A.D"]);
        assert_eq!(failed, ["A.E"]);
        let _ = std::fs::remove_file(&log);
    }
}
