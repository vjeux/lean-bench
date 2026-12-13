//! Running one process and measuring it: wall time, user and system CPU time
//! of the process and all its waited-for descendants, and the peak resident
//! set size of the largest of them (from `wait4`).

use std::fs::File;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};
use std::sync::atomic::{AtomicI32, Ordering};

/// Process group of the program being run, so that the signal handler can stop it: children
/// run in their own process group (for timeouts), which a Ctrl-C would not reach.
static CHILD_PGID: AtomicI32 = AtomicI32::new(0);

extern "C" fn on_signal(sig: libc::c_int) {
    let pgid = CHILD_PGID.load(Ordering::SeqCst);
    // SAFETY: kill and _exit are async-signal-safe.
    unsafe {
        if pgid > 0 {
            libc::kill(-pgid, libc::SIGKILL);
        }
        libc::_exit(128 + sig);
    }
}

/// Makes SIGINT, SIGTERM and SIGHUP stop the running program along with the runner.
pub fn install_signal_handlers() {
    for sig in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP] {
        // SAFETY: installs a handler that only calls async-signal-safe functions.
        unsafe {
            libc::signal(sig, on_signal as *const () as libc::sighandler_t);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exit {
    Code(i32),
    Signal(i32),
    Timeout,
}

impl std::fmt::Display for Exit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Exit::Code(c) => write!(f, "exit code {c}"),
            Exit::Signal(s) => write!(f, "killed by signal {s}"),
            Exit::Timeout => write!(f, "timed out"),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Sample {
    pub wall_s: f64,
    pub user_s: f64,
    pub sys_s: f64,
    pub max_rss_kb: u64,
    /// Page faults that had to read from disk (`ru_majflt`).
    pub major_faults: u64,
    pub exit: Exit,
    /// For an LSP session: the file worker's resident memory after the last edit minus after the
    /// untimed warmup (kB; negative when it shrank).
    pub rss_growth_kb: Option<i64>,
    /// The same after the worker sat idle `LEAN_BENCH_SETTLE_MS` (default 6 s) after the last edit.
    pub rss_settled_growth_kb: Option<i64>,
}

fn tv(t: libc::timeval) -> f64 {
    t.tv_sec as f64 + t.tv_usec as f64 / 1e6
}

/// Runs `cmd` with stdout and stderr both written to `log`, stdin closed, in
/// its own process group (so a timeout kills the whole tree).
pub fn run(cmd: &mut Command, timeout: Duration, log: &Path) -> Result<Sample, String> {
    let out = File::create(log).map_err(|e| format!("{}: {e}", log.display()))?;
    let err = out.try_clone().map_err(|e| e.to_string())?;
    cmd.stdin(Stdio::null()).stdout(out).stderr(err).process_group(0);
    let start = Instant::now();
    let child = cmd.spawn().map_err(|e| format!("cannot start {cmd:?}: {e}"))?;
    let pid = child.id() as libc::pid_t;
    CHILD_PGID.store(pid, Ordering::SeqCst);
    let (done_tx, done_rx) = mpsc::channel::<()>();
    let (fired_tx, fired_rx) = mpsc::channel::<()>();
    let watchdog = std::thread::spawn(move || {
        if let Err(mpsc::RecvTimeoutError::Timeout) = done_rx.recv_timeout(timeout) {
            let _ = fired_tx.send(());
            // SAFETY: plain syscall; the group is the child's own (process_group(0)).
            unsafe {
                libc::kill(-pid, libc::SIGKILL);
            }
        }
    });
    let mut status: libc::c_int = 0;
    // SAFETY: rusage is plain old data.
    let mut ru: libc::rusage = unsafe { std::mem::zeroed() };
    loop {
        // SAFETY: valid pointers to locals.
        let r = unsafe { libc::wait4(pid, &mut status, 0, &mut ru) };
        if r == pid {
            break;
        }
        let e = std::io::Error::last_os_error();
        if e.kind() != std::io::ErrorKind::Interrupted {
            return Err(format!("wait4: {e}"));
        }
    }
    let wall = start.elapsed();
    let _ = done_tx.send(());
    let _ = watchdog.join();
    // The child is reaped; dropping the handle neither waits nor kills.
    drop(child);
    CHILD_PGID.store(0, Ordering::SeqCst);
    // Make sure nothing the program left behind in its group keeps running.
    // SAFETY: plain syscall on the (now leaderless) process group.
    unsafe {
        libc::kill(-pid, libc::SIGKILL);
    }
    let exit = if fired_rx.try_recv().is_ok() {
        Exit::Timeout
    } else if libc::WIFEXITED(status) {
        Exit::Code(libc::WEXITSTATUS(status))
    } else if libc::WIFSIGNALED(status) {
        Exit::Signal(libc::WTERMSIG(status))
    } else {
        Exit::Code(-1)
    };
    Ok(Sample {
        wall_s: wall.as_secs_f64(),
        user_s: tv(ru.ru_utime),
        sys_s: tv(ru.ru_stime),
        max_rss_kb: ru.ru_maxrss as u64,
        major_faults: ru.ru_majflt as u64,
        exit,
        rss_growth_kb: None,
        rss_settled_growth_kb: None,
    })
}

/// Runs a setup step (untimed) and fails with the tail of its log if it fails.
pub fn run_checked(cmd: &mut Command, timeout: Duration, log: &Path, what: &str) -> Result<Sample, String> {
    let s = run(cmd, timeout, log)?;
    if s.exit != Exit::Code(0) {
        return Err(format!("{what} failed ({}); log {}:\n{}", s.exit, log.display(), tail(log, 40)));
    }
    Ok(s)
}

/// The last `n` lines of a log file.
pub fn tail(log: &Path, n: usize) -> String {
    let text = std::fs::read(log).unwrap_or_default();
    let text = String::from_utf8_lossy(&text);
    let lines: Vec<&str> = text.lines().collect();
    lines[lines.len().saturating_sub(n)..].join("\n")
}

/// The process group of the child [`run`] is waiting for (0 when none), so that a watchdog of the
/// caller's can stop it.
pub fn current_child_pgid() -> i32 {
    CHILD_PGID.load(Ordering::SeqCst)
}
