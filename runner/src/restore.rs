//! `cache-restore`: a cold start of a Mathlib project from a remote build cache. The runner serves
//! the cache from local disk through a loopback HTTP server that it throttles to a fixed bandwidth
//! and a fixed delay per request (by default 100 Mbit/s and 30 ms), so every toolchain downloads
//! over the same network. Then it times what a user runs after cloning such a project: the
//! toolchain's fetch command, then `lake build`. By default the fetch is `lake exe cache get`
//! (Mathlib's cache tool: it builds itself, downloads the `.ltar` archives and unpacks them) with
//! `MATHLIB_CACHE_GET_URL` naming the loopback server, which serves `LEAN_BENCH_STOCK_CACHE`
//! (default `~/.cache/mathlib`, the `.ltar` files). A toolchain with a cache of its own says how
//! it restores, per toolchain label (see [`RestoreSpec`]): the directory served
//! (`--restore-dir`), the fetch command (`--restore-command`, empty when `lake build` fetches by
//! itself) and the environment of both steps (`--restore-env`), where `{url}` stands for the
//! loopback server's address.
//!
//! The project is a copy of `path` (a project requiring Mathlib) with the package sources of the
//! toolchain's prepared Mathlib project (their `.lake` build directories left out), and fresh cache
//! directories, so nothing is found locally.

use crate::manifest::Bench;
use crate::measure::{self, Exit, Sample};
use crate::toolchain::Toolchain;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// How a toolchain restores a Mathlib project from a remote cache.
#[derive(Clone, Debug, PartialEq)]
pub struct RestoreSpec {
    /// The directory the loopback server serves.
    pub dir: PathBuf,
    /// The fetch command run before `lake build` (none: `lake build` fetches by itself).
    pub command: Vec<String>,
    /// The environment of the fetch and of the build; `{url}` in a value is the server's address.
    pub env: Vec<(String, String)>,
}

impl RestoreSpec {
    /// The toolchain labelled `label`'s spec from `run`'s `--restore-dir`, `--restore-command` and
    /// `--restore-env LABEL=...` (each `LABEL=VALUE`), Mathlib's cache tool where they say nothing.
    pub fn for_label(label: &str, dirs: &[String], commands: &[String], envs: &[String]) -> Result<RestoreSpec, String> {
        let mine = |list: &[String], flag: &str| -> Result<Vec<String>, String> {
            let mut out = vec![];
            for item in list {
                let (l, v) = item.split_once('=').ok_or_else(|| format!("{flag} `{item}` is not LABEL=VALUE"))?;
                if l == label {
                    out.push(v.to_string());
                }
            }
            Ok(out)
        };
        let dir = match mine(dirs, "--restore-dir")?.pop() {
            Some(d) => expand_home(&d),
            None => expand_home(&std::env::var("LEAN_BENCH_STOCK_CACHE").unwrap_or_else(|_| "~/.cache/mathlib".into())),
        };
        let command = match mine(commands, "--restore-command")?.pop() {
            Some(c) => c.split_whitespace().map(str::to_string).collect(),
            None => ["lake", "exe", "cache", "get"].map(str::to_string).to_vec(),
        };
        let given = mine(envs, "--restore-env")?;
        let env = if given.is_empty() && command == ["lake", "exe", "cache", "get"] {
            vec![("MATHLIB_CACHE_GET_URL".to_string(), "{url}".to_string())]
        } else {
            given
                .iter()
                .map(|kv| {
                    kv.split_once('=')
                        .map(|(k, v)| (k.to_string(), v.to_string()))
                        .ok_or_else(|| format!("--restore-env {label}={kv}: not K=V"))
                })
                .collect::<Result<_, _>>()?
        };
        Ok(RestoreSpec { dir, command, env })
    }
}

/// A token bucket shared by every connection: `rate` bytes per second.
struct Bucket {
    rate: f64,
    state: Mutex<(Instant, f64)>,
}

impl Bucket {
    /// Waits until `n` bytes may be sent.
    fn take(&self, n: usize) {
        let wait = {
            let mut s = self.state.lock().unwrap();
            let now = Instant::now();
            // refill, holding at most a quarter second of burst
            s.1 = (s.1 + now.duration_since(s.0).as_secs_f64() * self.rate).min(self.rate / 4.0);
            s.0 = now;
            s.1 -= n as f64;
            if s.1 < 0.0 { Duration::from_secs_f64(-s.1 / self.rate) } else { Duration::ZERO }
        };
        if !wait.is_zero() {
            std::thread::sleep(wait);
        }
    }
}

/// The loopback server: a path names a file of the served directory, by its path under it or, as
/// Mathlib's cache tool asks (`<url>/<hash>.ltar`), by its last component alone.
struct Server {
    dir: PathBuf,
    bucket: Bucket,
    rtt: Duration,
    requests: AtomicU64,
    bytes: AtomicU64,
    misses: Mutex<Vec<String>>,
}

impl Server {
    fn resolve(&self, path: &str) -> Option<PathBuf> {
        let rest = path.split('?').next().unwrap_or("").trim_start_matches('/');
        if rest.is_empty() || rest.split('/').any(|c| c == ".." || c.is_empty()) {
            return None;
        }
        let f = self.dir.join(rest);
        if f.is_file() {
            return Some(f);
        }
        let f = self.dir.join(rest.rsplit('/').next()?);
        f.is_file().then_some(f)
    }

    fn handle(&self, stream: TcpStream) {
        let _ = stream.set_nodelay(true);
        let mut reader = BufReader::new(match stream.try_clone() {
            Ok(s) => s,
            Err(_) => return,
        });
        let mut out = stream;
        loop {
            let mut line = String::new();
            match reader.read_line(&mut line) {
                Ok(0) | Err(_) => return,
                Ok(_) => {}
            }
            let mut parts = line.split_whitespace();
            let (method, path) = (parts.next().unwrap_or("").to_string(), parts.next().unwrap_or("").to_string());
            let mut close = false;
            loop {
                let mut h = String::new();
                match reader.read_line(&mut h) {
                    Ok(0) | Err(_) => return,
                    Ok(_) => {}
                }
                let t = h.trim();
                if t.is_empty() {
                    break;
                }
                if t.to_ascii_lowercase().starts_with("connection:") && t.to_ascii_lowercase().contains("close") {
                    close = true;
                }
            }
            self.requests.fetch_add(1, Ordering::Relaxed);
            std::thread::sleep(self.rtt);
            let file = self.resolve(&path);
            let Some(file) = file.filter(|_| method == "GET" || method == "HEAD") else {
                let mut m = self.misses.lock().unwrap();
                if m.len() < 20 {
                    m.push(format!("{method} {path}"));
                }
                let _ = out.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
                if close {
                    return;
                }
                continue;
            };
            let len = std::fs::metadata(&file).map(|m| m.len()).unwrap_or(0);
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {len}\r\nContent-Type: application/octet-stream\r\n{}\r\n",
                if close { "Connection: close\r\n" } else { "" }
            );
            if out.write_all(head.as_bytes()).is_err() {
                return;
            }
            if method == "GET" {
                let Ok(mut f) = std::fs::File::open(&file) else { return };
                let mut buf = vec![0u8; 64 * 1024];
                loop {
                    let n = match f.read(&mut buf) {
                        Ok(0) => break,
                        Ok(n) => n,
                        Err(_) => return,
                    };
                    self.bucket.take(n);
                    if out.write_all(&buf[..n]).is_err() {
                        return;
                    }
                    self.bytes.fetch_add(n as u64, Ordering::Relaxed);
                }
            }
            if close {
                return;
            }
        }
    }
}

/// Copies `src` to `dst` with `cp -a --reflink=auto` (a copy on write where the file system has
/// it, so the package sources cost no time or space).
fn copy_dir(src: &Path, dst: &Path) -> Result<(), String> {
    if let Some(parent) = dst.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    let st = Command::new("cp")
        .args(["-a", "--reflink=auto"])
        .arg(src)
        .arg(dst)
        .status()
        .map_err(|e| format!("cp: {e}"))?;
    if !st.success() {
        return Err(format!("cp -a {} {} failed", src.display(), dst.display()));
    }
    Ok(())
}

fn expand_home(p: &str) -> PathBuf {
    match (p.strip_prefix("~/"), std::env::var_os("HOME")) {
        (Some(rest), Some(h)) => PathBuf::from(h).join(rest),
        _ => PathBuf::from(p),
    }
}

/// Runs a `cache-restore` benchmark; see the module documentation.
#[allow(clippy::too_many_arguments)]
pub fn run_cache_restore(
    tc: &Toolchain,
    spec: &RestoreSpec,
    template: &Path,
    mathlib_project: &Path,
    scratch: &Path,
    b: &Bench,
    timeout_s: u64,
    log: &Path,
    toolchain_env_fn: impl Fn(&mut Command, &Toolchain),
) -> Result<Sample, String> {
    // `LEAN_BENCH_RESTORE_LIVE=1`: fetch from the published servers instead, as a user does (no
    // `--restore-env` and no loopback server: over the real network, not throttled, so not the
    // same for every toolchain).
    let live = std::env::var("LEAN_BENCH_RESTORE_LIVE").is_ok_and(|v| v == "1");
    if !live && !spec.dir.is_dir() {
        return Err(format!("{}: no cache to serve (LEAN_BENCH_STOCK_CACHE or --restore-dir)", spec.dir.display()));
    }
    // Untimed: the project, with the package sources and no build outputs.
    let _ = crate::fsutil::remove_tree(scratch);
    let project = scratch.join("project");
    copy_dir(template, &project)?;
    let packages = mathlib_project.join(".lake").join("packages");
    let rd = std::fs::read_dir(&packages).map_err(|e| format!("{}: {e}", packages.display()))?;
    for e in rd.flatten() {
        let dst = project.join(".lake").join("packages").join(e.file_name());
        copy_dir(&e.path(), &dst)?;
        let _ = crate::fsutil::remove_tree(&dst.join(".lake"));
    }
    if let Ok(m) = std::fs::read(mathlib_project.join("lake-manifest.json")) {
        // the package pins of the prepared project (the same Mathlib tag as the template's)
        let _ = std::fs::write(project.join("lake-manifest.json"), m);
    }
    let cache_home = scratch.join("cache");
    std::fs::create_dir_all(&cache_home).map_err(|e| format!("{}: {e}", cache_home.display()))?;

    let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| format!("bind: {e}"))?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let server = Arc::new(Server {
        dir: spec.dir.clone(),
        bucket: Bucket { rate: b.throttle_mbps as f64 * 1e6 / 8.0, state: Mutex::new((Instant::now(), 0.0)) },
        rtt: Duration::from_millis(b.rtt_ms),
        requests: AtomicU64::new(0),
        bytes: AtomicU64::new(0),
        misses: Mutex::new(vec![]),
    });
    let stop = Arc::new(AtomicBool::new(false));
    let acceptor = {
        let (server, stop) = (server.clone(), stop.clone());
        std::thread::spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((s, _)) => {
                        let _ = s.set_nonblocking(false);
                        let server = server.clone();
                        std::thread::spawn(move || server.handle(s));
                    }
                    Err(_) => std::thread::sleep(Duration::from_millis(2)),
                }
            }
        })
    };
    let url = format!("http://127.0.0.1:{port}");
    let envs: Vec<(String, String)> =
        if live { vec![] } else { spec.env.iter().map(|(k, v)| (k.clone(), v.replace("{url}", &url))).collect() };
    // A word naming a tool of the toolchain (`lake`) runs that tool.
    let run = |words: &[String], step_log: &Path| -> Result<Sample, String> {
        let tool = tc.bin(&words[0]);
        let mut cmd = Command::new(if tool.is_file() { tool } else { PathBuf::from(&words[0]) });
        cmd.args(&words[1..]).current_dir(&project);
        toolchain_env_fn(&mut cmd, tc);
        cmd.env("XDG_CACHE_HOME", &cache_home).env("MATHLIB_CACHE_DIR", cache_home.join("mathlib"));
        for (k, v) in &envs {
            cmd.env(k, v);
        }
        let s = measure::run(&mut cmd, Duration::from_secs(timeout_s), step_log)?;
        match s.exit {
            Exit::Code(0) => Ok(s),
            e => Err(format!("{}: {e}; log {}:\n{}", words.join(" "), step_log.display(), measure::tail(step_log, 30))),
        }
    };
    // A toolchain that does not use the cache would build Mathlib from source (hours) on a shared
    // machine: the step is stopped when under 1 MiB was served after `FETCH_DEADLINE`, or as soon as
    // the build log shows a dependency module being built (only the project's own modules are).
    const FETCH_DEADLINE: Duration = Duration::from_secs(240);
    let gave_up: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
    let watchdog = {
        let (server, stop, gave_up, build_log) = (server.clone(), stop.clone(), gave_up.clone(), log.to_path_buf());
        std::thread::spawn(move || {
            let start = Instant::now();
            let mut offset = 0u64;
            let mut partial = String::new();
            while !stop.load(Ordering::Relaxed) {
                let mut why = None;
                if !live && start.elapsed() > FETCH_DEADLINE && server.bytes.load(Ordering::Relaxed) < (1 << 20) {
                    why = Some(format!(
                        "under 1 MiB was fetched from the loopback server in {} s: the toolchain would build Mathlib from source",
                        FETCH_DEADLINE.as_secs()
                    ));
                }
                if let Some(m) = new_dependency_build(&build_log, &mut offset, &mut partial) {
                    why = Some(format!("the cache was not used: the build started building dependency module {m}"));
                }
                if let Some(why) = why {
                    let pgid = measure::current_child_pgid();
                    if pgid > 0 {
                        *gave_up.lock().unwrap() = Some(why);
                        // SAFETY: plain syscall on the process group of the step being measured.
                        unsafe {
                            libc::kill(-pgid, libc::SIGKILL);
                        }
                    }
                    return;
                }
                std::thread::sleep(Duration::from_millis(200));
            }
        })
    };
    let result = (|| -> Result<Sample, String> {
        let build = ["lake".to_string(), "build".to_string()];
        if spec.command.is_empty() {
            return run(&build, log);
        }
        let mut total = run(&spec.command, &log.with_extension("cache-get.log"))?;
        let s = run(&build, log)?;
        total.wall_s += s.wall_s;
        total.user_s += s.user_s;
        total.sys_s += s.sys_s;
        total.max_rss_kb = total.max_rss_kb.max(s.max_rss_kb);
        total.major_faults += s.major_faults;
        total.max_peaks(&s);
        total.steps_s = vec![total.wall_s - s.wall_s, s.wall_s];
        Ok(total)
    })();
    stop.store(true, Ordering::Relaxed);
    let _ = acceptor.join();
    let _ = watchdog.join();
    if let Some(why) = gave_up.lock().unwrap().take() {
        return Err(format!("{why}; stopped"));
    }
    let note = if live {
        "\nlean-bench cache-restore: fetched from the published servers, not throttled\n".to_string()
    } else { format!(
        "\nlean-bench cache-restore: {} requests, {} MiB served over {url} ({} Mbit/s, {} ms per request){}\n",
        server.requests.load(Ordering::Relaxed),
        server.bytes.load(Ordering::Relaxed) >> 20,
        b.throttle_mbps,
        b.rtt_ms,
        {
            let m = server.misses.lock().unwrap();
            if m.is_empty() { String::new() } else { format!("; not found: {}", m.join(", ")) }
        }
    ) };
    if let Ok(mut f) = std::fs::OpenOptions::new().append(true).open(log) {
        let _ = f.write_all(note.as_bytes());
    }
    // The restored project holds all of Mathlib's build (gigabytes): only the logs are kept.
    let _ = crate::fsutil::remove_tree(scratch);
    let s = result?;
    if !live && server.bytes.load(Ordering::Relaxed) == 0 {
        return Err(format!("nothing was downloaded from the loopback server{}", note.trim_end()));
    }
    Ok(s)
}

/// Reads what `log` gained since `offset` and returns the first module a `lake build` line
/// reports building that is not the project's own (`Consumer…`): `✔ [12/345] Built Mathlib.X`.
fn new_dependency_build(log: &Path, offset: &mut u64, partial: &mut String) -> Option<String> {
    use std::io::{Seek, SeekFrom};
    let mut f = std::fs::File::open(log).ok()?;
    let len = f.metadata().ok()?.len();
    if len < *offset {
        // a new step's log replaced the file
        *offset = 0;
        partial.clear();
    }
    if len == *offset {
        return None;
    }
    f.seek(SeekFrom::Start(*offset)).ok()?;
    let mut buf = Vec::new();
    f.take(len - *offset).read_to_end(&mut buf).ok()?;
    *offset = len;
    partial.push_str(&String::from_utf8_lossy(&buf));
    let complete = match partial.rfind('\n') {
        Some(i) => {
            let rest = partial.split_off(i + 1);
            std::mem::replace(partial, rest)
        }
        None => return None,
    };
    for line in complete.lines() {
        if let Some((_, after)) = line.split_once("] Built ") {
            let module = after.split_whitespace().next().unwrap_or("");
            if !module.is_empty() && !module.starts_with("Consumer") {
                return Some(module.to_string());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A dependency module in a `lake build` log is found; the project's own modules are not.
    #[test]
    fn dependency_builds_are_found_in_the_log() {
        let dir = std::env::temp_dir().join(format!("lean-bench-restore-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("build.log");
        std::fs::write(&log, "✔ [18250/18252] Built Consumer (6.0s)\n⚠ [18251/18252] Ran Consumer:irArts\n").unwrap();
        let (mut off, mut partial) = (0, String::new());
        assert_eq!(new_dependency_build(&log, &mut off, &mut partial), None);
        let mut f = std::fs::OpenOptions::new().append(true).open(&log).unwrap();
        f.write_all(b"\xe2\x9c\x94 [5/173] Built Batteries.Classes.SatisfiesM (269ms)\n").unwrap();
        assert_eq!(new_dependency_build(&log, &mut off, &mut partial), Some("Batteries.Classes.SatisfiesM".into()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Mathlib's cache tool by default; a toolchain's own fetch, served directory and environment
    /// by its label.
    #[test]
    fn restore_specs_follow_the_labels() {
        let d = RestoreSpec::for_label("a", &[], &[], &[]).unwrap();
        assert_eq!(d.command, ["lake", "exe", "cache", "get"]);
        assert_eq!(d.env, vec![("MATHLIB_CACHE_GET_URL".to_string(), "{url}".to_string())]);
        let dirs = vec!["b=/srv/cache".to_string()];
        let commands = vec!["b=".to_string()];
        let envs = vec!["b=CACHE_URL={url}/channel".to_string(), "a=IGNORED=1".to_string()];
        let b = RestoreSpec::for_label("b", &dirs, &commands, &envs).unwrap();
        assert_eq!(b.dir, PathBuf::from("/srv/cache"));
        assert!(b.command.is_empty());
        assert_eq!(b.env, vec![("CACHE_URL".to_string(), "{url}/channel".to_string())]);
        assert!(RestoreSpec::for_label("b", &[], &[], &["b=novalue".to_string()]).is_err());
        let server = Server {
            dir: std::env::temp_dir(),
            bucket: Bucket { rate: 1.0, state: Mutex::new((Instant::now(), 0.0)) },
            rtt: Duration::ZERO,
            requests: AtomicU64::new(0),
            bytes: AtomicU64::new(0),
            misses: Mutex::new(vec![]),
        };
        assert_eq!(server.resolve("/../etc/passwd"), None);
        assert_eq!(server.resolve("/"), None);
    }
}
