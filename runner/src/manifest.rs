//! The suite description, `bench.toml`.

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
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Lean => "lean",
            Kind::Mathlib => "mathlib",
            Kind::LakeBuild => "lake-build",
            Kind::LakeExe => "lake-exe",
        }
    }
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Bench {
    /// Unique name, `<tier>/<program>`.
    pub name: String,
    /// What the program mostly stresses; results are also aggregated per category.
    pub category: String,
    pub kind: Kind,
    /// File (for `lean` and `mathlib`) or Lake project directory, relative to the suite root.
    pub path: String,
    /// Extra arguments: to `lean` for `lean`/`mathlib`, to the executable for `lake-exe`.
    #[serde(default)]
    pub args: Vec<String>,
    /// Executable target name for `lake-exe`.
    #[serde(default)]
    pub exe: Option<String>,
    /// Substrings that must all appear in the program's output for a run to count.
    #[serde(default)]
    pub expect: Vec<String>,
    /// Per-run timeout in seconds.
    #[serde(default = "default_timeout")]
    pub timeout_s: u64,
    /// Where the program comes from.
    pub source: String,
    /// One line on what the program does.
    pub description: String,
}

fn default_timeout() -> u64 {
    900
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub bench: Vec<Bench>,
}

pub fn load(suite: &Path) -> Result<Manifest, String> {
    let path = suite.join("bench.toml");
    let text =
        std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let m: Manifest = toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut seen = std::collections::HashSet::new();
    for b in &m.bench {
        if !seen.insert(b.name.clone()) {
            return Err(format!("bench.toml: duplicate benchmark name {}", b.name));
        }
        let p = suite.join(&b.path);
        match b.kind {
            Kind::Lean | Kind::Mathlib if !p.is_file() => {
                return Err(format!("{}: {} is not a file", b.name, p.display()))
            }
            Kind::LakeBuild | Kind::LakeExe if !p.join("lakefile.toml").is_file() => {
                return Err(format!("{}: {} holds no lakefile.toml", b.name, p.display()))
            }
            _ => {}
        }
        if b.kind == Kind::LakeExe && b.exe.is_none() {
            return Err(format!("{}: kind lake-exe needs `exe`", b.name));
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
