//! Interactive, incremental and proof-search benchmark runners:
//!
//! * `lsp-edit`: persistent `lean --server` session with `textDocument/didChange` mid-proof edits
//!   and `$/lean/plainGoal` queries.
//! * `cli-edit`: repeated CLI `lean <file>` invocations across mid-proof edits (tests cold startup
//!   vs resident CLI daemons).
//! * `lake-inc`: warm `lake build` no-op plus incremental leaf-module rebuilds (early cutoff).
//! * `proof-search`: Draft-Sketch-Prove portfolio probes and multi-step backtracking tactic trees
//!   over `lean --server` (or `$/slean/snapshotBranch` when advertised by the server).

use crate::manifest::{Bench, EditStep, SearchProbe};
use crate::measure::{self, Exit, Sample};
use crate::toolchain::Toolchain;
use serde_json::{json, Value};
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

/// Sum of `VmHWM` (fallback `VmRSS`) in KiB across all processes belonging to process group `pgid`.
fn pgroup_rss_kb(pgid: i32) -> u64 {
    let Ok(proc_dir) = std::fs::read_dir("/proc") else {
        return 0;
    };
    let mut total_kb: u64 = 0;
    for entry in proc_dir.flatten() {
        let name = entry.file_name();
        let Some(s) = name.to_str() else { continue };
        if !s.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let stat_path = entry.path().join("stat");
        let Ok(stat) = std::fs::read_to_string(&stat_path) else {
            continue;
        };
        let Some(rparen) = stat.rfind(')') else {
            continue;
        };
        let fields: Vec<&str> = stat[rparen + 2..].split_whitespace().collect();
        // fields[0]=state, [1]=ppid, [2]=pgrp
        let pgrp: i32 = fields.get(2).and_then(|v| v.parse().ok()).unwrap_or(-1);
        if pgrp != pgid {
            continue;
        }
        let Ok(status) = std::fs::read_to_string(entry.path().join("status")) else {
            continue;
        };
        let mut hwm: Option<u64> = None;
        let mut rss: Option<u64> = None;
        for line in status.lines() {
            if let Some(rest) = line.strip_prefix("VmHWM:") {
                hwm = rest.split_whitespace().next().and_then(|v| v.parse().ok());
            } else if let Some(rest) = line.strip_prefix("VmRSS:") {
                rss = rest.split_whitespace().next().and_then(|v| v.parse().ok());
            }
        }
        total_kb += hwm.or(rss).unwrap_or(0);
    }
    total_kb
}

/// Apply one `find -> replace` edit to `text`.
fn apply_edit(text: &str, find: &str, replace: &str, label: &str) -> Result<String, String> {
    if !text.contains(find) {
        return Err(format!("{label}: marker {find:?} not found in document"));
    }
    Ok(text.replacen(find, replace, 1))
}

fn tv(t: libc::timeval) -> f64 {
    t.tv_sec as f64 + t.tv_usec as f64 / 1e6
}

struct LspClient {
    child: Child,
    pid: libc::pid_t,
    stdin: ChildStdin,
    rx: Receiver<Value>,
    next_id: i64,
    latest_diags: Vec<Value>,
    has_snapshot_rpc: bool,
}

impl LspClient {
    fn start(
        tc: &Toolchain,
        cwd: &Path,
        lean_path: Option<&str>,
        lean_args: &[String],
        bench_args: &[String],
        log: &Path,
        toolchain_env_fn: impl Fn(&mut Command, &Toolchain),
    ) -> Result<Self, String> {
        let err_file = File::create(log).map_err(|e| format!("{}: {e}", log.display()))?;
        let mut cmd = Command::new(tc.bin("lean"));
        cmd.arg("--server")
            .args(lean_args)
            .args(bench_args)
            .current_dir(cwd)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(err_file)
            .process_group(0);
        toolchain_env_fn(&mut cmd, tc);
        if let Some(lp) = lean_path {
            cmd.env("LEAN_PATH", lp);
        }
        let mut child = cmd
            .spawn()
            .map_err(|e| format!("cannot start lean --server: {e}"))?;
        let pid = child.id() as libc::pid_t;
        let stdin = child.stdin.take().ok_or("no stdin on lean --server")?;
        let stdout = child.stdout.take().ok_or("no stdout on lean --server")?;
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let mut reader = BufReader::new(stdout);
            loop {
                let mut content_len: Option<usize> = None;
                let mut line = String::new();
                loop {
                    line.clear();
                    match reader.read_line(&mut line) {
                        Ok(0) | Err(_) => return,
                        Ok(_) => {}
                    }
                    let trimmed = line.trim();
                    if trimmed.is_empty() {
                        break;
                    }
                    if let Some(v) = trimmed
                        .strip_prefix("Content-Length:")
                        .or_else(|| trimmed.strip_prefix("content-length:"))
                    {
                        content_len = v.trim().parse().ok();
                    }
                }
                let Some(len) = content_len else { continue };
                let mut buf = vec![0u8; len];
                if reader.read_exact(&mut buf).is_err() {
                    return;
                }
                if let Ok(val) = serde_json::from_slice::<Value>(&buf) {
                    if tx.send(val).is_err() {
                        return;
                    }
                }
            }
        });
        Ok(Self {
            child,
            pid,
            stdin,
            rx,
            next_id: 1,
            latest_diags: vec![],
            has_snapshot_rpc: false,
        })
    }

    fn send(&mut self, msg: &Value) -> Result<(), String> {
        let body = serde_json::to_string(msg).map_err(|e| e.to_string())?;
        let header = format!("Content-Length: {}\r\n\r\n", body.len());
        self.stdin
            .write_all(header.as_bytes())
            .and_then(|_| self.stdin.write_all(body.as_bytes()))
            .and_then(|_| self.stdin.flush())
            .map_err(|e| format!("LSP write failed: {e}"))
    }

    fn request(&mut self, method: &str, params: Value, deadline: Instant) -> Result<Value, String> {
        let id = self.next_id;
        self.next_id += 1;
        self.send(&json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
            "params": params,
        }))?;
        loop {
            let rem = deadline
                .checked_duration_since(Instant::now())
                .ok_or_else(|| format!("LSP request {method} timed out"))?;
            let msg = self
                .rx
                .recv_timeout(rem)
                .map_err(|_| format!("LSP request {method} timed out or closed"))?;
            self.observe_notification(&msg);
            if msg.get("id").and_then(|v| v.as_i64()) == Some(id) {
                if let Some(err) = msg.get("error") {
                    return Err(format!("LSP {method} error: {err}"));
                }
                return Ok(msg.get("result").cloned().unwrap_or(Value::Null));
            }
        }
    }

    fn notify(&mut self, method: &str, params: Value) -> Result<(), String> {
        self.send(&json!({
            "jsonrpc": "2.0",
            "method": method,
            "params": params,
        }))
    }

    fn observe_notification(&mut self, msg: &Value) {
        if msg.get("method").and_then(|m| m.as_str()) == Some("textDocument/publishDiagnostics") {
            if let Some(arr) = msg
                .get("params")
                .and_then(|p| p.get("diagnostics"))
                .and_then(|d| d.as_array())
            {
                self.latest_diags = arr.clone();
            }
        }
    }

    fn initialize(&mut self, root_uri: &str, deadline: Instant) -> Result<(), String> {
        let res = self.request(
            "initialize",
            json!({
                "processId": std::process::id(),
                "rootUri": root_uri,
                "capabilities": {},
            }),
            deadline,
        )?;
        self.has_snapshot_rpc = res
            .get("capabilities")
            .and_then(|c| c.get("experimental"))
            .and_then(|e| e.get("sleanSnapshotRpc"))
            .and_then(|b| b.as_bool())
            .unwrap_or(false);
        self.notify("initialized", json!({}))
    }

    /// Wait until `$/lean/fileProgress` reports `processing: []` for `uri` at `version`.
    fn wait_file_done(&mut self, uri: &str, version: i64, deadline: Instant) -> Result<(), String> {
        // Also use `textDocument/waitForDiagnostics` if supported, or listen to fileProgress.
        // Lean 4's server always supports `textDocument/waitForDiagnostics`!
        let _ = self.request(
            "textDocument/waitForDiagnostics",
            json!({
                "uri": uri,
                "version": version,
            }),
            deadline,
        )?;
        // Drain any immediately buffered diagnostics notifications.
        while let Ok(msg) = self.rx.try_recv() {
            self.observe_notification(&msg);
        }
        Ok(())
    }

    fn plain_goal(&mut self, uri: &str, line: u32, col: u32, deadline: Instant) -> Result<Value, String> {
        self.request(
            "$/lean/plainGoal",
            json!({
                "textDocument": { "uri": uri },
                "position": { "line": line, "character": col },
            }),
            deadline,
        )
    }

    fn error_count(&self) -> usize {
        self.latest_diags
            .iter()
            .filter(|d| d.get("severity").and_then(|s| s.as_i64()) == Some(1))
            .count()
    }

    fn has_sorry_warning(&self) -> bool {
        self.latest_diags.iter().any(|d| {
            d.get("message")
                .and_then(|m| m.as_str())
                .is_some_and(|s| s.contains("declaration uses 'sorry'") || s.contains("declaration uses `sorry`"))
        })
    }

    fn first_error_msg(&self) -> Option<String> {
        self.latest_diags
            .iter()
            .find(|d| d.get("severity").and_then(|s| s.as_i64()) == Some(1))
            .and_then(|d| d.get("message"))
            .and_then(|m| m.as_str())
            .map(|s| s.lines().next().unwrap_or("").to_string())
    }

    fn shutdown_and_reap(mut self, wall_s: f64, peak_rss_kb: u64) -> Sample {
        let deadline = Instant::now() + Duration::from_secs(5);
        let _ = self.request("shutdown", Value::Null, deadline);
        let _ = self.notify("exit", Value::Null);
        drop(self.stdin);
        let wait_start = Instant::now();
        let mut status: libc::c_int = 0;
        // SAFETY: zeroed rusage POD.
        let mut ru: libc::rusage = unsafe { std::mem::zeroed() };
        loop {
            // SAFETY: non-blocking wait4 on our child.
            let r = unsafe { libc::wait4(self.pid, &mut status, libc::WNOHANG, &mut ru) };
            if r == self.pid {
                break;
            }
            if wait_start.elapsed() > Duration::from_secs(3) {
                // SAFETY: kill child process group after timeout.
                unsafe {
                    libc::kill(-self.pid, libc::SIGKILL);
                    libc::wait4(self.pid, &mut status, 0, &mut ru);
                }
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        // SAFETY: ensure no stray FileWorker survives in the group.
        unsafe {
            libc::kill(-self.pid, libc::SIGKILL);
        }
        drop(self.child);
        Sample {
            wall_s,
            user_s: tv(ru.ru_utime),
            sys_s: tv(ru.ru_stime),
            max_rss_kb: peak_rss_kb.max(ru.ru_maxrss as u64),
            major_faults: ru.ru_majflt as u64,
            exit: Exit::Code(0),
        }
    }
}

/// Run an `lsp-edit` benchmark: open file untimed, then time all `edits` via LSP `didChange` +
/// `waitForDiagnostics` + optional `$/lean/plainGoal`.
pub fn run_lsp_edit(
    tc: &Toolchain,
    file: &Path,
    cwd: &Path,
    lean_path: Option<&str>,
    lean_args: &[String],
    b: &Bench,
    timeout_s: u64,
    log: &Path,
    toolchain_env_fn: impl Fn(&mut Command, &Toolchain),
) -> Result<Sample, String> {
    let deadline = Instant::now() + Duration::from_secs(timeout_s);
    let mut text = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let abs_file = file.canonicalize().map_err(|e| format!("{}: {e}", file.display()))?;
    let abs_cwd = cwd.canonicalize().map_err(|e| format!("{}: {e}", cwd.display()))?;
    let root_uri = format!("file://{}", abs_cwd.display());
    let doc_uri = format!("file://{}", abs_file.display());

    let mut lsp = LspClient::start(tc, cwd, lean_path, lean_args, &b.args, log, toolchain_env_fn)?;
    let pid = lsp.pid;
    let res = (|| -> Result<(f64, u64), String> {
        lsp.initialize(&root_uri, deadline)?;
        let mut version: i64 = 1;
        lsp.notify(
            "textDocument/didOpen",
            json!({
                "textDocument": {
                    "uri": doc_uri,
                    "languageId": "lean4",
                    "version": version,
                    "text": text,
                }
            }),
        )?;
        // Untimed warmup: elaborate the initial file.
        lsp.wait_file_done(&doc_uri, version, deadline)?;
        if lsp.error_count() > 0 {
            return Err(format!(
                "initial file has {} error(s): {}",
                lsp.error_count(),
                lsp.first_error_msg().unwrap_or_default()
            ));
        }

        let mut peak_rss = pgroup_rss_kb(pid);
        let start = Instant::now();
        for (idx, edit) in b.edits.iter().enumerate() {
            text = apply_edit(&text, &edit.find, &edit.replace, &format!("edit {}", idx + 1))?;
            version += 1;
            lsp.latest_diags.clear();
            lsp.notify(
                "textDocument/didChange",
                json!({
                    "textDocument": { "uri": doc_uri, "version": version },
                    "contentChanges": [{ "text": text }],
                }),
            )?;
            lsp.wait_file_done(&doc_uri, version, deadline)?;
            if let (Some(line), Some(col)) = (edit.goal_line, edit.goal_col) {
                let _ = lsp.plain_goal(&doc_uri, line, col, deadline)?;
            }
            peak_rss = peak_rss.max(pgroup_rss_kb(pid));
            if lsp.error_count() > 0 {
                return Err(format!(
                    "edit {} produced {} error(s): {}",
                    idx + 1,
                    lsp.error_count(),
                    lsp.first_error_msg().unwrap_or_default()
                ));
            }
        }
        let wall_s = start.elapsed().as_secs_f64();
        if lsp.has_sorry_warning() {
            return Err("final document uses sorry".into());
        }
        Ok((wall_s, peak_rss))
    })();

    match res {
        Ok((wall_s, peak_rss)) => Ok(lsp.shutdown_and_reap(wall_s, peak_rss)),
        Err(e) => {
            let _ = lsp.shutdown_and_reap(0.0, 0);
            Err(e)
        }
    }
}

/// Run a `cli-edit` benchmark: copy file to a scratch workspace, run untimed warmup `lean <file>`,
/// then apply each edit and time `lean <file>` on every step.
pub fn run_cli_edit(
    tc: &Toolchain,
    file: &Path,
    scratch_dir: &Path,
    cwd: &Path,
    lean_path: Option<&str>,
    lean_args: &[String],
    b: &Bench,
    timeout_s: u64,
    log: &Path,
    toolchain_env_fn: impl Fn(&mut Command, &Toolchain),
) -> Result<Sample, String> {
    std::fs::create_dir_all(scratch_dir).map_err(|e| format!("{}: {e}", scratch_dir.display()))?;
    let work_file = scratch_dir.join(file.file_name().unwrap_or_default());
    let mut text = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    std::fs::write(&work_file, &text).map_err(|e| format!("{}: {e}", work_file.display()))?;

    let run_one = |step_log: &Path| -> Result<Sample, String> {
        let mut cmd = Command::new(tc.bin("lean"));
        cmd.args(lean_args)
            .args(&b.args)
            .arg(&work_file)
            .current_dir(cwd);
        toolchain_env_fn(&mut cmd, tc);
        if let Some(lp) = lean_path {
            cmd.env("LEAN_PATH", lp);
        }
        measure::run(&mut cmd, Duration::from_secs(timeout_s), step_log)
    };

    // Untimed initial check (warms OS page cache and any resident daemon).
    let warm_log = scratch_dir.join("warmup.log");
    let ws = run_one(&warm_log)?;
    if ws.exit != Exit::Code(0) {
        return Err(format!(
            "warmup failed ({}): {}",
            ws.exit,
            measure::tail(&warm_log, 20)
        ));
    }

    let mut total = Sample {
        wall_s: 0.0,
        user_s: 0.0,
        sys_s: 0.0,
        max_rss_kb: 0,
        major_faults: 0,
        exit: Exit::Code(0),
    };
    for (idx, edit) in b.edits.iter().enumerate() {
        text = apply_edit(&text, &edit.find, &edit.replace, &format!("edit {}", idx + 1))?;
        std::fs::write(&work_file, &text).map_err(|e| format!("{}: {e}", work_file.display()))?;
        let s = run_one(log)?;
        if s.exit != Exit::Code(0) {
            return Err(format!(
                "edit {} failed ({}): {}",
                idx + 1,
                s.exit,
                measure::tail(log, 20)
            ));
        }
        total.wall_s += s.wall_s;
        total.user_s += s.user_s;
        total.sys_s += s.sys_s;
        total.max_rss_kb = total.max_rss_kb.max(s.max_rss_kb);
        total.major_faults += s.major_faults;
    }
    let out = std::fs::read_to_string(log).unwrap_or_default();
    if out.contains("declaration uses 'sorry'") || out.contains("declaration uses `sorry`") {
        return Err("final edit uses sorry".into());
    }
    Ok(total)
}

/// Run a `lake-inc` benchmark: untimed initial `lake build`, then timed no-op `lake build`
/// followed by each configured incremental edit + `lake build`.
pub fn run_lake_inc(
    tc: &Toolchain,
    project_dir: &Path,
    b: &Bench,
    timeout_s: u64,
    log: &Path,
    toolchain_env_fn: impl Fn(&mut Command, &Toolchain),
) -> Result<Sample, String> {
    let run_lake = |step_log: &Path| -> Result<Sample, String> {
        let mut cmd = Command::new(tc.bin("lake"));
        cmd.arg("build").args(&b.args).current_dir(project_dir);
        toolchain_env_fn(&mut cmd, tc);
        measure::run(&mut cmd, Duration::from_secs(timeout_s), step_log)
    };

    // Untimed cold build.
    let setup_log = project_dir.join(".lean-bench-setup.log");
    let init = run_lake(&setup_log)?;
    if init.exit != Exit::Code(0) {
        return Err(format!(
            "initial lake build failed ({}): {}",
            init.exit,
            measure::tail(&setup_log, 30)
        ));
    }

    // Step 1: timed no-op rebuild.
    let mut total = run_lake(log)?;
    if total.exit != Exit::Code(0) {
        return Err(format!(
            "no-op lake build failed ({}): {}",
            total.exit,
            measure::tail(log, 20)
        ));
    }

    // Step 2+: apply incremental edits to `edit_file` and time rebuilds.
    if !b.edits.is_empty() {
        let rel = b
            .edit_file
            .as_deref()
            .ok_or_else(|| format!("{}: `edits` needs `edit_file`", b.name))?;
        let target = project_dir.join(rel);
        let mut text =
            std::fs::read_to_string(&target).map_err(|e| format!("{}: {e}", target.display()))?;
        for (idx, edit) in b.edits.iter().enumerate() {
            text = apply_edit(&text, &edit.find, &edit.replace, &format!("edit {}", idx + 1))?;
            std::fs::write(&target, &text).map_err(|e| format!("{}: {e}", target.display()))?;
            let s = run_lake(log)?;
            if s.exit != Exit::Code(0) {
                return Err(format!(
                    "incremental edit {} failed ({}): {}",
                    idx + 1,
                    s.exit,
                    measure::tail(log, 20)
                ));
            }
            total.wall_s += s.wall_s;
            total.user_s += s.user_s;
            total.sys_s += s.sys_s;
            total.max_rss_kb = total.max_rss_kb.max(s.max_rss_kb);
            total.major_faults += s.major_faults;
        }
    }
    Ok(total)
}

/// Run a `proof-search` benchmark (DSP portfolio or backtracking tactic tree) over `lean --server`.
/// Uses `$/slean/snapshotCapture` + `$/slean/snapshotBranch` for runs of wrong probes when the server
/// advertises them, and standard LSP `didChange` + `waitForDiagnostics` otherwise (stock Lean).
pub fn run_proof_search(
    tc: &Toolchain,
    file: &Path,
    cwd: &Path,
    lean_path: Option<&str>,
    lean_args: &[String],
    b: &Bench,
    timeout_s: u64,
    log: &Path,
    toolchain_env_fn: impl Fn(&mut Command, &Toolchain),
) -> Result<Sample, String> {
    let deadline = Instant::now() + Duration::from_secs(timeout_s);
    let mut base_text =
        std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let abs_file = file.canonicalize().map_err(|e| format!("{}: {e}", file.display()))?;
    let abs_cwd = cwd.canonicalize().map_err(|e| format!("{}: {e}", cwd.display()))?;
    let root_uri = format!("file://{}", abs_cwd.display());
    let doc_uri = format!("file://{}", abs_file.display());

    let mut lsp = LspClient::start(tc, cwd, lean_path, lean_args, &b.args, log, toolchain_env_fn)?;
    let pid = lsp.pid;
    let res = (|| -> Result<(f64, u64), String> {
        lsp.initialize(&root_uri, deadline)?;
        let mut version: i64 = 1;
        lsp.notify(
            "textDocument/didOpen",
            json!({
                "textDocument": {
                    "uri": doc_uri,
                    "languageId": "lean4",
                    "version": version,
                    "text": base_text,
                }
            }),
        )?;
        // Untimed warmup: elaborate the proof sketch containing `sorry` holes.
        lsp.wait_file_done(&doc_uri, version, deadline)?;
        if lsp.error_count() > 0 {
            return Err(format!(
                "initial proof sketch has {} error(s): {}",
                lsp.error_count(),
                lsp.first_error_msg().unwrap_or_default()
            ));
        }

        let mut peak_rss = pgroup_rss_kb(pid);
        // The snapshot path (`$/slean/snapshotCapture` + `$/slean/snapshotBranch`) when the
        // server advertises it and `LEAN_BENCH_NO_SNAPSHOT_RPC` is unset: each run of
        // consecutive non-`keep` probes on one hole is one capture and one parallel branch
        // request instead of an edit per candidate; `keep` probes still edit the document.
        let use_snapshots =
            lsp.has_snapshot_rpc && std::env::var_os("LEAN_BENCH_NO_SNAPSHOT_RPC").is_none();
        let start = Instant::now();
        let mut idx = 0;
        while idx < b.probes.len() {
            let probe = &b.probes[idx];
            if use_snapshots && !probe.keep {
                // The run of non-`keep` probes on this hole.
                let mut end = idx;
                while end < b.probes.len()
                    && !b.probes[end].keep
                    && b.probes[end].find == probe.find
                {
                    end += 1;
                }
                snapshot_probes(&mut lsp, &doc_uri, &base_text, &b.probes[idx..end], idx, deadline)?;
                peak_rss = peak_rss.max(pgroup_rss_kb(pid));
                idx = end;
                continue;
            }
            let trial_text = apply_edit(
                &base_text,
                &probe.find,
                &probe.replace,
                &format!("probe {}", idx + 1),
            )?;
            version += 1;
            lsp.latest_diags.clear();
            lsp.notify(
                "textDocument/didChange",
                json!({
                    "textDocument": { "uri": doc_uri, "version": version },
                    "contentChanges": [{ "text": trial_text }],
                }),
            )?;
            lsp.wait_file_done(&doc_uri, version, deadline)?;
            if let (Some(line), Some(col)) = (probe.goal_line, probe.goal_col) {
                let _ = lsp.plain_goal(&doc_uri, line, col, deadline)?;
            }
            peak_rss = peak_rss.max(pgroup_rss_kb(pid));
            let errs = lsp.error_count();
            if probe.expect_ok && errs > 0 {
                return Err(format!(
                    "probe {} ({:?}) expected ok, got {errs} error(s): {}",
                    idx + 1,
                    probe.replace,
                    lsp.first_error_msg().unwrap_or_default()
                ));
            }
            if !probe.expect_ok && errs == 0 {
                return Err(format!(
                    "probe {} ({:?}) expected failure, but succeeded with 0 errors",
                    idx + 1,
                    probe.replace
                ));
            }
            if probe.keep {
                base_text = trial_text;
            }
            idx += 1;
        }
        let wall_s = start.elapsed().as_secs_f64();
        if lsp.has_sorry_warning() {
            return Err("final proof after search still uses sorry".into());
        }
        Ok((wall_s, peak_rss))
    })();

    match res {
        Ok((wall_s, peak_rss)) => Ok(lsp.shutdown_and_reap(wall_s, peak_rss)),
        Err(e) => {
            let _ = lsp.shutdown_and_reap(0.0, 0);
            Err(e)
        }
    }
}

/// Silence unused import warnings while keeping `EditStep` and `SearchProbe` referenced cleanly.
#[allow(dead_code)]
fn _types_check(_: &EditStep, _: &SearchProbe) {}

/// The LSP position (line, UTF-16 column) of byte `offset` in `text`.
fn lsp_position(text: &str, offset: usize) -> (usize, usize) {
    let before = &text[..offset];
    let line_start = before.rfind('\n').map_or(0, |i| i + 1);
    (before.matches('\n').count(), text[line_start..offset].encode_utf16().count())
}

/// The candidate tactic of a probe: its `replace` after the text `find` has before its `sorry`,
/// later lines without the hole's indentation (the file's indentation is relative to the hole).
fn probe_candidate(find: &str, replace: &str, sorry_in_find: usize, hole_col: usize) -> Option<String> {
    let rest = replace.strip_prefix(&find[..sorry_in_find])?;
    let lines: Vec<String> = rest
        .split('\n')
        .enumerate()
        .map(|(i, l)| {
            if i == 0 {
                return l.to_string();
            }
            let indent = l.len() - l.trim_start_matches(' ').len();
            l[indent.min(hole_col)..].to_string()
        })
        .collect();
    Some(lines.join("\n"))
}

/// A run of non-`keep` probes on one hole through the snapshot RPC: the hole (the last `sorry`
/// of `find`) captured once in the current document, every candidate branched in parallel in one
/// request. A probe's verdict is the full-file one: the edited file has no error exactly when the
/// candidate runs without error and leaves no goal (`sorry` is a warning).
fn snapshot_probes(
    lsp: &mut LspClient,
    doc_uri: &str,
    text: &str,
    probes: &[SearchProbe],
    first_idx: usize,
    deadline: Instant,
) -> Result<(), String> {
    let find = &probes[0].find;
    let label = format!("probe {}", first_idx + 1);
    let at = text
        .find(find.as_str())
        .ok_or_else(|| format!("{label}: marker {find:?} not found in document"))?;
    let sorry_in_find = find
        .rfind("sorry")
        .ok_or_else(|| format!("{label}: no `sorry` in {find:?}"))?;
    let hole = at + sorry_in_find;
    let (line, character) = lsp_position(text, hole);
    let hole_col = hole - text[..hole].rfind('\n').map_or(0, |i| i + 1);
    let candidates = probes
        .iter()
        .map(|p| {
            probe_candidate(find, &p.replace, sorry_in_find, hole_col)
                .ok_or_else(|| format!("{label}: {:?} does not keep the text before the hole", p.replace))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let cap = lsp.request(
        "$/slean/snapshotCapture",
        json!({"textDocument": {"uri": doc_uri}, "line": line, "character": character}),
        deadline,
    )?;
    let id = cap
        .get("snapshotId")
        .and_then(Value::as_str)
        .ok_or_else(|| format!("{label}: capture without a snapshotId: {cap}"))?
        .to_string();
    let branch = lsp.request(
        "$/slean/snapshotBranch",
        json!({
            "textDocument": {"uri": doc_uri},
            "snapshotId": id,
            "candidates": candidates,
            "keepChildren": false,
        }),
        deadline,
    )?;
    let results = branch
        .get("results")
        .and_then(Value::as_array)
        .filter(|r| r.len() == probes.len())
        .ok_or_else(|| format!("{label}: branch without one result per candidate: {branch}"))?;
    for (k, (p, r)) in probes.iter().zip(results).enumerate() {
        let ok = r.get("ok").and_then(Value::as_bool) == Some(true);
        let no_goals = r
            .get("remainingGoals")
            .and_then(Value::as_array)
            .is_some_and(|g| g.is_empty());
        let file_ok = ok && no_goals;
        if p.expect_ok && !file_ok {
            return Err(format!(
                "probe {} ({:?}) expected ok, got: {}",
                first_idx + k + 1,
                p.replace,
                r
            ));
        }
        if !p.expect_ok && file_ok {
            return Err(format!(
                "probe {} ({:?}) expected failure, but succeeded with 0 errors",
                first_idx + k + 1,
                p.replace
            ));
        }
    }
    let _ = lsp.request(
        "$/slean/snapshotRelease",
        json!({"textDocument": {"uri": doc_uri}, "snapshotIds": [id]}),
        deadline,
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_candidates_lose_the_hole_indentation() {
        let find = "  · -- SUB_1\n    sorry";
        let s = find.rfind("sorry").unwrap();
        assert_eq!(
            probe_candidate(find, "  · -- SUB_1\n    simp only [weight]\n    -- SUB_1B\n    sorry", s, 4)
                .as_deref(),
            Some("simp only [weight]\n-- SUB_1B\nsorry")
        );
        assert_eq!(probe_candidate(find, "  · -- SUB_1\n    simp", s, 4).as_deref(), Some("simp"));
        assert_eq!(probe_candidate(find, "  · -- OTHER\n    simp", s, 4), None);
        assert_eq!(lsp_position("ab\n  é sorry", 8), (1, 4));
    }
}
