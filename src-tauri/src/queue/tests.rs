//! The queue's state-machine tests: every rule of §6.5 plus the per-job
//! checks, driven through a fake host, a virtual clock and a scripted
//! fake runner — no real engine, no network, no real waiting.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::*;
use crate::history::HistoryEntry;
use crate::platform::Platform;
use crate::settings::Settings;
use crate::DownloadOptions;
use runner::{Clock, RunControl, RunRequest, RunOutcome, Runner};

// ---------------------------------------------------------------------------
// Fakes
// ---------------------------------------------------------------------------

/// Virtual clock: `sleep_ms` advances time instead of blocking, so the
/// 15 s/60 s backoffs and the 180 s stall timeout run in microseconds.
struct FakeClock(Mutex<u64>);

impl Clock for FakeClock {
    fn now_ms(&self) -> u64 {
        *lock(&self.0)
    }
    fn sleep_ms(&self, ms: u64) {
        {
            let mut g = lock(&self.0);
            *g += ms;
        }
        // a short REAL sleep keeps spinning watch/hang loops from burning
        // the CPU while virtual time races ahead
        std::thread::sleep(Duration::from_millis(1));
    }
}

struct FakeHost {
    folder: PathBuf,
    settings: Mutex<Settings>,
    meta: Mutex<Option<Meta>>,
    folder_ok: AtomicBool,
    free: Mutex<Option<u64>>,
    engine_age: AtomicU64,
    events: Mutex<Vec<QueueEvent>>,
    saves: Mutex<Vec<Vec<Job>>>,
    history: Mutex<Vec<HistoryEntry>>,
    loaded: Mutex<Vec<Job>>,
}

impl Host for FakeHost {
    fn settings(&self) -> Settings {
        let s = lock(&self.settings);
        s.clone()
    }
    fn engine(&self) -> Option<(std::path::PathBuf, Option<std::path::PathBuf>)> {
        Some((PathBuf::from("/fake/yt-dlp"), None))
    }
    fn engine_age_days(&self) -> u64 {
        self.engine_age.load(Ordering::SeqCst)
    }
    fn probe_metadata(
        &self,
        _url: &str,
        _platform: Platform,
        _cookie_file: Option<String>,
        _cookie_browser: bool,
        _proxy_addr: Option<String>,
        _impersonate: bool,
        _request_id: &str,
    ) -> Option<Meta> {
        lock(&self.meta).clone()
    }
    fn cancel_metadata(&self, _request_id: &str) {}
    fn download_folder(&self) -> std::path::PathBuf {
        self.folder.clone()
    }
    fn folder_writable(&self) -> Result<(), String> {
        if self.folder_ok.load(Ordering::SeqCst) {
            Ok(())
        } else {
            Err("folder_not_writable".to_string())
        }
    }
    fn free_bytes(&self) -> Option<u64> {
        *lock(&self.free)
    }
    fn emit(&self, ev: QueueEvent) {
        lock(&self.events).push(ev);
    }
    fn write_history(&self, entry: HistoryEntry) {
        lock(&self.history).push(entry);
    }
    fn save_queue(&self, jobs: &[Job]) {
        lock(&self.saves).push(jobs.to_vec());
    }
    fn load_queue(&self) -> Vec<Job> {
        lock(&self.loaded).clone()
    }
}

/// One scripted engine attempt. Scripts are keyed by the job's URL (the
/// args carry it), so tests program them BEFORE adding — no race with
/// the worker thread.
enum Step {
    Line(String),
    Sleep(u64),
    Ok,
    Fail(String),
    Hang,
}

struct FakeRunner {
    clock: Arc<dyn Clock>,
    scripts: Mutex<HashMap<String, Vec<Vec<Step>>>>,
    /// Every run()'s argv, in order — the cookie-chain tests read it.
    seen_args: Mutex<Vec<Vec<String>>>,
}

impl FakeRunner {
    fn program(&self, url: &str, attempts: Vec<Vec<Step>>) {
        lock(&self.scripts).insert(url.to_string(), attempts);
    }
}

impl Runner for FakeRunner {
    fn run(
        &self,
        req: &RunRequest,
        on_line: &mut (dyn FnMut(&str) + Send),
        ctl: &RunControl,
    ) -> std::io::Result<RunOutcome> {
        lock(&self.seen_args).push(req.args.clone());
        // the URL is the first http-shaped argv entry
        let key = req
            .args
            .iter()
            .find(|a| a.starts_with("http://") || a.starts_with("https://"))
            .cloned()
            .unwrap_or_default();
        let script = lock(&self.scripts).get_mut(&key).and_then(|v| {
            if v.is_empty() {
                None
            } else {
                Some(v.remove(0))
            }
        });
        let Some(script) = script else {
            // unscripted attempts hang like a stalled engine would
            loop {
                self.clock.sleep_ms(250);
                if ctl.reason() != runner::REASON_RUN {
                    return Ok(RunOutcome { ok: false, stderr_tail: String::new() });
                }
            }
        };
        for step in script {
            match step {
                Step::Line(line) => on_line(&line),
                Step::Sleep(ms) => self.clock.sleep_ms(ms),
                Step::Ok => return Ok(RunOutcome { ok: true, stderr_tail: String::new() }),
                Step::Fail(tail) => return Ok(RunOutcome { ok: false, stderr_tail: tail }),
                Step::Hang => loop {
                    self.clock.sleep_ms(250);
                    if ctl.reason() != runner::REASON_RUN {
                        return Ok(RunOutcome { ok: false, stderr_tail: String::new() });
                    }
                },
            }
        }
        Ok(RunOutcome { ok: true, stderr_tail: String::new() })
    }
}

// ---------------------------------------------------------------------------
// Harness
// ---------------------------------------------------------------------------

struct Harness {
    queue: Arc<Queue>,
    host: Arc<FakeHost>,
    clock: Arc<FakeClock>,
    runner: Arc<FakeRunner>,
    dir: PathBuf,
}

impl Drop for Harness {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

const PROGRESS: &str = "[download]  45.2% of  10.34MiB at  5.60MiB/s ETA 00:02";
const YT_URL: &str = "https://www.youtube.com/watch?v=abc123";
const YT_URL2: &str = "https://www.youtube.com/watch?v=def456";
const VK_URL: &str = "https://vk.com/video-123_456";
const ERR_NETWORK: &str = "ERROR: Unable to download webpage: Connection refused";
const ERR_RATE: &str = "ERROR: HTTP Error 429: Too Many Requests";
const ERR_AUTH: &str = "ERROR: Sign in to confirm you're not a bot";

fn harness() -> Harness {
    let dir = std::env::temp_dir().join(format!(
        "winch-queue-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let host = Arc::new(FakeHost {
        folder: dir.clone(),
        settings: Mutex::new(Settings::default()),
        meta: Mutex::new(None),
        folder_ok: AtomicBool::new(true),
        free: Mutex::new(None),
        engine_age: AtomicU64::new(0),
        events: Mutex::new(Vec::new()),
        saves: Mutex::new(Vec::new()),
        history: Mutex::new(Vec::new()),
        loaded: Mutex::new(Vec::new()),
    });
    let clock = Arc::new(FakeClock(Mutex::new(1_000_000)));
    let runner = Arc::new(FakeRunner { clock: Arc::clone(&clock) as Arc<dyn Clock>, scripts: Mutex::new(HashMap::new()), seen_args: Mutex::new(Vec::new()) });
    let queue = Queue::new(Arc::clone(&host) as Arc<dyn Host>, Arc::clone(&clock) as Arc<dyn Clock>, Arc::clone(&runner) as Arc<dyn Runner>);
    Harness { queue, host, clock, runner, dir }
}

impl Harness {
    fn tweak(&self, f: impl FnOnce(&mut Settings)) {
        let mut s = lock(&self.host.settings);
        f(&mut s);
    }

    fn add(&self, url: &str) -> String {
        let snap = self.queue.add_to_queue(url.to_string(), DownloadOptions::default());
        snap.jobs.last().unwrap().id.clone()
    }

    fn program(&self, url: &str, attempts: Vec<Vec<Step>>) {
        self.runner.program(url, attempts);
    }

    fn snapshot(&self) -> QueueSnapshot {
        self.queue.get_queue()
    }

    fn job(&self, id: &str) -> Job {
        self.snapshot()
            .jobs
            .into_iter()
            .find(|j| j.id == id)
            .unwrap_or_else(|| panic!("job {id} gone"))
    }

    fn wait(&self, f: impl Fn(&QueueSnapshot) -> bool) -> bool {
        // a bound, not an assertion: a passing case returns as soon as the
        // predicate holds; 2 s was too tight for the stall path on a loaded
        // macOS runner (run 48973848976, "class stall: terminal or
        // retry-wait reached")
        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline {
            if f(&self.snapshot()) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        false
    }

    fn wait_state(&self, id: &str, state: JobState) -> bool {
        self.wait(|s| s.jobs.iter().any(|j| j.id == id && j.state == state))
    }

    /// The narrative log lines, with the job ids they were keyed to.
    fn logs(&self) -> Vec<(String, String)> {
        lock(&self.host.events)
            .iter()
            .filter_map(|e| match e {
                QueueEvent::Log { id, line, .. } => Some((id.clone(), line.clone())),
                _ => None,
            })
            .collect()
    }

    fn job_events(&self) -> Vec<Job> {
        lock(&self.host.events)
            .iter()
            .filter_map(|e| match e {
                QueueEvent::Job(j) => Some(j.clone()),
                _ => None,
            })
            .collect()
    }

    fn advance_ms(&self, ms: u64) {
        self.clock.sleep_ms(ms);
    }
}

fn meta(title: &str, estimated: Option<u64>, live: bool) -> Meta {
    Meta {
        title: Some(title.to_string()),
        channel: None,
        estimated_bytes: estimated,
        is_live: live,
        upload_date: None,
        video_id: None,
        thumbnail: None,
        duration_secs: None,
    }
}

// #60: the job's output base is the sanitized metadata title, not the URL.
#[test]
fn metadata_title_drives_the_output_base() {
    let h = harness();
    *lock(&h.host.meta) = Some(Meta {
        title: Some("My: Video / Title".to_string()),
        ..meta("", None, false)
    });
    h.program(YT_URL, vec![vec![Step::Hang]]);
    let id = h.add(YT_URL);
    assert!(h.wait_state(&id, JobState::Downloading), "job starts");
    let base = h.job(&id).output_base.unwrap();
    let stem = std::path::Path::new(&base)
        .file_name()
        .unwrap()
        .to_string_lossy();
    assert_eq!(stem, crate::filenames::sanitize("My: Video / Title"));
    assert!(!stem.contains("https_"), "the URL fallback must not name the file");
}

// #64: two Instagram profile videos share one metadata title; the second
// job must see the first file inside the platform subfolder and pick the
// next Chrome-style number instead of overwriting it.
#[test]
fn duplicate_title_gets_next_chrome_number_in_subfolder() {
    let h = harness();
    let sub = h.dir.join("Instagram");
    std::fs::create_dir_all(&sub).unwrap();
    std::fs::write(sub.join("Video by maksimlebedevml.mp4"), b"first").unwrap();
    std::fs::write(sub.join("Video by maksimlebedevml (1).mp4"), b"second").unwrap();
    *lock(&h.host.meta) = Some(meta("Video by maksimlebedevml", None, false));
    let url = "https://www.instagram.com/p/dup1/";
    h.program(url, vec![vec![Step::Hang]]);
    let id = h.add(url);
    assert!(h.wait_state(&id, JobState::Downloading), "job starts");
    let base = h.job(&id).output_base.unwrap();
    let path = std::path::Path::new(&base);
    assert_eq!(
        path.file_name().unwrap().to_string_lossy(),
        "Video by maksimlebedevml (2)"
    );
    assert_eq!(path.parent().unwrap().file_name().unwrap().to_string_lossy(), "Instagram");
    assert_eq!(std::fs::read(sub.join("Video by maksimlebedevml.mp4")).unwrap(), b"first");
}

// #59: metadata's title and thumbnail reach the job row (the queue's
// thumbnail door then fetches the cover through the allowlist).
#[test]
fn metadata_title_and_thumbnail_reach_the_job() {
    let h = harness();
    *lock(&h.host.meta) = Some(Meta {
        title: Some("A Real Title".to_string()),
        thumbnail: Some("https://i.ytimg.com/vi/z_NSw3aLWwk/hqdefault.jpg".to_string()),
        video_id: Some("z_NSw3aLWwk".to_string()),
        ..meta("", None, false)
    });
    h.program(YT_URL, vec![vec![Step::Hang]]);
    let id = h.add(YT_URL);
    assert!(h.wait_state(&id, JobState::Downloading), "job starts");
    let job = h.job(&id);
    assert_eq!(job.title.as_deref(), Some("A Real Title"));
    assert_eq!(
        job.thumbnail_url.as_deref(),
        Some("https://i.ytimg.com/vi/z_NSw3aLWwk/hqdefault.jpg")
    );
}

// H-1: a paused job writes nothing — only completed and failed jobs do.
#[test]
fn paused_jobs_never_write_history() {
    let h = harness();
    h.program(YT_URL, vec![vec![Step::Hang]]);
    let id = h.add(YT_URL);
    assert!(h.wait_state(&id, JobState::Downloading));
    h.queue.pause_job(&id).unwrap();
    assert!(h.wait_state(&id, JobState::Paused));
    assert!(
        h.host.history.lock().unwrap().is_empty(),
        "H-1: no history for a paused job"
    );
}

/// Poll a specific queue (the recovery test drives a second Queue over
/// the same host, so `harness::wait` on the harness queue won't do).
fn wait_on(queue: &Queue, ms: u64, f: impl Fn(&QueueSnapshot) -> bool) -> bool {
    let deadline = Instant::now() + Duration::from_millis(ms);
    while Instant::now() < deadline {
        if f(&queue.get_queue()) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    false
}

// ---------------------------------------------------------------------------
// The state machine
// ---------------------------------------------------------------------------

/// The legal edges, written independently of `legal_transition` so the
/// table test actually pins the contract.
const EXPECTED_EDGES: &[(JobState, &[JobState])] = &[
    (JobState::Queued, &[JobState::Preparing, JobState::Paused, JobState::Cancelled]),
    (
        JobState::Preparing,
        &[JobState::Downloading, JobState::Queued, JobState::Paused, JobState::Failed, JobState::Cancelled],
    ),
    (
        JobState::Downloading,
        &[JobState::Postprocessing, JobState::Paused, JobState::Failed, JobState::Completed, JobState::Cancelled],
    ),
    (
        JobState::Postprocessing,
        &[JobState::Paused, JobState::Failed, JobState::Completed, JobState::Cancelled],
    ),
    (JobState::Paused, &[JobState::Queued, JobState::Cancelled]),
    (JobState::Failed, &[JobState::Queued]),
    (JobState::Completed, &[]),
    (JobState::Cancelled, &[]),
];

#[test]
fn legal_transition_table_matches_the_contract() {
    let all = [
        JobState::Queued,
        JobState::Preparing,
        JobState::Downloading,
        JobState::Postprocessing,
        JobState::Paused,
        JobState::Completed,
        JobState::Failed,
        JobState::Cancelled,
    ];
    for (from, allowed) in EXPECTED_EDGES {
        for to in all {
            assert_eq!(
                legal_transition(*from, to),
                allowed.contains(&to),
                "{:?} → {:?} disagrees with the contract table",
                from,
                to
            );
        }
    }
}

#[test]
fn commands_reject_illegal_transitions() {
    let h = harness();
    // a job that completes, and a job that fails
    h.program(YT_URL, vec![vec![Step::Ok]]);
    h.program(YT_URL2, vec![vec![Step::Fail(ERR_AUTH.to_string())], vec![Step::Fail(ERR_AUTH.to_string())]]);
    let done = h.add(YT_URL);
    let failed = h.add(YT_URL2);
    assert!(h.wait_state(&done, JobState::Completed), "first job must complete");
    assert!(h.wait_state(&failed, JobState::Failed), "second job must fail (state {:?} hold {:?} block {:?})", h.job(&failed).state, h.job(&failed).hold_reason, h.job(&failed).block);

    // pause/cancel/resume/retry on terminal states are rejected
    assert!(h.queue.pause_job(&done).is_err(), "pause on completed is illegal");
    assert!(h.queue.cancel_job(&done).is_err(), "cancel on completed is illegal");
    assert!(h.queue.resume_job(&done, false).is_err(), "resume on completed is illegal");
    assert!(h.queue.retry_job(&done).is_err(), "retry on completed is illegal");
    assert!(h.queue.cancel_job(&failed).is_err(), "cancel on failed is illegal");
    assert!(h.queue.resume_job(&failed, false).is_err(), "resume on failed is illegal");

    // retry only re-queues failed jobs; dismiss only takes finished ones
    let queued = h.add(VK_URL);
    assert!(h.queue.retry_job(&queued).is_err(), "retry on queued is illegal");
    assert!(h.queue.dismiss_job(&queued).is_err(), "dismiss on unfinished is illegal");
    assert!(h.queue.restart_job(&queued).is_err(), "restart on queued is illegal");
    h.queue.pause_job(&queued).unwrap();
    // legal cases: dismiss on finished, retry on failed
    assert!(h.queue.dismiss_job(&done).is_ok(), "dismiss on finished is legal");
    assert!(h.queue.retry_job(&failed).is_ok(), "retry on failed is legal");
    h.queue.pause_job(&failed).unwrap();
}

#[test]
fn a_job_flows_through_the_whole_machine() {
    let h = harness();
    // positive: full happy path including the postprocessing hop; negative
    // case lives in `commands_reject_illegal_transitions`
    h.program(
        YT_URL,
        vec![vec![
            Step::Line(PROGRESS.to_string()),
            Step::Line("[Merger] Merging formats into \"video.mp4\"".to_string()),
            Step::Line("/tmp/winch/The Video.mp4".to_string()),
            Step::Ok,
        ]],
    );
    let id = h.add(YT_URL);
    assert!(h.wait_state(&id, JobState::Completed), "job must complete");
    let states: Vec<&str> = h
        .job_events()
        .iter()
        .filter(|j| j.id == id)
        .map(|j| j.state.as_str())
        .collect();
    assert!(states.contains(&"preparing"), "visited preparing: {states:?}");
    assert!(states.contains(&"downloading"), "visited downloading: {states:?}");
    assert!(states.contains(&"postprocessing"), "merge narrative flipped to postprocessing: {states:?}");
    let job = h.job(&id);
    assert_eq!(job.pct, Some(45.2));
    assert_eq!(job.file_path, Some("/tmp/winch/The Video.mp4".to_string()));
}

// ---------------------------------------------------------------------------
// Add (Q-1/Q-2)
// ---------------------------------------------------------------------------

#[test]
fn the_same_link_can_be_added_twice() {
    let h = harness();
    h.program(YT_URL, vec![vec![Step::Ok], vec![Step::Ok]]);
    let a = h.add(YT_URL);
    let b = h.add(YT_URL);
    assert_ne!(a, b);
    assert!(h.wait_state(&a, JobState::Completed) && h.wait_state(&b, JobState::Completed));
    assert_eq!(h.snapshot().jobs.len(), 2, "both jobs stay listed");
}

#[test]
fn a_playlist_becomes_one_batch() {
    let h = harness();
    *lock(&h.host.meta) = Some(meta("My Playlist", None, false));
    let snap = h
        .queue
        .add_playlist(
            "https://www.youtube.com/playlist?list=PL1".to_string(),
            vec!["aaaaaaaaaaa".to_string(), "bbbbbbbbbbb".to_string(), "ccccccccccc".to_string()],
            DownloadOptions::default(),
        )
        .unwrap();
    assert_eq!(snap.jobs.len(), 3);
    let batch_ids: Vec<&str> = snap.jobs.iter().map(|j| j.batch.as_ref().unwrap().id.as_str()).collect();
    assert_eq!(batch_ids[0], batch_ids[1], "one batch id");
    assert_eq!(batch_ids[1], batch_ids[2], "one batch id");
    for (i, job) in snap.jobs.iter().enumerate() {
        let batch = job.batch.as_ref().unwrap();
        assert_eq!(batch.total, 3);
        assert_eq!(batch.index, i as u32 + 1);
        assert_eq!(batch.title, "My Playlist");
    }
    assert_eq!(
        snap.jobs[1].url,
        "https://www.youtube.com/watch?v=bbbbbbbbbbb",
        "entry ids become watch urls"
    );
}

// ---------------------------------------------------------------------------
// Scheduler (Q-3)
// ---------------------------------------------------------------------------

#[test]
fn dispatch_is_first_in_first_out() {
    let h = harness();
    h.tweak(|s| s.parallel_downloads = 1);
    h.program(VK_URL, vec![vec![Step::Ok]]);
    h.program(YT_URL, vec![vec![Step::Ok]]);
    h.program(YT_URL2, vec![vec![Step::Ok]]);
    let a = h.add(VK_URL);
    let b = h.add(YT_URL);
    let c = h.add(YT_URL2);
    assert!(h.wait_state(&a, JobState::Completed), "first job runs first");
    assert!(h.wait_state(&b, JobState::Completed), "second job runs second");
    assert!(h.wait_state(&c, JobState::Completed), "third job runs third");
    let order: Vec<String> = h
        .job_events()
        .into_iter()
        .filter(|j| j.state == JobState::Preparing)
        .map(|j| j.id)
        .collect();
    assert_eq!(order, vec![a, b, c], "dispatch order must be FIFO");
}

#[test]
fn the_concurrency_limit_holds_extra_jobs() {
    let h = harness();
    h.tweak(|s| s.parallel_downloads = 2);
    h.program(YT_URL, vec![vec![Step::Hang]]);
    h.program(VK_URL, vec![vec![Step::Hang]]);
    h.program(YT_URL2, vec![vec![Step::Hang]]);
    h.program("https://rutube.ru/video/abc/", vec![vec![Step::Hang]]);
    let a = h.add(YT_URL);
    let b = h.add(VK_URL);
    let c = h.add(YT_URL2);
    let d = h.add("https://rutube.ru/video/abc/");
    h.queue.tick();
    assert!(
        h.wait(|s| s
            .jobs
            .iter()
            .filter(|j| j.state.is_active())
            .count()
            == 2),
        "exactly two jobs may be active"
    );
    let snap = h.snapshot();
    let active: Vec<&str> = snap.jobs.iter().filter(|j| j.state.is_active()).map(|j| j.id.as_str()).collect();
    assert!(active.contains(&a.as_str()) && active.contains(&b.as_str()), "FIFO picks the first two");
    for id in [&c, &d] {
        let job = h.job(id);
        assert_eq!(job.state, JobState::Queued, "later jobs wait");
    }
    for id in [&a, &b, &c, &d] {
        h.queue.pause_job(id).unwrap();
    }
}

#[test]
fn the_per_platform_limit_holds_with_a_reason() {
    let h = harness();
    h.tweak(|s| {
        s.parallel_downloads = 5;
        s.parallel_per_platform = 1;
    });
    h.program(YT_URL, vec![vec![Step::Hang]]);
    h.program(YT_URL2, vec![vec![Step::Hang]]);
    h.program(VK_URL, vec![vec![Step::Hang]]);
    let a = h.add(YT_URL);
    let b = h.add(YT_URL2);
    let c = h.add(VK_URL);
    h.queue.tick();
    assert!(
        h.wait(|s| s.jobs.iter().filter(|j| j.state.is_active()).count() == 2),
        "two different platforms may run together"
    );
    let waiting = h.job(&b);
    assert_eq!(waiting.state, JobState::Queued);
    assert_eq!(
        waiting.hold_reason.as_deref(),
        Some(HOLD_WAITING_PLATFORM),
        "held back with the waiting-for-platform reason"
    );
    assert_eq!(waiting.platform_str(), "youtube", "…for another YouTube download");
    assert!(h.job(&c).state.is_active(), "the vk job is not held back");
    let _ = a;
    for id in [&a, &b, &c] {
        h.queue.pause_job(id).unwrap();
    }
}

// ---------------------------------------------------------------------------
// Pause / resume / cancel / restart (Q-4…Q-7, N-5)
// ---------------------------------------------------------------------------

fn write_partial(base: &str) -> PathBuf {
    let p = PathBuf::from(format!("{base}.mp4.part"));
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(&p, b"partial bytes").unwrap();
    p
}

#[test]
fn pause_keeps_the_partial_files() {
    let h = harness();
    h.program(YT_URL, vec![vec![Step::Hang]]);
    let id = h.add(YT_URL);
    assert!(h.wait_state(&id, JobState::Downloading), "job starts");
    let base = h.job(&id).output_base.clone().unwrap();
    let part = write_partial(&base);
    h.queue.pause_job(&id).unwrap();
    assert!(h.wait_state(&id, JobState::Paused), "job pauses");
    assert!(part.exists(), "pause keeps partial files (Q-4/N-5)");
}

#[test]
fn resume_restarts_with_an_unknown_percentage() {
    let h = harness();
    h.program(
        YT_URL,
        vec![vec![Step::Line(PROGRESS.to_string()), Step::Hang], vec![Step::Ok]],
    );
    let id = h.add(YT_URL);
    assert!(h.wait(|s| s.jobs.iter().any(|j| j.id == id && j.pct == Some(45.2))), "progress arrives");
    h.queue.pause_job(&id).unwrap();
    assert!(h.wait_state(&id, JobState::Paused), "paused");
    h.queue.resume_job(&id, false).unwrap();
    assert!(h.wait_state(&id, JobState::Completed), "second attempt finishes");
    let evs: Vec<Option<f64>> = h
        .job_events()
        .iter()
        .filter(|j| j.id == id && j.state == JobState::Downloading)
        .map(|j| j.pct)
        .collect();
    assert!(
        evs.iter().any(|p| p.is_none()),
        "after resume the percentage is unknown until the engine reports one (Q-5)"
    );
}

#[test]
fn cancel_deletes_partials_unless_the_setting_keeps_them() {
    // default: delete
    let h = harness();
    h.program(YT_URL, vec![vec![Step::Hang]]);
    let id = h.add(YT_URL);
    assert!(h.wait_state(&id, JobState::Downloading));
    let base = h.job(&id).output_base.clone().unwrap();
    let part = write_partial(&base);
    h.queue.cancel_job(&id).unwrap();
    assert!(
        h.wait(|s| !s.jobs.iter().any(|j| j.id == id)),
        "a cancelled job disappears from the queue (Q-6)"
    );
    assert!(!part.exists(), "partial files are deleted on cancel (N-5)");

    // setting on: keep
    let h2 = harness();
    h2.tweak(|s| s.keep_partial = true);
    h2.program(YT_URL, vec![vec![Step::Hang]]);
    let id2 = h2.add(YT_URL);
    assert!(h2.wait_state(&id2, JobState::Downloading));
    let base2 = h2.job(&id2).output_base.clone().unwrap();
    let part2 = write_partial(&base2);
    h2.queue.cancel_job(&id2).unwrap();
    assert!(h2.wait(|s| !s.jobs.iter().any(|j| j.id == id2)));
    assert!(part2.exists(), "the keep-partial setting is honoured");
}

#[test]
fn restart_deletes_the_partial_files_first() {
    let h = harness();
    h.program(YT_URL, vec![vec![Step::Fail("ERROR: Video unavailable".to_string())]]);
    let id = h.add(YT_URL);
    assert!(h.wait_state(&id, JobState::Failed), "the job fails");
    let base = h.job(&id).output_base.clone().unwrap();
    let part = write_partial(&base);
    h.program(YT_URL, vec![vec![Step::Ok]]);
    h.queue.restart_job(&id).unwrap();
    assert!(!part.exists(), "restart deletes partial files (Q-7)");
    let job = h.job(&id);
    assert!(!job.state.is_terminal(), "re-queued from scratch (dispatch may already run)");
    assert!(h.wait_state(&id, JobState::Completed), "fresh attempt runs");
}

// ---------------------------------------------------------------------------
// Automatic retries (Q-8/Q-9)
// ---------------------------------------------------------------------------

#[test]
fn automatic_retries_follow_the_error_class_table() {
    // transient: network, rate_limited, stall → automatic retry
    // one Vec<Step> per ATTEMPT: the cookie chain (A-4) gives an
    // auth-shaped failure a second, cookie-less attempt by itself
    let cases: Vec<(&str, Vec<Vec<Step>>, bool)> = vec![
        ("network", vec![vec![Step::Fail(ERR_NETWORK.to_string())]], true),
        ("rate_limited", vec![vec![Step::Fail(ERR_RATE.to_string())]], true),
        ("stall", vec![vec![Step::Hang]], true),
        // everything else fails for good
        (
            "auth_required",
            vec![vec![Step::Fail(ERR_AUTH.to_string())], vec![Step::Fail(ERR_AUTH.to_string())]],
            false,
        ),
        ("not_found", vec![vec![Step::Fail("ERROR: Video unavailable".to_string())]], false),
        // postprocess_failed is NOT in the "never retries" set any more —
        // §6.8 gives it exactly one automatic retry, tested right below.
        ("unknown", vec![vec![Step::Fail("ERROR: Something else entirely".to_string())]], false),
    ];
    for (class, attempts, transient) in cases {
        let h = harness();
        h.program(YT_URL, attempts);
        let id = h.add(YT_URL);
        let ok = h.wait(|s| {
            s.jobs.iter().any(|j| {
                j.id == id
                    && (j.state == JobState::Queued && j.retry_in_secs.is_some()
                        || j.state == JobState::Failed)
            })
        });
        assert!(ok, "class {class}: terminal or retry-wait reached");
        let job = h.job(&id);
        assert_eq!(job.error_class.as_deref(), Some(class), "class {class}");
        if transient {
            assert_eq!(job.state, JobState::Queued, "{class} retries automatically");
            assert_eq!(job.retry_in_secs, Some(15), "{class}: first backoff is 15 s");
            assert_eq!(job.retry_attempt, Some(2), "{class}: '2 of 3'");
            assert_eq!(job.retry_total, Some(3));
            assert!(h.host.history.lock().unwrap().is_empty(), "{class}: retrying writes no history yet");
        } else {
            assert_eq!(job.state, JobState::Failed, "{class} never retries automatically");
            assert_eq!(h.host.history.lock().unwrap().len(), 1, "{class}: failed job writes history");
        }
    }
}

#[test]
fn postprocess_failed_gets_exactly_one_retry_regardless_of_the_setting() {
    // §6.8's Auto-retry "once": one retry even with the setting at 0, and
    // only one even though more would be possible — the same 15 s first
    // delay as the transient classes (Q-8).
    let h = harness();
    h.tweak(|s| s.retries = 0);
    let conv = || vec![Step::Fail("ERROR: Conversion failed!".to_string())];
    h.program(YT_URL, vec![conv(), conv(), conv()]);
    let id = h.add(YT_URL);
    assert!(
        h.wait(|s| s.jobs.iter().any(|j| j.id == id && j.retry_in_secs.is_some())),
        "the first (and only) retry is scheduled"
    );
    let job = h.job(&id);
    assert_eq!(job.error_class.as_deref(), Some("postprocess_failed"));
    assert_eq!(job.retry_in_secs, Some(15), "same first delay as the transient classes");
    assert_eq!(job.retry_attempt, Some(2), "'2 of 2'");
    assert_eq!(job.retry_total, Some(2), "the setting's budget does not apply");
    assert!(h.host.history.lock().unwrap().is_empty(), "retrying writes no history yet");
    h.advance_ms(RETRY_FIRST_DELAY_MS);
    h.queue.tick();
    assert!(h.wait_state(&id, JobState::Failed), "the single retry exhausts");
    assert_eq!(h.host.history.lock().unwrap().len(), 1, "one history entry for the final failure");
}

#[test]
fn retry_backoff_is_15_then_60_and_exhausts() {
    let h = harness();
    h.tweak(|s| s.retries = 2);
    h.program(
        YT_URL,
        vec![
            vec![Step::Fail(ERR_NETWORK.to_string())],
            vec![Step::Fail(ERR_NETWORK.to_string())],
            vec![Step::Fail(ERR_NETWORK.to_string())],
        ],
    );
    let id = h.add(YT_URL);
    assert!(
        h.wait(|s| s.jobs.iter().any(|j| j.id == id && j.retry_in_secs == Some(15))),
        "first retry waits 15 s"
    );
    h.advance_ms(RETRY_FIRST_DELAY_MS);
    h.queue.tick();
    assert!(
        h.wait(|s| s.jobs.iter().any(|j| j.id == id && j.retry_in_secs == Some(60))),
        "second retry waits 60 s"
    );
    let job = h.job(&id);
    assert_eq!(job.retry_attempt, Some(3), "'3 of 3'");
    assert_eq!(job.retry_total, Some(3));
    h.advance_ms(RETRY_LATER_DELAY_MS);
    h.queue.tick();
    assert!(h.wait_state(&id, JobState::Failed), "budget of 2 retries exhausts into failure");
    assert_eq!(h.host.history.lock().unwrap().len(), 1, "one history entry for the final failure");
}

#[test]
fn a_stall_counts_as_transient() {
    let h = harness();
    h.tweak(|s| s.stall_timeout_secs = 1);
    h.program(YT_URL, vec![vec![Step::Hang]]);
    let id = h.add(YT_URL);
    assert!(
        h.wait(|s| s.jobs.iter().any(|j| j.id == id && j.error_class.as_deref() == Some("stall"))),
        "the watchdog detects the hang"
    );
    let job = h.job(&id);
    assert_eq!(job.state, JobState::Queued, "a stall goes through the retry rule (Q-9)");
    assert_eq!(job.retry_in_secs, Some(15));
    assert_eq!(job.retry_attempt, Some(2));
}

// ---------------------------------------------------------------------------
// History rules (H-1/E-2) and the cookie chain (A-4)
// ---------------------------------------------------------------------------

#[test]
fn cancelled_jobs_never_write_history() {
    let h = harness();
    h.program(YT_URL, vec![vec![Step::Hang]]);
    let id = h.add(YT_URL);
    assert!(h.wait_state(&id, JobState::Downloading));
    h.queue.cancel_job(&id).unwrap();
    assert!(h.wait(|s| !s.jobs.iter().any(|j| j.id == id)));
    assert!(h.host.history.lock().unwrap().is_empty(), "E-2/H-1: no history for a cancelled job");
}

#[test]
fn completed_and_failed_jobs_write_history() {
    let h = harness();
    h.program(YT_URL, vec![vec![Step::Line("/tmp/winch/ok.mp4".to_string()), Step::Ok]]);
    h.program(YT_URL2, vec![vec![Step::Fail(ERR_AUTH.to_string())], vec![Step::Fail(ERR_AUTH.to_string())]]);
    let a = h.add(YT_URL);
    let b = h.add(YT_URL2);
    assert!(h.wait_state(&a, JobState::Completed) && h.wait_state(&b, JobState::Failed));
    let history = lock(&h.host.history);
    assert_eq!(history.len(), 2);
    assert!(history.iter().any(|e| e.ok && e.file_path == Some("/tmp/winch/ok.mp4".into())));
    let failed = history.iter().find(|e| !e.ok).unwrap();
    assert_eq!(failed.error_class.as_deref(), Some("auth_required"));
    assert!(failed.preset.is_some() && failed.selector.is_some(), "PR 4/5 fields ride along");
}

#[test]
fn a_cookie_failure_retries_once_without_cookies() {
    let h = harness();
    let cookie = h.dir.join("cookies.txt");
    std::fs::write(&cookie, "localhost\tFALSE\t/\tFALSE\t0\tname\tvalue\n").unwrap();
    h.tweak(|s| {
        s.auth.youtube = crate::settings::CookieSource { mode: "file".into(), path: Some(cookie.to_string_lossy().to_string()) };
    });
    h.program(
        YT_URL,
        vec![
            vec![Step::Fail(ERR_AUTH.to_string())],
            vec![Step::Ok],
        ],
    );
    let id = h.add(YT_URL);
    assert!(h.wait_state(&id, JobState::Completed), "the second attempt succeeds without cookies");
    let logs = h.logs();
    assert!(
        logs.iter()
            .any(|(_, line)| line.contains("retrying without cookies")),
        "the chain logs its step"
    );
    assert!(
        logs.iter().all(|(logged, _)| logged == &id),
        "narrative logs are keyed to their job"
    );
}

/// Live run 2026-12-12: a fresh profile without Chrome made yt-dlp fail
/// every job with "ERROR: could not find chrome cookies database in …".
/// That family now classifies AuthRequired, so the A-4 chain must give
/// the job a second, cookie-less attempt (with a log line that says so).
const ERR_NO_STORE: &str =
    "ERROR: could not find chrome cookies database in \"/home/u/.config/google-chrome\"";

#[test]
fn a_missing_cookie_store_retries_once_without_the_browser_flag() {
    let h = harness();
    h.tweak(|s| {
        s.auth.youtube = crate::settings::CookieSource { mode: "browser".into(), path: None };
    });
    h.program(YT_URL, vec![vec![Step::Fail(ERR_NO_STORE.to_string())], vec![Step::Ok]]);
    let id = h.add(YT_URL);
    assert!(
        h.wait_state(&id, JobState::Completed),
        "the job continues without cookies and completes"
    );
    let args = lock(&h.runner.seen_args);
    assert_eq!(args.len(), 2, "exactly two attempts, no third");
    assert!(
        args[0].windows(2).any(|w| w[0] == "--cookies-from-browser" && w[1] == "chrome"),
        "attempt 1 asks for the browser store: {:?}",
        args[0]
    );
    assert!(
        !args[1].windows(2).any(|w| w[0] == "--cookies-from-browser"),
        "attempt 2 runs without the browser flag: {:?}",
        args[1]
    );
    let logs = h.logs();
    assert!(
        logs.iter().any(|(_, line)| {
            line.contains("cookie store") && line.contains("without cookies")
        }),
        "the live log explains the fallback in words: {logs:?}"
    );
    let history = lock(&h.host.history);
    assert_eq!(history.len(), 1, "the completed job writes history");
    assert!(history[0].ok);
}

#[test]
fn a_missing_store_that_fails_cookieless_fails_as_auth_required() {
    let h = harness();
    h.tweak(|s| {
        s.auth.youtube = crate::settings::CookieSource { mode: "browser".into(), path: None };
    });
    h.program(
        YT_URL,
        vec![
            vec![Step::Fail(ERR_NO_STORE.to_string())],
            vec![Step::Fail(ERR_AUTH.to_string())],
        ],
    );
    let id = h.add(YT_URL);
    assert!(h.wait_state(&id, JobState::Failed), "the cookie-less login wall fails the job");
    let args = lock(&h.runner.seen_args);
    assert_eq!(args.len(), 2, "no third attempt");
    let history = lock(&h.host.history);
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].error_class.as_deref(), Some("auth_required"));
    assert_eq!(
        history[0].error_message.as_deref(),
        Some("YouTube needs you to sign in. Add a cookies.txt file."),
        "E-1/E-4: the user reads the AuthRequired sentence"
    );
}

// ---------------------------------------------------------------------------
// Folder (N-6) and space (N-7) checks
// ---------------------------------------------------------------------------

#[test]
fn an_unwritable_folder_holds_the_whole_queue() {
    let h = harness();
    h.host.folder_ok.store(false, Ordering::SeqCst);
    h.program(YT_URL, vec![vec![Step::Ok]]);
    h.program(VK_URL, vec![vec![Step::Ok]]);
    let a = h.add(YT_URL);
    assert!(
        h.wait(|s| s.jobs.iter().any(|j| j.id == a && j.block.is_some())),
        "the job waits with a folder block instead of starting"
    );
    let b = h.add(VK_URL);
    h.queue.tick();
    let job = h.job(&a);
    assert!(matches!(job.block, Some(JobBlock::FolderNotWritable { .. })), "the job carries the folder block");
    assert_eq!(job.hold_reason.as_deref(), Some(HOLD_FOLDER));
    assert_eq!(h.snapshot().hold.as_deref(), Some(HOLD_FOLDER), "the queue-level hold is exposed");
    let other = h.job(&b);
    assert_eq!(other.block, None, "the other job is held by the queue, not failed");
    assert!(!other.held || other.state == JobState::Queued, "…and it never starts");
    assert!(h.snapshot().jobs.iter().all(|j| !j.state.is_active()), "nothing starts while the folder is unwritable");

    // the hold lifts by itself once the folder is writable again
    h.host.folder_ok.store(true, Ordering::SeqCst);
    h.queue.tick();
    assert!(h.wait_state(&a, JobState::Completed), "the blocked job starts");
    assert!(h.wait_state(&b, JobState::Completed), "and the held-back job starts too");
}

#[test]
fn a_space_shortfall_waits_and_force_continues() {
    let h = harness();
    *lock(&h.host.meta) = Some(meta("Big Video", Some(2 * 1024 * 1024 * 1024), false));
    *lock(&h.host.free) = Some(1024 * 1024 * 1024);
    h.program(YT_URL, vec![vec![Step::Ok]]);
    let id = h.add(YT_URL);
    assert!(
        h.wait(|s| s.jobs.iter().any(|j| j.id == id && j.block.is_some())),
        "the job waits instead of starting"
    );
    let job = h.job(&id);
    let JobBlock::NeedsSpace { required_bytes, free_bytes } = job.block.clone().unwrap() else {
        panic!("expected a needs-space block");
    };
    assert_eq!(required_bytes, 3 * 1024 * 1024 * 1024, "1.5× the estimate (preset converts)");
    assert_eq!(free_bytes, 1024 * 1024 * 1024);
    assert_eq!(job.state, JobState::Queued);
    assert_eq!(job.hold_reason.as_deref(), Some(HOLD_SPACE));

    // resume without force refuses; with force it proceeds (N-7)
    assert!(h.queue.resume_job(&id, false).is_err(), "plain resume stays blocked");
    h.queue.resume_job(&id, true).unwrap();
    assert!(h.wait_state(&id, JobState::Completed), "Continue anyway runs the job to the end");
    assert!(h.job(&id).space_bypassed, "the bypass survives into the run");
}

// ---------------------------------------------------------------------------
// Persistence and recovery (Q-10…Q-12)
// ---------------------------------------------------------------------------

#[test]
fn persistence_keeps_only_unfinished_jobs_and_round_trips() {
    let h = harness();
    h.program(YT_URL, vec![vec![Step::Ok]]);
    h.program(YT_URL2, vec![vec![Step::Fail(ERR_AUTH.to_string())], vec![Step::Fail(ERR_AUTH.to_string())]]);
    h.program(VK_URL, vec![vec![Step::Hang]]);
    let done = h.add(YT_URL);
    let failed = h.add(YT_URL2);
    let running = h.add(VK_URL);
    assert!(h.wait_state(&done, JobState::Completed));
    assert!(h.wait_state(&failed, JobState::Failed));
    assert!(h.wait_state(&running, JobState::Downloading));
    let waiting = h.add("https://rutube.ru/video/xyz/");
    h.queue.pause_all();

    let last = lock(&h.host.saves).last().cloned().unwrap();
    let ids: Vec<&str> = last.iter().map(|j| j.id.as_str()).collect();
    assert_eq!(ids.len(), 2, "only unfinished jobs are persisted (Q-12)");
    assert!(ids.contains(&running.as_str()) && ids.contains(&waiting.as_str()));
    assert!(!ids.contains(&done.as_str()) && !ids.contains(&failed.as_str()));

    // the snapshot survives a serde round trip intact
    let json = serde_json::to_string(&last).unwrap();
    let back: Vec<Job> = serde_json::from_str(&json).unwrap();
    assert_eq!(back.len(), last.len());
    assert_eq!(back[0].id, last[0].id);
    assert_eq!(back[0].state, last[0].state);
    for id in [&done, &failed, &running, &waiting] {
        h.queue.dismiss_job(id).ok();
    }
}

#[test]
fn recovery_maps_running_to_paused_and_waiting_to_held() {
    let h = harness();
    let mk = |id: &str, url: &str, state: JobState| {
        let mut j = Job::new(id.into(), url.into(), "video".into(), DownloadOptions::default(), Platform::Youtube, None, 1);
        j.state = state;
        j
    };
    *lock(&h.host.loaded) = vec![
        mk("j1", "https://a/1", JobState::Downloading),
        mk("j2", "https://a/2", JobState::Queued),
        mk("j3", "https://a/3", JobState::Completed),
        mk("j4", "https://a/4", JobState::Failed),
        mk("j5", "https://a/5", JobState::Paused),
    ];
    let queue = Queue::new(
        Arc::clone(&h.host) as Arc<dyn Host>,
        Arc::clone(&h.clock) as Arc<dyn Clock>,
        Arc::clone(&h.runner) as Arc<dyn Runner>,
    );
    let snap = queue.get_queue();
    assert_eq!(snap.recovered_paused, 2, "banner: 2 downloads were paused");
    assert_eq!(snap.jobs.len(), 3, "finished jobs are gone");
    let by_url = |q: &QueueSnapshot, url: &str| q.jobs.iter().find(|j| j.url == url).unwrap().clone();
    let was_running = by_url(&snap, "https://a/1");
    assert_eq!(was_running.state, JobState::Paused, "running → paused (Q-11)");
    assert_eq!(was_running.pct, None, "percentage unknown after recovery");
    let was_waiting = by_url(&snap, "https://a/2");
    assert_eq!(was_waiting.state, JobState::Queued, "waiting stays queued…");
    assert!(was_waiting.held, "…but held (Q-11)");
    assert_eq!(was_waiting.hold_reason.as_deref(), Some(HOLD_RECOVERED));

    // Q-11: nothing starts by itself
    h.host.folder_ok.store(true, Ordering::SeqCst);
    for _ in 0..3 {
        queue.tick();
        h.advance_ms(1000);
    }
    let snap = queue.get_queue();
    assert!(snap.jobs.iter().all(|j| !j.state.is_active()), "a held queue starts nothing");

    // resume_all releases; the banner count resets by restart semantics are
    // not tested here (it is a startup value), but the release must dispatch
    queue.resume_all();
    let started = wait_on(&queue, 2000, |s| {
        s.jobs.iter().any(|j| j.url == "https://a/1" && j.state == JobState::Downloading)
    });
    assert!(started, "explicit release starts downloads");
    for job in queue.get_queue().jobs {
        queue.pause_job(&job.id).ok();
    }
}

#[test]
fn quit_saves_running_jobs_as_paused_and_holds_waiting_ones() {
    let h = harness();
    h.program(YT_URL, vec![vec![Step::Hang]]);
    h.program(VK_URL, vec![vec![Step::Hang]]);
    let a = h.add(YT_URL);
    let b = h.add(VK_URL);
    assert!(h.wait_state(&a, JobState::Downloading) && h.wait_state(&b, JobState::Downloading));
    let waiting = h.add(YT_URL2);
    h.queue.shutdown_quit();
    let saves = lock(&h.host.saves);
    let last = saves.last().cloned().unwrap();
    assert_eq!(last.len(), 3, "unfinished jobs saved");
    for id in [&a, &b] {
        let job = last.iter().find(|j| j.id == *id).unwrap();
        assert_eq!(job.state, JobState::Paused, "running → paused in the saved queue (Q-10)");
    }
    let waiting_job = last.iter().find(|j| j.id == waiting).unwrap();
    assert_eq!(waiting_job.state, JobState::Queued);
    assert!(waiting_job.held, "waiting → queued-but-held in the saved queue");
    drop(saves);
    assert!(h.snapshot().jobs.iter().all(|j| j.state == JobState::Paused || j.state == JobState::Queued));
}

#[test]
fn pause_all_and_resume_all_sweep_the_queue() {
    let h = harness();
    h.program(YT_URL, vec![vec![Step::Hang]]);
    h.program(VK_URL, vec![vec![Step::Hang]]);
    h.program("https://rutube.ru/video/c1/", vec![vec![Step::Ok]]);
    let a = h.add(YT_URL);
    let b = h.add(VK_URL);
    assert!(h.wait_state(&a, JobState::Downloading));
    let c = h.add("https://rutube.ru/video/c1/");
    h.queue.pause_all();
    assert!(
        h.wait(|s| s.jobs.iter().all(|j| j.state == JobState::Paused)),
        "active and waiting jobs all pause (Q-4)"
    );
    h.queue.resume_all();
    assert!(h.wait_state(&a, JobState::Downloading), "resume_all restarts");
    assert!(h.wait_state(&c, JobState::Completed), "the waiting job starts too");
    for id in [&a, &b] {
        h.queue.pause_job(id).unwrap();
    }
}

// ---------------------------------------------------------------------------
// Bytes bookkeeping
// ---------------------------------------------------------------------------

#[test]
fn progress_bytes_are_derived_from_the_engine_line() {
    let h = harness();
    h.program(YT_URL, vec![vec![Step::Line(PROGRESS.to_string()), Step::Sleep(200), Step::Ok]]);
    let id = h.add(YT_URL);
    assert!(h.wait_state(&id, JobState::Completed));
    let job = h.job(&id);
    let expected_total = (10.34 * 1024.0 * 1024.0) as u64;
    assert_eq!(job.bytes_total, Some(expected_total));
    assert_eq!(job.bytes_done, Some((expected_total as f64 * 45.2 / 100.0) as u64));
    assert_eq!(job.speed.as_deref(), Some("5.60MiB/s"));
    assert_eq!(job.eta.as_deref(), Some("00:02"));
}

#[test]
fn history_records_the_size_of_the_file_on_disk() {
    // H-2: the entry carries the size of the finished FILE; the streamed
    // total (the source yt-dlp pulled) is only the fallback. Found live: a
    // 10 MB mp3 was recorded as 400 MB.
    let dir = std::env::temp_dir().join(format!("winch_history_size_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("song.mp3");
    std::fs::write(&file, vec![0u8; 4096]).unwrap();
    let printed = file.to_string_lossy().to_string();

    let h = harness();
    h.program(
        YT_URL,
        vec![vec![
            Step::Line(PROGRESS.to_string()),
            Step::Line(printed.clone()),
            Step::Ok,
        ]],
    );
    let id = h.add(YT_URL);
    assert!(h.wait_state(&id, JobState::Completed));
    {
        let history = h.host.history.lock().unwrap();
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].file_path.as_deref(), Some(printed.as_str()));
        assert_eq!(history[0].file_size, Some(4096), "the file's size, not the stream's");
    }

    // negative: a printed path that is not a file on disk keeps the
    // streamed total
    h.program(
        YT_URL,
        vec![vec![
            Step::Line(PROGRESS.to_string()),
            Step::Line("/tmp/winch/never-written.mp3".to_string()),
            Step::Ok,
        ]],
    );
    let id = h.add(YT_URL);
    assert!(h.wait_state(&id, JobState::Completed));
    let history = h.host.history.lock().unwrap();
    assert_eq!(history.len(), 2);
    assert_eq!(
        history[1].file_size,
        Some((10.34 * 1024.0 * 1024.0) as u64),
        "falls back to the streamed total"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
