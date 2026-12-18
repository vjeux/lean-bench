//! Running one process and measuring it: wall time, user and system CPU time
//! of the process and all its waited-for descendants, the peak resident
//! set size of the largest of them (from `wait4`), and, on Linux, the peaks of the whole process
//! tree's anonymous memory and proportional set size, sampled while it runs.

use std::collections::{BTreeSet, HashMap};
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

/// Makes SIGINT, SIGTERM and SIGHUP stop the running program along with the runner, and (Linux)
/// makes the runner the reaper of its descendants' orphans: a process a measured program leaves
/// running in the background (detached into its own process group or session) is adopted by the
/// runner, which counts it as part of the run and waits for it (see [`run`]).
pub fn install_signal_handlers() {
    for sig in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP] {
        // SAFETY: installs a handler that only calls async-signal-safe functions.
        unsafe {
            libc::signal(sig, on_signal as *const () as libc::sighandler_t);
        }
    }
    #[cfg(target_os = "linux")]
    // SAFETY: plain prctl on this process.
    unsafe {
        libc::prctl(libc::PR_SET_CHILD_SUBREAPER, 1, 0, 0, 0);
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
    /// Linux: the peak over the run of the anonymous memory of its whole process tree (kB): the
    /// sum over its processes of their proportional anonymous and shared memory (`Pss_Anon` +
    /// `Pss_Shmem`), so that a page forked processes share counts once. What the run needs in RAM;
    /// it leaves out mapped files such as `.olean`s, which the system can drop and read again.
    pub peak_anon_kb: Option<u64>,
    /// Linux: the peak of the sum of its processes' proportional set sizes (`Pss`, kB): the
    /// anonymous memory and the file pages they map, each shared page split among its mappers.
    pub peak_pss_kb: Option<u64>,
    /// Background processes the program left running when it exited (adopted by the runner):
    /// how long the run waited for them to finish (they count in the memory peaks).
    pub leftover_s: Option<f64>,
}

impl Sample {
    /// A sample of no time, for totals.
    pub fn zero() -> Sample {
        Sample {
            wall_s: 0.0,
            user_s: 0.0,
            sys_s: 0.0,
            max_rss_kb: 0,
            major_faults: 0,
            exit: Exit::Code(0),
            rss_growth_kb: None,
            rss_settled_growth_kb: None,
            peak_anon_kb: None,
            peak_pss_kb: None,
            leftover_s: None,
        }
    }
}

impl Sample {
    /// Takes the memory peaks of `other` where they are higher: for a total over sequential runs.
    pub fn max_peaks(&mut self, other: &Sample) {
        let max = |a: Option<u64>, b: Option<u64>| match (a, b) {
            (Some(x), Some(y)) => Some(x.max(y)),
            (x, None) => x,
            (None, y) => y,
        };
        self.peak_anon_kb = max(self.peak_anon_kb, other.peak_anon_kb);
        self.peak_pss_kb = max(self.peak_pss_kb, other.peak_pss_kb);
    }
}

/// The memory sampler's period: `LEAN_BENCH_SAMPLE_MS`, default 150 ms (short peaks between two
/// samples are missed).
fn sample_period() -> Duration {
    let ms = std::env::var("LEAN_BENCH_SAMPLE_MS").ok().and_then(|v| v.parse().ok()).unwrap_or(150u64);
    Duration::from_millis(ms.max(10))
}

/// Every process by parent (Linux: from /proc/PID/stat).
fn children_by_parent() -> HashMap<libc::pid_t, Vec<libc::pid_t>> {
    let mut out: HashMap<libc::pid_t, Vec<libc::pid_t>> = HashMap::new();
    let Ok(rd) = std::fs::read_dir("/proc") else { return out };
    for e in rd.flatten() {
        let Some(pid) = e.file_name().to_str().and_then(|n| n.parse::<libc::pid_t>().ok()) else { continue };
        let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat")) else { continue };
        // `pid (comm) state ppid ...`: the command may hold spaces and parentheses.
        let Some(rest) = stat.rfind(')').map(|i| &stat[i + 1..]) else { continue };
        if let Some(ppid) = rest.split_whitespace().nth(1).and_then(|p| p.parse::<libc::pid_t>().ok()) {
            out.entry(ppid).or_default().push(pid);
        }
    }
    out
}

/// The processes of `roots` and all their descendants.
fn tree(roots: &[libc::pid_t], by_parent: &HashMap<libc::pid_t, Vec<libc::pid_t>>) -> Vec<libc::pid_t> {
    let mut out = vec![];
    let mut stack: Vec<libc::pid_t> = roots.to_vec();
    let mut seen = BTreeSet::new();
    while let Some(p) = stack.pop() {
        if seen.insert(p) {
            out.push(p);
            if let Some(kids) = by_parent.get(&p) {
                stack.extend(kids);
            }
        }
    }
    out
}

/// This process's own children other than `known`: the orphans it adopted.
fn adopted(known: &BTreeSet<libc::pid_t>, by_parent: &HashMap<libc::pid_t, Vec<libc::pid_t>>) -> Vec<libc::pid_t> {
    // SAFETY: plain syscall.
    let me = unsafe { libc::getpid() };
    by_parent.get(&me).map(|k| k.iter().copied().filter(|p| !known.contains(p)).collect()).unwrap_or_default()
}

/// The sums of `Pss_Anon` + `Pss_Shmem` and of `Pss` over `pids` (kB).
fn tree_memory(pids: &[libc::pid_t]) -> (u64, u64) {
    let (mut anon, mut pss) = (0u64, 0u64);
    for pid in pids {
        let Ok(text) = std::fs::read_to_string(format!("/proc/{pid}/smaps_rollup")) else { continue };
        for line in text.lines() {
            let mut it = line.split_whitespace();
            let (Some(k), Some(v)) = (it.next(), it.next()) else { continue };
            let v: u64 = v.parse().unwrap_or(0);
            match k {
                "Pss:" => pss += v,
                "Pss_Anon:" | "Pss_Shmem:" => anon += v,
                _ => {}
            }
        }
    }
    (anon, pss)
}

/// Samples the memory of the process tree of `root` (and of the orphans the runner adopts, other
/// than its children in `known`) every [`sample_period`] until `stop` fires; returns the peaks.
fn spawn_sampler(
    root: libc::pid_t,
    known: BTreeSet<libc::pid_t>,
    stop: mpsc::Receiver<()>,
) -> Option<std::thread::JoinHandle<(u64, u64)>> {
    if !cfg!(target_os = "linux") || !Path::new("/proc/self/smaps_rollup").exists() {
        return None;
    }
    let period = sample_period();
    Some(std::thread::spawn(move || {
        let (mut peak_anon, mut peak_pss) = (0u64, 0u64);
        loop {
            let by_parent = children_by_parent();
            let mut roots = vec![root];
            roots.extend(adopted(&known, &by_parent));
            let (anon, pss) = tree_memory(&tree(&roots, &by_parent));
            peak_anon = peak_anon.max(anon);
            peak_pss = peak_pss.max(pss);
            match stop.recv_timeout(period) {
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                _ => break,
            }
        }
        (peak_anon, peak_pss)
    }))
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
    // The runner's children before this run (none in a plain run): not the run's.
    let known: BTreeSet<libc::pid_t> = if cfg!(target_os = "linux") {
        // SAFETY: plain syscall.
        let me = unsafe { libc::getpid() };
        children_by_parent().remove(&me).unwrap_or_default().into_iter().collect()
    } else {
        BTreeSet::new()
    };
    let start = Instant::now();
    let child = cmd.spawn().map_err(|e| format!("cannot start {cmd:?}: {e}"))?;
    let pid = child.id() as libc::pid_t;
    CHILD_PGID.store(pid, Ordering::SeqCst);
    let (sampler_stop, sampler_rx) = mpsc::channel::<()>();
    let sampler = spawn_sampler(pid, known.clone(), sampler_rx);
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
    // What it left running in the background outside its group (adopted by the runner, see
    // `install_signal_handlers`: a background job, a server meant to outlive the build) is part of
    // the run: its memory counts, it gets `LEAN_BENCH_LEFTOVER_S` (default 10 s, within what
    // remains of the timeout) to finish, and is then killed, so that every run starts alike and
    // none slows the next.
    let grace = leftover_grace().min(timeout.saturating_sub(wall));
    let leftover_s = wait_for_adopted(&known, grace);
    let _ = sampler_stop.send(());
    let (peak_anon_kb, peak_pss_kb) = match sampler.map(|h| h.join()) {
        Some(Ok((a, p))) => (Some(a), Some(p)),
        _ => (None, None),
    };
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
        peak_anon_kb,
        peak_pss_kb,
        leftover_s,
    })
}

/// How long background processes a run left get to finish: `LEAN_BENCH_LEFTOVER_S`, default 10 s.
fn leftover_grace() -> Duration {
    let s = std::env::var("LEAN_BENCH_LEFTOVER_S").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(10.0);
    Duration::from_secs_f64(s.max(0.0))
}

/// Waits for the orphans the runner adopted during a run (its children other than `known`) to
/// exit, reaping them, for at most `limit`, then kills the rest. Returns how long it waited, or
/// `None` when there were none.
fn wait_for_adopted(known: &BTreeSet<libc::pid_t>, limit: Duration) -> Option<f64> {
    if !cfg!(target_os = "linux") {
        return None;
    }
    let start = Instant::now();
    let mut any = false;
    loop {
        let kids = adopted(known, &children_by_parent());
        if kids.is_empty() {
            break;
        }
        any = true;
        let over = start.elapsed() >= limit;
        for k in &kids {
            let mut status = 0;
            // SAFETY: plain syscalls on processes the runner adopted.
            unsafe {
                if over {
                    libc::kill(*k, libc::SIGKILL);
                }
                libc::waitpid(*k, &mut status, if over { 0 } else { libc::WNOHANG });
            }
        }
        if !over {
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    any.then(|| start.elapsed().as_secs_f64())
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A process the program leaves running in a session of its own is adopted by the runner: the
    /// run waits for it, and its memory counts in the run's peaks.
    #[test]
    #[cfg(target_os = "linux")]
    fn background_processes_count_and_are_waited_for() {
        install_signal_handlers();
        let log = std::env::temp_dir().join(format!("lean-bench-measure-{}.log", std::process::id()));
        let mut cmd = Command::new("sh");
        cmd.args([
            "-c",
            // The background process leaves the program's process group (which the runner kills
            // when the program exits) before the program exits.
            "setsid sh -c 'x=$(head -c 40000000 /dev/zero | tr \"\\0\" a); sleep 0.8; echo ${#x}' & sleep 0.2; exit 0",
        ]);
        let s = run(&mut cmd, Duration::from_secs(60), &log).unwrap();
        assert_eq!(s.exit, Exit::Code(0));
        let left = s.leftover_s.expect("the background process was adopted and waited for");
        assert!(left >= 0.3, "waited {left} s");
        assert!(s.peak_anon_kb.unwrap() > 30_000, "peak anon {:?} kB", s.peak_anon_kb);
        assert!(s.peak_pss_kb.unwrap() >= s.peak_anon_kb.unwrap());
        let _ = std::fs::remove_file(&log);
    }
}
