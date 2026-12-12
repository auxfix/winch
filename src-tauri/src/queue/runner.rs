//! The seam between the queue and the outside world's *time* and
//! *processes*: a [`Clock`] (real or virtual for tests) and a
//! [`Runner`] (the real yt-dlp subprocess, or a scripted fake). Every
//! queue rule is tested against the fakes — no real engine, no network.
//!
//! [`RunControl`] is the per-active-job stop channel: pause, cancel,
//! quit and the stall watchdog all speak through it, so a job stopped
//! by the app is never classified as an engine error (E-2).

use std::path::PathBuf;
use std::sync::atomic::{AtomicU8, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

/// Stop reasons carried by [`RunControl`]. `RUN` is the absence of a
/// stop; `STALL` is set by the watchdog (Q-9); `DONE` is never set —
/// workers simply stop reading the control when their run returns.
pub const REASON_RUN: u8 = 0;
pub const REASON_PAUSE: u8 = 1;
pub const REASON_CANCEL: u8 = 2;
pub const REASON_QUIT: u8 = 3;
pub const REASON_STALL: u8 = 4;

/// Time source for the queue: retry delays (Q-8), the stall timeout
/// (Q-9) and countdown displays all read it. Tests inject a virtual
/// clock instead of sleeping through 15 s and 180 s waits.
pub trait Clock: Send + Sync + 'static {
    fn now_ms(&self) -> u64;
    fn sleep_ms(&self, ms: u64);
}

/// The production clock: wall time and real thread sleeps.
pub struct SystemClock;

impl Clock for SystemClock {
    fn now_ms(&self) -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0)
    }

    fn sleep_ms(&self, ms: u64) {
        std::thread::sleep(std::time::Duration::from_millis(ms));
    }
}

/// One active job's stop channel. The pause/cancel/quit commands set a
/// reason and kill the child; the stall watchdog sets `STALL` when no
/// progress line arrived within the timeout. The engine runner shares
/// the child slot so kills reach the exact process it spawned.
pub struct RunControl {
    reason: AtomicU8,
    last_progress_ms: AtomicU64,
    /// Set once the engine run has returned — the stall watchdog's signal
    /// to stop watching (it must not keep "detecting" a stall after the
    /// attempt is over).
    finished: std::sync::atomic::AtomicBool,
    /// Which dispatch of the job this control belongs to. A pause racing a
    /// resume can leave the OLD run finishing while a NEW one starts; the
    /// queue only lets the current generation finalize job state (E-2).
    generation: u64,
    /// The live child of this job's current engine run — the same
    /// `Mutex<Option<Child>>` shape `run_engine_tracked` registers into,
    /// so the queue can kill it without reaching into the runner.
    pub child: Mutex<Option<std::process::Child>>,
    clock: Arc<dyn Clock>,
}

impl RunControl {
    pub fn new(clock: Arc<dyn Clock>, generation: u64) -> Self {
        let now = clock.now_ms();
        RunControl {
            reason: AtomicU8::new(REASON_RUN),
            last_progress_ms: AtomicU64::new(now),
            finished: std::sync::atomic::AtomicBool::new(false),
            generation,
            child: Mutex::new(None),
            clock,
        }
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// The engine run returned; the watchdog should stop watching.
    pub fn finish(&self) {
        self.finished.store(true, Ordering::SeqCst);
    }

    pub fn is_finished(&self) -> bool {
        self.finished.load(Ordering::SeqCst)
    }

    pub fn request(&self, reason: u8) {
        self.reason.store(reason, Ordering::SeqCst);
    }

    pub fn reason(&self) -> u8 {
        self.reason.load(Ordering::SeqCst)
    }

    /// Record engine output as fresh (stall-window reset).
    pub fn touch(&self) {
        self.last_progress_ms
            .store(self.clock.now_ms(), Ordering::SeqCst);
    }

    pub fn last_progress(&self) -> u64 {
        self.last_progress_ms.load(Ordering::SeqCst)
    }

    /// Kill the current child in place; `run_engine_tracked` reaps it.
    /// A no-op when the run has already ended.
    pub fn kill_child(&self) {
        if let Ok(mut guard) = self.child.lock()
            && let Some(child) = guard.as_mut()
        {
            let _ = child.kill();
        }
    }
}

/// Everything one engine attempt needs. `key` is the job id — the fake
/// runner in tests keys its scripts on it; the real runner ignores it.
pub struct RunRequest {
    #[allow(dead_code)] // read by the test fake only
    pub key: String,
    pub engine_path: PathBuf,
    pub engine_dir: Option<PathBuf>,
    pub args: Vec<String>,
}

pub struct RunOutcome {
    pub ok: bool,
    pub stderr_tail: String,
}

/// One engine attempt: stream output lines into `on_line`, return when
/// the process exits OR the control was stopped (the run is expected to
/// notice the killed child and return promptly).
pub trait Runner: Send + Sync + 'static {
    fn run(
        &self,
        req: &RunRequest,
        on_line: &mut (dyn FnMut(&str) + Send),
        ctl: &RunControl,
    ) -> std::io::Result<RunOutcome>;
}

/// The real engine runner: one `yt-dlp` subprocess per attempt via
/// `run_engine_tracked`, with the bundled tools' directory prepended to
/// `PATH` exactly like the legacy single-download path does.
pub struct RealRunner;

impl Runner for RealRunner {
    fn run(
        &self,
        req: &RunRequest,
        on_line: &mut (dyn FnMut(&str) + Send),
        ctl: &RunControl,
    ) -> std::io::Result<RunOutcome> {
        let mut cmd = std::process::Command::new(&req.engine_path);
        cmd.args(&req.args);
        if let Some(p) = crate::path_env_with(req.engine_dir.as_deref()) {
            cmd.env("PATH", p);
        }
        // `run_engine_tracked` is generic over `F: FnMut(&str) + Send`; the
        // concrete F here is `&mut (dyn FnMut(&str) + Send)`, which needs a
        // mutable reborrow through a mutable binding
        let mut cb: &mut (dyn FnMut(&str) + Send) = on_line;
        let result = crate::downloader::run_engine_tracked(&mut cmd, &mut cb, &ctl.child);
        result.map(|r| RunOutcome {
            ok: r.ok,
            stderr_tail: r.stderr_tail,
        })
    }
}
