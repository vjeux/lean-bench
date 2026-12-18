//! `lean-bench footprint`: what each toolchain weighs: its directory on disk, the same compressed
//! as a download would be (a tar of it through `zstd -19`), and the files of the Mathlib project
//! it prepared (`run` or `setup` with a Mathlib benchmark): what a user holds on disk for Mathlib
//! with that toolchain.

use crate::toolchain::{self, Toolchain};
use serde::Serialize;
use std::collections::BTreeSet;
use std::io::Read;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(clap::Args)]
pub struct FootprintArgs {
    /// elan toolchain name or toolchain directory, as for `run`; repeat it to compare.
    #[arg(long, required = true)]
    pub toolchain: Vec<String>,
    /// Name of each toolchain in the report, once per `--toolchain`.
    #[arg(long)]
    pub label: Vec<String>,
    /// Skip the compressed size (a tar of the toolchain through `zstd -19`, which takes a minute).
    #[arg(long)]
    pub no_compress: bool,
    /// Also write the figures as JSON to this file.
    #[arg(long)]
    pub json: Option<PathBuf>,
}

/// The size of a tree: its files' bytes, and the disk they take (blocks; a file with several
/// links counted once, a reflinked or sparse file as the file system reports it).
#[derive(Serialize, Clone, Copy, Default, Debug, PartialEq)]
pub struct Size {
    pub files: u64,
    pub bytes: u64,
    pub disk_bytes: u64,
}

/// The size of the tree at `root` (symbolic links not followed; missing: zero).
pub fn tree_size(root: &Path) -> Size {
    let mut s = Size::default();
    let mut seen = BTreeSet::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let Ok(m) = std::fs::symlink_metadata(e.path()) else { continue };
            if m.is_dir() {
                stack.push(e.path());
            } else if m.is_file() && seen.insert((m.dev(), m.ino())) {
                s.files += 1;
                s.bytes += m.len();
                s.disk_bytes += m.blocks() * 512;
            }
        }
    }
    s
}

/// The bytes of a tar of `dir` through `zstd -19`, or why it could not be made.
fn compressed_bytes(dir: &Path) -> Result<u64, String> {
    let mut tar = Command::new("tar")
        .arg("-C")
        .arg(dir)
        .args(["-cf", "-", "."])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("tar: {e}"))?;
    let tar_out = tar.stdout.take().ok_or("tar: no output")?;
    let mut zstd = Command::new("zstd")
        .args(["-19", "-T0", "-q", "-c"])
        .stdin(tar_out)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("zstd: {e} (install zstd, or pass --no-compress)"))?;
    let mut out = zstd.stdout.take().ok_or("zstd: no output")?;
    let mut buf = vec![0u8; 1 << 20];
    let mut n = 0u64;
    loop {
        let k = out.read(&mut buf).map_err(|e| format!("zstd: {e}"))?;
        if k == 0 {
            break;
        }
        n += k as u64;
    }
    let (t, z) = (tar.wait().map_err(|e| e.to_string())?, zstd.wait().map_err(|e| e.to_string())?);
    if !t.success() || !z.success() {
        return Err(format!("tar | zstd failed ({t}, {z})"));
    }
    Ok(n)
}

/// The build outputs of a prepared Mathlib project: its own and every package's `.lake/build`.
fn mathlib_build_size(project: &Path) -> Option<Size> {
    let packages = project.join(".lake").join("packages");
    let rd = std::fs::read_dir(&packages).ok()?;
    let mut total = tree_size(&project.join(".lake").join("build"));
    for e in rd.flatten() {
        let s = tree_size(&e.path().join(".lake").join("build"));
        total.files += s.files;
        total.bytes += s.bytes;
        total.disk_bytes += s.disk_bytes;
    }
    Some(total)
}

#[derive(Serialize, Debug)]
pub struct Footprint {
    pub label: String,
    pub spec: String,
    pub version: String,
    pub toolchain: Size,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub toolchain_zstd_bytes: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mathlib_build: Option<Size>,
}

fn mib(b: u64) -> String {
    format!("{:.0}", b as f64 / (1024.0 * 1024.0))
}

pub fn footprint(suite: &Path, a: &FootprintArgs) -> Result<(), String> {
    let n = a.toolchain.len();
    let labels: Vec<String> = match a.label.len() {
        0 => a.toolchain.iter().map(|s| toolchain::label(s)).collect(),
        k if k == n => a.label.clone(),
        k => return Err(format!("give --label once per --toolchain ({n} toolchains, {k} labels)")),
    };
    let tcs: Vec<Toolchain> = a.toolchain.iter().map(|s| toolchain::resolve(s)).collect::<Result<_, _>>()?;
    let mut rows = vec![];
    for (tc, label) in tcs.iter().zip(&labels) {
        let dir = tc.dir.canonicalize().map_err(|e| format!("{}: {e}", tc.dir.display()))?;
        let zstd = if a.no_compress {
            None
        } else {
            match compressed_bytes(&dir) {
                Ok(b) => Some(b),
                Err(e) => {
                    eprintln!("lean-bench: {label}: no compressed size: {e}");
                    None
                }
            }
        };
        let project = suite.join("work").join(&tc.id).join("mathlib");
        rows.push(Footprint {
            label: label.clone(),
            spec: tc.spec.clone(),
            version: tc.version.clone(),
            toolchain: tree_size(&dir),
            toolchain_zstd_bytes: zstd,
            mathlib_build: mathlib_build_size(&project),
        });
    }
    println!("| toolchain | files | MiB | MiB on disk | download (tar + zstd -19), MiB | Mathlib build outputs: files | MiB | MiB on disk |");
    println!("|---|--:|--:|--:|--:|--:|--:|--:|");
    for r in &rows {
        let (mf, mb, md) = match r.mathlib_build {
            Some(s) => (s.files.to_string(), mib(s.bytes), mib(s.disk_bytes)),
            None => ("-".into(), "-".into(), "-".into()),
        };
        println!(
            "| {} | {} | {} | {} | {} | {mf} | {mb} | {md} |",
            r.label,
            r.toolchain.files,
            mib(r.toolchain.bytes),
            mib(r.toolchain.disk_bytes),
            r.toolchain_zstd_bytes.map_or("-".into(), mib)
        );
    }
    if let Some(j) = &a.json {
        std::fs::write(j, serde_json::to_string_pretty(&rows).unwrap() + "\n").map_err(|e| format!("{}: {e}", j.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tree_counts_each_file_once_and_follows_no_link() {
        let dir = std::env::temp_dir().join(format!("lean-bench-footprint-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        std::fs::write(dir.join("a"), vec![1u8; 1000]).unwrap();
        std::fs::write(dir.join("sub/b"), vec![2u8; 3000]).unwrap();
        std::fs::hard_link(dir.join("a"), dir.join("a2")).unwrap();
        std::os::unix::fs::symlink(&dir.join("sub"), dir.join("link")).unwrap();
        let s = tree_size(&dir);
        assert_eq!((s.files, s.bytes), (2, 4000));
        assert_eq!(tree_size(&dir.join("missing")), Size::default());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
