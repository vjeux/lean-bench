//! Resolving `--toolchain` to a directory holding `bin/lean` and `bin/lake`.

use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Serialize, Clone, Debug)]
pub struct Toolchain {
    /// What the user passed to `--toolchain`.
    pub spec: String,
    /// The toolchain directory.
    pub dir: PathBuf,
    /// `lean --version`.
    pub version: String,
    /// `lean --githash`.
    pub githash: String,
    /// Environment variables set for every child of this toolchain (`--toolchain <spec>@KEY=VALUE`),
    /// so that one build can be measured with a feature on and off.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub env: Vec<(String, String)>,
    /// Directory name under `work/` for this toolchain's build products.
    #[serde(skip)]
    pub id: String,
}

impl Toolchain {
    pub fn bin(&self, tool: &str) -> PathBuf {
        self.dir.join("bin").join(tool)
    }
}

fn elan_home() -> PathBuf {
    if let Some(h) = std::env::var_os("ELAN_HOME") {
        return PathBuf::from(h);
    }
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".elan")
}

/// elan's directory name for a toolchain: `leanprover/lean4:v4.35.0` is
/// stored as `leanprover--lean4---v4.35.0`.
fn elan_dir_name(name: &str) -> String {
    name.replace('/', "--").replace(':', "---")
}

fn sanitize(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' { c } else { '_' })
        .collect()
}

fn fnv1a(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn output(cmd: &mut Command) -> Result<String, String> {
    let out = cmd.output().map_err(|e| format!("{cmd:?}: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "{cmd:?} failed ({}): {}",
            out.status,
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// `<spec>@KEY=VALUE@...`: the toolchain, then the environment variables of its children.
pub fn split_env(spec: &str) -> Result<(&str, Vec<(String, String)>), String> {
    let mut parts = spec.split('@');
    let base = parts.next().unwrap_or(spec);
    let env = parts
        .map(|kv| {
            kv.split_once('=')
                .filter(|(k, _)| !k.is_empty())
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .ok_or_else(|| format!("{spec}: `@{kv}` is not KEY=VALUE"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok((base, env))
}

/// A short name for a toolchain spec, used for result file names and in reports:
/// `leanprover/lean4:v4.35.0` → `v4.35.0`, `leanprover/lean4-nightly:nightly-2026-12-07` →
/// `nightly-2026-12-07`, a directory → its name; each `@KEY=VALUE` appended as `-KEY_VALUE`.
pub fn label(spec: &str) -> String {
    let (base, env) = split_env(spec).unwrap_or((spec, Vec::new()));
    let s = base.trim_end_matches('/');
    let mut out = if Path::new(s).join("bin").join("lean").is_file() {
        sanitize(&Path::new(s).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default())
    } else {
        sanitize(s.rsplit(':').next().unwrap_or(s))
    };
    for (k, v) in env {
        out.push('-');
        out.push_str(&sanitize(&format!("{k}={v}")));
    }
    out
}

pub fn resolve(full_spec: &str) -> Result<Toolchain, String> {
    let (spec, env) = split_env(full_spec)?;
    let as_path = Path::new(spec);
    let (dir, id_base) = if as_path.join("bin").join("lean").is_file() {
        let dir = as_path
            .canonicalize()
            .map_err(|e| format!("{spec}: {e}"))?;
        let base = dir
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "toolchain".into());
        let id_base = format!("{}-{:08x}", sanitize(&base), fnv1a(&dir.to_string_lossy()) as u32);
        (dir, id_base)
    } else if spec.contains('/') && !spec.contains(':') {
        return Err(format!(
            "{spec}: not a toolchain directory (no bin/lean) and not an elan toolchain name"
        ));
    } else if elan_home().join("toolchains").join(elan_dir_name(spec)).join("bin").join("lean").is_file() {
        // An installed elan toolchain under exactly this name, including custom toolchains
        // made with `elan toolchain link <name> <dir>`. Resolve the link so that the work
        // directory follows the actual toolchain.
        let link = elan_home().join("toolchains").join(elan_dir_name(spec));
        let dir = link.canonicalize().map_err(|e| format!("{}: {e}", link.display()))?;
        (dir, sanitize(&elan_dir_name(spec)))
    } else {
        // An elan toolchain name; a bare version such as `v4.35.0` means `leanprover/lean4:v4.35.0`.
        let name = if spec.contains(':') { spec.to_string() } else { format!("leanprover/lean4:{spec}") };
        let dir = elan_home().join("toolchains").join(elan_dir_name(&name));
        if !dir.join("bin").join("lean").is_file() {
            eprintln!("lean-bench: installing {name} with elan");
            let status = Command::new("elan")
                .args(["toolchain", "install", &name])
                .status()
                .map_err(|e| format!("elan toolchain install {name}: {e} (is elan on PATH?)"))?;
            if !status.success() || !dir.join("bin").join("lean").is_file() {
                return Err(format!("elan toolchain install {name} failed ({status})"));
            }
        }
        (dir, sanitize(&elan_dir_name(&name)))
    };
    for tool in ["lean", "lake"] {
        if !dir.join("bin").join(tool).is_file() {
            return Err(format!("{}: no bin/{tool}", dir.display()));
        }
    }
    let lean = dir.join("bin").join("lean");
    let version = output(Command::new(&lean).arg("--version"))?;
    let githash = output(Command::new(&lean).arg("--githash"))?;
    let short: String = githash.chars().take(12).collect();
    let env_tag = if env.is_empty() {
        String::new()
    } else {
        let joined: Vec<String> = env.iter().map(|(k, v)| format!("{k}={v}")).collect();
        format!("-env{:08x}", fnv1a(&joined.join("\0")) as u32)
    };
    Ok(Toolchain {
        spec: full_spec.to_string(),
        id: format!("{id_base}-{short}{env_tag}"),
        env,
        dir,
        version,
        githash,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toolchain_env_suffixes() {
        assert_eq!(split_env("v4.36.0").unwrap(), ("v4.36.0", vec![]));
        assert_eq!(
            split_env("/tc/slean@SLEAN_OFF=sat-bitblast@X=a=b").unwrap(),
            (
                "/tc/slean",
                vec![
                    ("SLEAN_OFF".to_string(), "sat-bitblast".to_string()),
                    ("X".to_string(), "a=b".to_string())
                ]
            )
        );
        assert!(split_env("v4.36.0@novalue").is_err());
        assert!(split_env("v4.36.0@=1").is_err());
        assert_eq!(label("leanprover/lean4:v4.36.0@SLEAN_OFF=sat-bitblast"), "v4.36.0-SLEAN_OFF_sat-bitblast");
    }
}
