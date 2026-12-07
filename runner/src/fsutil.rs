//! File-system helpers.

use std::path::Path;

/// Copies the directory tree `src` to `dst` (created if needed), skipping
/// Lake build state (`.lake` directories) so the copy starts clean.
/// Existing files in `dst` are overwritten; files only in `dst` are kept.
pub fn copy_tree(src: &Path, dst: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dst).map_err(|e| format!("{}: {e}", dst.display()))?;
    let entries = std::fs::read_dir(src).map_err(|e| format!("{}: {e}", src.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name();
        if name == ".lake" {
            continue;
        }
        let from = entry.path();
        let to = dst.join(&name);
        let ty = entry.file_type().map_err(|e| e.to_string())?;
        if ty.is_dir() {
            copy_tree(&from, &to)?;
        } else if ty.is_file() {
            let same = match (std::fs::read(&from), std::fs::read(&to)) {
                (Ok(a), Ok(b)) => a == b,
                _ => false,
            };
            if !same {
                std::fs::copy(&from, &to)
                    .map_err(|e| format!("copy {} -> {}: {e}", from.display(), to.display()))?;
            }
        }
    }
    Ok(())
}

/// Removes a directory tree if it exists.
pub fn remove_tree(p: &Path) -> Result<(), String> {
    match std::fs::remove_dir_all(p) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("remove {}: {e}", p.display())),
    }
}

/// A stable digest of every file under `dir` (paths and contents), used to
/// notice when a prepared copy is out of date.
pub fn tree_digest(dir: &Path) -> Result<u64, String> {
    fn walk(dir: &Path, root: &Path, h: &mut u64) -> Result<(), String> {
        let mut entries: Vec<_> = std::fs::read_dir(dir)
            .map_err(|e| format!("{}: {e}", dir.display()))?
            .collect::<Result<_, _>>()
            .map_err(|e| e.to_string())?;
        entries.sort_by_key(|e| e.file_name());
        for e in entries {
            if e.file_name() == ".lake" {
                continue;
            }
            let p = e.path();
            let ty = e.file_type().map_err(|e| e.to_string())?;
            if ty.is_dir() {
                walk(&p, root, h)?;
            } else if ty.is_file() {
                let rel = p.strip_prefix(root).unwrap_or(&p).to_string_lossy().to_string();
                mix(h, rel.as_bytes());
                mix(h, &std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?);
            }
        }
        Ok(())
    }
    let mut h = 0xcbf29ce484222325u64;
    walk(dir, dir, &mut h)?;
    Ok(h)
}

/// A digest of a byte string (FNV-1a).
pub fn bytes_digest(bytes: &[u8]) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    mix(&mut h, bytes);
    h
}

fn mix(h: &mut u64, bytes: &[u8]) {
    for b in bytes {
        *h ^= *b as u64;
        *h = h.wrapping_mul(0x100000001b3);
    }
    *h ^= 0xff;
    *h = h.wrapping_mul(0x100000001b3);
}
