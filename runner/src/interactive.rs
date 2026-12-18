//! Interactive, incremental and proof-search benchmark runners:
//!
//! * `lsp-edit`: persistent `lean --server` session with `textDocument/didChange` mid-proof edits
//!   and `$/lean/plainGoal` queries.
//! * `cli-edit`: repeated CLI `lean <file>` invocations across mid-proof edits (tests cold startup
//!   vs resident CLI daemons).
//! * `lake-inc`: warm `lake build` no-op plus incremental leaf-module rebuilds (early cutoff).
//! * `proof-search`: Draft-Sketch-Prove portfolio probes and multi-step backtracking tactic trees
//!   over `lean --server`.

use crate::manifest::{Bench, LspWait, SearchProbe};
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
    wait: LspWait,
    /// The newest document version with published diagnostics (`i64::MAX` once diagnostics came
    /// without a version) and the newest one `$/lean/fileProgress` reported done.
    diag_version: i64,
    done_version: i64,
}

/// What ends the check of an edit for `b`: its `wait`, unless `LEAN_BENCH_LSP_WAIT` says otherwise.
fn lsp_wait(b: &Bench) -> LspWait {
    match std::env::var("LEAN_BENCH_LSP_WAIT").as_deref() {
        Ok("progress") => LspWait::Progress,
        Ok("diagnostics") => LspWait::Diagnostics,
        _ => b.wait,
    }
}

impl LspClient {
    #[allow(clippy::too_many_arguments)]
    fn start(
        tc: &Toolchain,
        cwd: &Path,
        lean_path: Option<&str>,
        lean_args: &[String],
        bench_args: &[String],
        wait: LspWait,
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
            wait,
            diag_version: -1,
            done_version: -1,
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
            // Only a message without a method is a response: the server's own requests to the
            // client number their ids independently and can carry this id too.
            if self.incoming(&msg) {
                continue;
            }
            if msg.get("id").and_then(|v| v.as_i64()) == Some(id) {
                if let Some(err) = msg.get("error") {
                    return Err(format!("LSP {method} error: {err}"));
                }
                return Ok(msg.get("result").cloned().unwrap_or(Value::Null));
            }
        }
    }

    /// Handles a message from the server that is not a response: observes a notification, and
    /// answers a request (the server waits for its answer; this client supports none of them).
    /// Returns whether `msg` was such a message.
    fn incoming(&mut self, msg: &Value) -> bool {
        if msg.get("method").is_none() {
            return false;
        }
        match msg.get("id") {
            Some(id) => {
                if std::env::var_os("LEAN_BENCH_LSP_DEBUG").is_some() {
                    eprintln!("lean-bench: server request {} (id {id}) answered with null", msg["method"]);
                }
                let _ = self.send(&json!({ "jsonrpc": "2.0", "id": id, "result": null }));
            }
            None => self.observe_notification(msg),
        }
        true
    }

    fn notify(&mut self, method: &str, params: Value) -> Result<(), String> {
        self.send(&json!({
            "jsonrpc": "2.0",
            "method": method,
            "params": params,
        }))
    }

    fn observe_notification(&mut self, msg: &Value) {
        let params = msg.get("params");
        match msg.get("method").and_then(|m| m.as_str()) {
            Some("textDocument/publishDiagnostics") => {
                if let Some(arr) = params.and_then(|p| p.get("diagnostics")).and_then(|d| d.as_array()) {
                    self.latest_diags = arr.clone();
                    let v = params.and_then(|p| p.get("version")).and_then(|v| v.as_i64()).unwrap_or(i64::MAX);
                    self.diag_version = self.diag_version.max(v);
                }
            }
            Some("$/lean/fileProgress") => {
                let idle = params
                    .and_then(|p| p.get("processing"))
                    .and_then(|p| p.as_array())
                    .is_some_and(|p| p.is_empty());
                let v = params
                    .and_then(|p| p.get("textDocument"))
                    .and_then(|d| d.get("version"))
                    .and_then(|v| v.as_i64());
                if let (true, Some(v)) = (idle, v) {
                    if std::env::var_os("LEAN_BENCH_LSP_DEBUG").is_some() && v > self.done_version {
                        eprintln!("lean-bench: {:.3} fileProgress done v{v}", debug_clock());
                    }
                    self.done_version = self.done_version.max(v);
                }
            }
            _ => {}
        }
    }

    fn initialize(&mut self, root_uri: &str, deadline: Instant) -> Result<(), String> {
        self.request(
            "initialize",
            json!({
                "processId": std::process::id(),
                "rootUri": root_uri,
                "capabilities": {},
            }),
            deadline,
        )?;
        self.notify("initialized", json!({}))
    }

    /// Waits until the server is done with `version` of `uri`: `textDocument/waitForDiagnostics`
    /// returns (every command processed), or, with `LspWait::Progress`, `$/lean/fileProgress`
    /// reports nothing processing for it and diagnostics of it were published (an editor's done).
    fn wait_file_done(&mut self, uri: &str, version: i64, deadline: Instant) -> Result<(), String> {
        match self.wait {
            LspWait::Diagnostics => {
                let _ = self.request(
                    "textDocument/waitForDiagnostics",
                    json!({
                        "uri": uri,
                        "version": version,
                    }),
                    deadline,
                )?;
                if std::env::var_os("LEAN_BENCH_LSP_DEBUG").is_some() {
                    eprintln!("lean-bench: {:.3} waitForDiagnostics v{version} returned", debug_clock());
                }
            }
            LspWait::Progress => {
                while self.done_version < version || self.diag_version < version {
                    let rem = deadline
                        .checked_duration_since(Instant::now())
                        .ok_or_else(|| format!("version {version} not reported done in time"))?;
                    let msg = self
                        .rx
                        .recv_timeout(rem)
                        .map_err(|_| format!("version {version} not reported done in time, or the server closed"))?;
                    self.incoming(&msg);
                }
            }
        }
        // Drain any immediately buffered diagnostics notifications.
        while let Ok(msg) = self.rx.try_recv() {
            self.incoming(&msg);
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
        // The file workers run in their own sessions (both servers `setsid` them), so the group
        // kill below does not reach them: note them now, while they are still the server's
        // children, and make sure they are gone at the end.
        let workers = descendants(self.pid);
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
        for w in workers {
            // SAFETY: plain syscall on a pid that was this server's child a moment ago.
            unsafe {
                libc::kill(w, libc::SIGKILL);
            }
        }
        drop(self.child);
        Sample {
            wall_s,
            user_s: tv(ru.ru_utime),
            sys_s: tv(ru.ru_stime),
            max_rss_kb: peak_rss_kb.max(ru.ru_maxrss as u64),
            major_faults: ru.ru_majflt as u64,
            exit: Exit::Code(0),
            ..Sample::zero()
        }
    }
}

/// The processes descended from `pid` (its file workers, for a `lean --server`), from `/proc`.
fn descendants(pid: libc::pid_t) -> Vec<libc::pid_t> {
    let mut children: std::collections::HashMap<libc::pid_t, Vec<libc::pid_t>> = Default::default();
    if let Ok(dir) = std::fs::read_dir("/proc") {
        for e in dir.flatten() {
            let Some(p) = e.file_name().to_str().and_then(|s| s.parse::<libc::pid_t>().ok()) else {
                continue;
            };
            let Ok(stat) = std::fs::read_to_string(e.path().join("stat")) else { continue };
            let Some(r) = stat.rfind(')') else { continue };
            // fields after the command: state, ppid, ...
            let ppid = stat[r + 2..].split_whitespace().nth(1).and_then(|v| v.parse().ok());
            if let Some(pp) = ppid {
                children.entry(pp).or_default().push(p);
            }
        }
    }
    let mut out = vec![];
    let mut todo = vec![pid];
    while let Some(p) = todo.pop() {
        for &c in children.get(&p).map(|v| v.as_slice()).unwrap_or(&[]) {
            out.push(c);
            todo.push(c);
        }
    }
    out
}

/// The resident memory (`VmRSS`, kB) of the processes descended from `pid`: a server's file
/// workers.
fn workers_rss_kb(pid: libc::pid_t) -> u64 {
    descendants(pid)
        .into_iter()
        .filter_map(|p| std::fs::read_to_string(format!("/proc/{p}/status")).ok())
        .filter_map(|s| {
            s.lines()
                .find_map(|l| l.strip_prefix("VmRSS:"))
                .and_then(|v| v.split_whitespace().next())
                .and_then(|v| v.parse::<u64>().ok())
        })
        .sum()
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

    let known = crate::measure::own_children();
    let mut lsp = LspClient::start(tc, cwd, lean_path, lean_args, &b.args, lsp_wait(b), log, toolchain_env_fn)?;
    let pid = lsp.pid;
    // The memory of the server's whole process tree (its file workers too), over the session.
    let sampler = crate::measure::TreeSampler::start(pid, known);
    let mut steps = vec![];
    let res = (|| -> Result<(f64, u64, (i64, i64)), String> {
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
        // The file worker's resident memory once the file is elaborated, against after the
        // last edit: what the edits leave behind (leaks, memory the allocator keeps).
        let rss_start = workers_rss_kb(pid) as i64;
        let start = Instant::now();
        for (idx, edit) in b.edits.iter().enumerate() {
            let step = Instant::now();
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
            steps.push(step.elapsed().as_secs_f64());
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
        let rss_end = workers_rss_kb(pid) as i64;
        // After a pause, as an editor session has between edits: what is still held then is kept,
        // not merely not yet given back (an allocator may return an idle heap's free pages only
        // after a delay).
        let settle_ms = std::env::var("LEAN_BENCH_SETTLE_MS").ok().and_then(|v| v.parse().ok()).unwrap_or(6000);
        std::thread::sleep(Duration::from_millis(settle_ms));
        let rss_settled = workers_rss_kb(pid) as i64;
        Ok((wall_s, peak_rss, (rss_end - rss_start, rss_settled - rss_start)))
    })();

    let peaks = sampler.and_then(crate::measure::TreeSampler::finish);
    match res {
        Ok((wall_s, peak_rss, (growth, settled))) => {
            let mut s = lsp.shutdown_and_reap(wall_s, peak_rss);
            s.rss_growth_kb = Some(growth);
            s.rss_settled_growth_kb = Some(settled);
            s.steps_s = steps;
            s.peak_anon_kb = peaks.as_ref().map(|p| p.anon_kb);
            s.peak_pss_kb = peaks.as_ref().map(|p| p.pss_kb);
            s.peak_processes = peaks.map(|p| p.processes).unwrap_or_default();
            Ok(s)
        }
        Err(e) => {
            let _ = lsp.shutdown_and_reap(0.0, 0);
            Err(e)
        }
    }
}

/// Run a `repl` benchmark: `exe` speaks leanprover-community/repl's protocol (a JSON command,
/// then a blank line; a JSON answer, then a blank line). The first command of `file` (commands
/// are separated by blank lines) makes the environment, typically its imports; each other command
/// runs in that environment and must answer without an error message or a `sorry`. Timed: every
/// command, from the first written to the last answer. Memory: the peaks of the process tree.
#[allow(clippy::too_many_arguments)]
pub fn run_repl(
    tc: &Toolchain,
    exe: &Path,
    file: &Path,
    cwd: &Path,
    lean_path: Option<&str>,
    b: &Bench,
    timeout_s: u64,
    log: &Path,
    toolchain_env_fn: impl Fn(&mut Command, &Toolchain),
) -> Result<Sample, String> {
    let deadline = Instant::now() + Duration::from_secs(timeout_s);
    let text = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let commands: Vec<String> = text.split("\n\n").map(|c| c.trim().to_string()).filter(|c| !c.is_empty()).collect();
    let (header, checks) = commands.split_first().ok_or_else(|| format!("{}: no command", file.display()))?;
    let err_file = File::create(log).map_err(|e| format!("{}: {e}", log.display()))?;
    let mut cmd = Command::new(exe);
    cmd.args(&b.args).current_dir(cwd).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(err_file).process_group(0);
    toolchain_env_fn(&mut cmd, tc);
    if let Some(lp) = lean_path {
        cmd.env("LEAN_PATH", lp);
    }
    let known = crate::measure::own_children();
    let start = Instant::now();
    let mut child = cmd.spawn().map_err(|e| format!("cannot start {}: {e}", exe.display()))?;
    let pid = child.id() as libc::pid_t;
    let sampler = crate::measure::TreeSampler::start(pid, known);
    let mut stdin = child.stdin.take().ok_or("no stdin")?;
    let stdout = child.stdout.take().ok_or("no stdout")?;
    let (tx, rx) = mpsc::channel::<String>();
    std::thread::spawn(move || {
        // One answer per blank-line-separated JSON value.
        let mut reader = BufReader::new(stdout);
        let mut buf = String::new();
        loop {
            let mut line = String::new();
            match reader.read_line(&mut line) {
                Ok(0) | Err(_) => break,
                Ok(_) => {}
            }
            if line.trim().is_empty() {
                if !buf.trim().is_empty() && tx.send(std::mem::take(&mut buf)).is_err() {
                    break;
                }
            } else {
                buf.push_str(&line);
            }
        }
        if !buf.trim().is_empty() {
            let _ = tx.send(buf);
        }
    });
    let mut ask = |command: Value| -> Result<Value, String> {
        writeln!(stdin, "{command}\n").map_err(|e| format!("write: {e}"))?;
        stdin.flush().map_err(|e| format!("write: {e}"))?;
        let left = deadline.checked_duration_since(Instant::now()).ok_or("timed out")?;
        let answer = rx.recv_timeout(left).map_err(|_| "no answer (timed out, or the program exited)".to_string())?;
        serde_json::from_str(&answer).map_err(|e| format!("answer is not JSON ({e}): {}", answer.chars().take(200).collect::<String>()))
    };
    let mut header_s = 0.0;
    let res = (|| -> Result<(), String> {
        let first = ask(json!({ "cmd": header }))?;
        header_s = start.elapsed().as_secs_f64();
        let env = first.get("env").and_then(|e| e.as_i64()).ok_or_else(|| format!("the first command made no environment: {first}"))?;
        for (k, c) in checks.iter().enumerate() {
            let answer = ask(json!({ "cmd": c, "env": env }))?;
            let messages = answer.get("messages").and_then(|m| m.as_array()).cloned().unwrap_or_default();
            if let Some(m) = messages.iter().find(|m| m.get("severity").and_then(|s| s.as_str()) == Some("error")) {
                return Err(format!("command {}: {}", k + 2, m.get("data").and_then(|d| d.as_str()).unwrap_or("error")));
            }
            if answer.get("sorries").is_some_and(|s| s.as_array().is_some_and(|a| !a.is_empty())) {
                return Err(format!("command {} uses sorry", k + 2));
            }
        }
        Ok(())
    })();
    let wall_s = start.elapsed().as_secs_f64();
    drop(stdin);
    let peaks = sampler.and_then(crate::measure::TreeSampler::finish);
    let mut status: libc::c_int = 0;
    // SAFETY: rusage is plain old data.
    let mut ru: libc::rusage = unsafe { std::mem::zeroed() };
    let wait_start = Instant::now();
    loop {
        // SAFETY: non-blocking wait4 on our child.
        let r = unsafe { libc::wait4(pid, &mut status, libc::WNOHANG, &mut ru) };
        if r == pid {
            break;
        }
        if wait_start.elapsed() > Duration::from_secs(5) {
            // SAFETY: the child's own process group.
            unsafe {
                libc::kill(-pid, libc::SIGKILL);
                libc::wait4(pid, &mut status, 0, &mut ru);
            }
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    drop(child);
    res?;
    Ok(Sample {
        wall_s,
        user_s: tv(ru.ru_utime),
        sys_s: tv(ru.ru_stime),
        max_rss_kb: ru.ru_maxrss as u64,
        major_faults: ru.ru_majflt as u64,
        peak_anon_kb: peaks.as_ref().map(|p| p.anon_kb),
        peak_pss_kb: peaks.as_ref().map(|p| p.pss_kb),
        peak_processes: peaks.map(|p| p.processes).unwrap_or_default(),
        // The environment (the first command), then the checks.
        steps_s: vec![header_s, wall_s - header_s],
        ..Sample::zero()
    })
}

/// Run an `lsp-open` benchmark: one `lean --server` opening `copies` copies of `file` (each a
/// document of its own in `scratch`) at once, timed from the first `didOpen` until every copy's
/// diagnostics are in, as an editor restoring several tabs. Memory: the peaks of the server's whole
/// process tree (its file workers included), sampled.
#[allow(clippy::too_many_arguments)]
pub fn run_lsp_open(
    tc: &Toolchain,
    file: &Path,
    scratch: &Path,
    cwd: &Path,
    lean_path: Option<&str>,
    lean_args: &[String],
    b: &Bench,
    timeout_s: u64,
    log: &Path,
    toolchain_env_fn: impl Fn(&mut Command, &Toolchain),
) -> Result<Sample, String> {
    let deadline = Instant::now() + Duration::from_secs(timeout_s);
    let text = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let _ = std::fs::remove_dir_all(scratch);
    std::fs::create_dir_all(scratch).map_err(|e| format!("{}: {e}", scratch.display()))?;
    let stem = file.file_stem().unwrap_or_default().to_string_lossy().to_string();
    let mut uris = vec![];
    for k in 1..=b.copies {
        let copy = scratch.join(format!("{stem}{k}.lean"));
        std::fs::write(&copy, &text).map_err(|e| format!("{}: {e}", copy.display()))?;
        let abs = copy.canonicalize().map_err(|e| format!("{}: {e}", copy.display()))?;
        uris.push(format!("file://{}", abs.display()));
    }
    let abs_cwd = cwd.canonicalize().map_err(|e| format!("{}: {e}", cwd.display()))?;
    let root_uri = format!("file://{}", abs_cwd.display());
    let known = crate::measure::own_children();
    let mut lsp = LspClient::start(tc, cwd, lean_path, lean_args, &b.args, lsp_wait(b), log, toolchain_env_fn)?;
    let sampler = crate::measure::TreeSampler::start(lsp.pid, known);
    let res = (|| -> Result<f64, String> {
        lsp.initialize(&root_uri, deadline)?;
        let start = Instant::now();
        for uri in &uris {
            lsp.notify(
                "textDocument/didOpen",
                json!({ "textDocument": { "uri": uri, "languageId": "lean4", "version": 1, "text": text } }),
            )?;
        }
        for uri in &uris {
            lsp.latest_diags.clear();
            lsp.wait_file_done(uri, 1, deadline)?;
            if lsp.error_count() > 0 {
                return Err(format!("{uri}: {} error(s): {}", lsp.error_count(), lsp.first_error_msg().unwrap_or_default()));
            }
        }
        Ok(start.elapsed().as_secs_f64())
    })();
    let peaks = sampler.and_then(crate::measure::TreeSampler::finish);
    let _ = std::fs::remove_dir_all(scratch);
    match res {
        Ok(wall_s) => {
            let peak_rss = pgroup_rss_kb(lsp.pid);
            let mut s = lsp.shutdown_and_reap(wall_s, peak_rss);
            s.peak_anon_kb = peaks.as_ref().map(|p| p.anon_kb);
            s.peak_pss_kb = peaks.as_ref().map(|p| p.pss_kb);
            s.peak_processes = peaks.map(|p| p.processes).unwrap_or_default();
            Ok(s)
        }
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

    let mut total = Sample::zero();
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
        total.max_peaks(&s);
        total.major_faults += s.major_faults;
        total.steps_s.push(s.wall_s);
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
    total.steps_s = vec![total.wall_s];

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
            total.max_peaks(&s);
            total.major_faults += s.major_faults;
            total.steps_s.push(s.wall_s);
        }
    }
    Ok(total)
}

/// Run a `proof-search` benchmark (DSP portfolio or backtracking tactic tree) over `lean --server`:
/// each probe a `didChange` of the document, checked with its diagnostics.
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

    let known = crate::measure::own_children();
    let mut lsp = LspClient::start(tc, cwd, lean_path, lean_args, &b.args, lsp_wait(b), log, toolchain_env_fn)?;
    let pid = lsp.pid;
    let sampler = crate::measure::TreeSampler::start(pid, known);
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
        let start = Instant::now();
        let mut idx = 0;
        while idx < b.probes.len() {
            let probe = &b.probes[idx];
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

    let peaks = sampler.and_then(crate::measure::TreeSampler::finish);
    match res {
        Ok((wall_s, peak_rss)) => {
            let mut s = lsp.shutdown_and_reap(wall_s, peak_rss);
            s.peak_anon_kb = peaks.as_ref().map(|p| p.anon_kb);
            s.peak_pss_kb = peaks.as_ref().map(|p| p.pss_kb);
            s.peak_processes = peaks.map(|p| p.processes).unwrap_or_default();
            Ok(s)
        }
        Err(e) => {
            let _ = lsp.shutdown_and_reap(0.0, 0);
            Err(e)
        }
    }
}

/// Run a `multi-client` benchmark: `b.clients` concurrent `lean --server` sessions, each on its
/// own copy of `file` (in `scratch/client<k>/`), each checking its share of the probes with plain
/// `didChange` edits and diagnostics, as the workers of an AI prover harness do on one header. The
/// probes are grouped by hole (their `find` text, in order of first appearance); group `g` goes to
/// client `g % clients`, so the clients work on different holes.
///
/// Untimed: every session elaborates the file once (the holes are `sorry`). Timed: from the moment
/// all sessions are ready to the last one done. Peak RSS: the sum of the sessions' peaks, since
/// they run at once; user and system time: their sum.
#[allow(clippy::too_many_arguments)]
pub fn run_multi_client(
    tc: &Toolchain,
    file: &Path,
    scratch: &Path,
    lean_path: Option<&str>,
    lean_args: &[String],
    b: &Bench,
    timeout_s: u64,
    log: &Path,
    toolchain_env_fn: impl Fn(&mut Command, &Toolchain) + Sync,
) -> Result<Sample, String> {
    let deadline = Instant::now() + Duration::from_secs(timeout_s);
    let base_text = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let file_name = file.file_name().ok_or_else(|| format!("{}: no file name", file.display()))?;
    let n = b.clients;
    // Group the probes by hole and deal the groups out to the clients.
    let mut holes: Vec<&str> = vec![];
    for p in &b.probes {
        if !holes.contains(&p.find.as_str()) {
            holes.push(&p.find);
        }
    }
    let share = |k: usize| -> Vec<(usize, &SearchProbe)> {
        b.probes
            .iter()
            .enumerate()
            .filter(|(_, p)| holes.iter().position(|h| *h == p.find).unwrap_or(0) % n == k)
            .collect()
    };
    let _ = crate::fsutil::remove_tree(scratch);
    let barrier = std::sync::Barrier::new(n + 1);
    let env_fn = &toolchain_env_fn;
    let (start, results): (Instant, Vec<Result<(Instant, Sample), String>>) = std::thread::scope(|sc| {
        let handles: Vec<_> = (0..n)
            .map(|k| {
                let probes = share(k);
                let barrier = &barrier;
                let base_text = base_text.clone();
                sc.spawn(move || -> Result<(Instant, Sample), String> {
                    let dir = scratch.join(format!("client{k}"));
                    let path = dir.join(file_name);
                    let ready = (|| -> Result<LspClient, String> {
                        std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
                        std::fs::write(&path, &base_text).map_err(|e| format!("{}: {e}", path.display()))?;
                        let client_log = log.with_extension(format!("client{k}.log"));
                        let mut lsp = LspClient::start(tc, &dir, lean_path, lean_args, &b.args, lsp_wait(b), &client_log, env_fn)?;
                        let abs = dir.canonicalize().map_err(|e| format!("{}: {e}", dir.display()))?;
                        lsp.initialize(&format!("file://{}", abs.display()), deadline)?;
                        let uri = format!("file://{}", abs.join(file_name).display());
                        lsp.notify(
                            "textDocument/didOpen",
                            json!({ "textDocument": { "uri": uri, "languageId": "lean4", "version": 1, "text": base_text } }),
                        )?;
                        lsp.wait_file_done(&uri, 1, deadline)?;
                        if lsp.error_count() > 0 {
                            let e = format!(
                                "client {k}: the initial file has {} error(s): {}",
                                lsp.error_count(),
                                lsp.first_error_msg().unwrap_or_default()
                            );
                            let _ = lsp.shutdown_and_reap(0.0, 0);
                            return Err(e);
                        }
                        Ok(lsp)
                    })();
                    // Every client reaches the barrier, ready or not, so that none waits forever.
                    barrier.wait();
                    let mut lsp = ready?;
                    let uri = format!(
                        "file://{}",
                        dir.canonicalize().map_err(|e| format!("{}: {e}", dir.display()))?.join(file_name).display()
                    );
                    let mut text = base_text;
                    let mut version: i64 = 1;
                    let checked = (|| -> Result<(), String> {
                        for (idx, probe) in &probes {
                            let trial = apply_edit(&text, &probe.find, &probe.replace, &format!("probe {}", idx + 1))?;
                            version += 1;
                            lsp.latest_diags.clear();
                            lsp.notify(
                                "textDocument/didChange",
                                json!({
                                    "textDocument": { "uri": uri, "version": version },
                                    "contentChanges": [{ "text": trial }],
                                }),
                            )?;
                            lsp.wait_file_done(&uri, version, deadline)?;
                            if let (Some(line), Some(col)) = (probe.goal_line, probe.goal_col) {
                                let _ = lsp.plain_goal(&uri, line, col, deadline)?;
                            }
                            let errs = lsp.error_count();
                            if probe.expect_ok && errs > 0 {
                                return Err(format!(
                                    "client {k}: probe {} ({:?}) expected ok, got {errs} error(s): {}",
                                    idx + 1,
                                    probe.replace,
                                    lsp.first_error_msg().unwrap_or_default()
                                ));
                            }
                            if !probe.expect_ok && errs == 0 {
                                return Err(format!(
                                    "client {k}: probe {} ({:?}) expected failure, but succeeded",
                                    idx + 1,
                                    probe.replace
                                ));
                            }
                            if probe.keep {
                                text = trial;
                            }
                        }
                        Ok(())
                    })();
                    let end = Instant::now();
                    let s = lsp.shutdown_and_reap(0.0, 0);
                    checked.map(|()| (end, s))
                })
            })
            .collect();
        barrier.wait();
        let start = Instant::now();
        let out = handles
            .into_iter()
            .map(|h| h.join().unwrap_or_else(|_| Err("a client thread panicked".into())))
            .collect();
        (start, out)
    });
    let mut total = Sample::zero();
    for r in results {
        let (end, s) = r?;
        total.wall_s = total.wall_s.max(end.duration_since(start).as_secs_f64());
        total.user_s += s.user_s;
        total.sys_s += s.sys_s;
        total.max_rss_kb += s.max_rss_kb;
        total.major_faults += s.major_faults;
    }
    Ok(total)
}

/// Seconds since the Unix epoch, for `LEAN_BENCH_LSP_DEBUG` traces.
fn debug_clock() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0)
}
