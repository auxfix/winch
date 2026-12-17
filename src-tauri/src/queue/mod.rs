//! The persistent download queue (assignment §6.5, Q-1…Q-13): the job
//! model, the FIFO scheduler with its concurrency and per-platform
//! limits (Q-3), pause/resume/cancel/retry (Q-4…Q-7), automatic retries
//! for the transient classes with the 15 s / 60 s backoff plus exactly one
//! retry for postprocessing failures (Q-8 + §6.8), the stall
//! watchdog (Q-9), quit + recovery via `queue.json` (Q-10…Q-12), and
//! per-job events on the `download-event` channel (Q-13).
//!
//! The per-job pre-start checks built in PR 5 run inside each job: the
//! folder check (N-6 — an unwritable folder HOLDS the whole queue), the
//! space check (N-7 — the job waits with a Needs-space block and
//! `resume_job(force)` continues anyway), the live-stream refusal
//! (M-6), the per-platform cookie chain (A-4) and the stale-engine
//! update offer (E-3). History is written only when a job completes or
//! fails — never for paused or cancelled jobs (H-1).
//!
//! Two seams keep all of this testable without an engine or network:
//! [`runner::Runner`] (real yt-dlp subprocess vs scripted fake) and
//! [`runner::Clock`] (wall time vs a virtual clock). [`Host`] is the
//! third seam — everything that touches the app (settings, engine
//! resolution, metadata probe, folder/space probes, events, history,
//! persistence), so tests drive the queue through a fake host.

pub mod runner;

#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};

use crate::auth::{self, ResolvedAuth};
use crate::downloader::{
    build_args, parse_error_line, parse_final_file, parse_progress_line, DownloadMode, EngineConfig,
};
use crate::errors;
use crate::filenames;
use crate::history::HistoryEntry;
use crate::platform::{self, Platform};
use crate::presets::{self, JobPhase, Preset};
use crate::proxy;
use crate::settings::Settings;
use crate::DownloadOptions;
use runner::{Clock, RunControl, RunRequest, Runner};

/// Q-8's backoff: 15 s before the first automatic retry, 60 s after every
/// later one.
pub const RETRY_FIRST_DELAY_MS: u64 = 15_000;
pub const RETRY_LATER_DELAY_MS: u64 = 60_000;

/// §6.8: the automatic-retry budget for one failure class. The transient
/// classes (network, rate_limited, stall) follow the setting (Q-8, 0–5);
/// `postprocess_failed` gets exactly ONE, independent of the setting (the
/// table's Auto-retry "once", same 15 s first delay); everything else none.
pub fn auto_retry_budget(class: &str, transient: bool, setting: u32) -> u32 {
    if class == crate::errors::ErrorClass::PostprocessFailed.as_str() {
        1
    } else if transient {
        setting.clamp(0, 5)
    } else {
        0
    }
}

/// Q-9: the watchdog-detected stall is its own transient class (it is not
/// an engine class; `errors::classify` never produces it).
pub const STALL_CLASS: &str = "stall";
/// M-6: live streams are refused before download.
pub const LIVE_CLASS: &str = "live_stream";

/// Hold-reason keys carried on a job (the UI maps them to prose; S-5 keeps
/// user-visible text in `src/strings.ts`). `waiting_for_platform` plus the
/// job's platform renders as "waiting for another {Platform} download".
pub const HOLD_WAITING_PLATFORM: &str = "waiting_for_platform";
pub const HOLD_FOLDER: &str = "folder_not_writable";
pub const HOLD_SPACE: &str = "needs_space";
pub const HOLD_RECOVERED: &str = "recovered";

/// Mutex lock that survives poisoning (same pattern as lib.rs).
fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// The persistence file inside app-data (Q-12).
pub const QUEUE_FILE: &str = "queue.json";

// ---------------------------------------------------------------------------
// Model
// ---------------------------------------------------------------------------

/// The eight lifecycle states (§6.5). Terminal: completed, failed,
/// cancelled. `held` on a `queued` job is the "nothing starts by itself"
/// marker (Q-11), not a state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobState {
    Queued,
    Preparing,
    Downloading,
    Postprocessing,
    Paused,
    Completed,
    Failed,
    Cancelled,
}

impl JobState {
    pub fn as_str(self) -> &'static str {
        match self {
            JobState::Queued => "queued",
            JobState::Preparing => "preparing",
            JobState::Downloading => "downloading",
            JobState::Postprocessing => "postprocessing",
            JobState::Paused => "paused",
            JobState::Completed => "completed",
            JobState::Failed => "failed",
            JobState::Cancelled => "cancelled",
        }
    }

    pub fn is_terminal(self) -> bool {
        matches!(self, JobState::Completed | JobState::Failed | JobState::Cancelled)
    }

    pub fn is_active(self) -> bool {
        matches!(self, JobState::Preparing | JobState::Downloading | JobState::Postprocessing)
    }
}

/// The legal state edges. Anything else is rejected — commands on a job in
/// the wrong state return `Err` instead of corrupting the machine.
pub fn legal_transition(from: JobState, to: JobState) -> bool {
    use JobState::*;
    matches!(
        (from, to),
        (Queued, Preparing | Paused | Cancelled)
            | (Preparing, Downloading | Queued | Paused | Failed | Cancelled)
            | (Downloading, Postprocessing | Paused | Failed | Completed | Cancelled)
            | (Postprocessing, Paused | Failed | Completed | Cancelled)
            | (Paused, Queued | Cancelled)
            | (Failed, Queued)
    )
}

/// Enforce one transition; `Ok(())` when the state is unchanged.
fn set_state(job: &mut Job, to: JobState) -> Result<(), String> {
    if job.state == to {
        return Ok(());
    }
    if !legal_transition(job.state, to) {
        return Err(format!(
            "illegal transition {} → {} for job {}",
            job.state.as_str(),
            to.as_str(),
            job.id
        ));
    }
    job.state = to;
    Ok(())
}

/// Q-2: a playlist's jobs share one batch; each keeps its own
/// pause/cancel/retry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchInfo {
    pub id: String,
    pub title: String,
    pub total: u32,
    /// 1-based position inside the batch.
    pub index: u32,
}

/// N-6/N-7 blocks: the job did not start, and the data it waits on.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum JobBlock {
    FolderNotWritable { reason: String },
    NeedsSpace { required_bytes: u64, free_bytes: u64 },
}

/// One queue job (Q-1…Q-14's row). Everything needed to resume after a
/// restart is on the struct; progress fields are transient and are reset
/// on resume/retry (Q-5: never claim a percentage the engine has not
/// reported).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Job {
    pub id: String,
    pub url: String,
    /// "audio" | "video" — the legacy mode family the preset resolves in.
    pub mode: String,
    pub options: DownloadOptions,
    pub platform: Platform,
    pub title: Option<String>,
    /// H-2 metadata-pass facts carried to the history entry.
    #[serde(default)]
    pub channel: Option<String>,
    #[serde(default)]
    pub duration_secs: Option<u64>,
    #[serde(default)]
    pub thumbnail_url: Option<String>,
    pub batch: Option<BatchInfo>,
    pub state: JobState,
    pub held: bool,
    pub hold_reason: Option<String>,
    pub block: Option<JobBlock>,
    pub pct: Option<f64>,
    pub bytes_done: Option<u64>,
    pub bytes_total: Option<u64>,
    pub speed: Option<String>,
    pub eta: Option<String>,
    /// "download" | "merge" | "convert" — the engine phase the row shows.
    pub phase: Option<String>,
    pub error_class: Option<String>,
    pub error_sentence: Option<String>,
    pub error_tail: Option<String>,
    pub offer_update_engine: bool,
    /// The "saved as MKV" note when the container rescue fired (F-3).
    pub note: Option<String>,
    pub file_path: Option<String>,
    /// Absolute path prefix (no extension) the partial files hang off;
    /// `restart_job` and cancel-delete glob from it (Q-7, N-5).
    pub output_base: Option<String>,
    pub preset_label: Option<String>,
    pub selector: Option<String>,
    /// Automatic retries consumed so far (Q-8; the setting caps them).
    pub retries_used: u32,
    /// "Retrying in 12 s (2 of 3)": the attempt being waited for and the
    /// total attempt count, plus the live countdown seconds.
    pub retry_attempt: Option<u32>,
    pub retry_total: Option<u32>,
    pub retry_in_secs: Option<u64>,
    pub next_retry_at_ms: Option<u64>,
    /// A-4 chain and F-3 rescue already fired for this run?
    pub cookie_retried: bool,
    pub mkv_retried: bool,
    /// N-7: the user chose Continue-anyway; skip later space checks.
    pub space_bypassed: bool,
    pub created_at_ms: u64,
}

impl Job {
    fn new(
        id: String,
        url: String,
        mode: String,
        options: DownloadOptions,
        platform: Platform,
        batch: Option<BatchInfo>,
        now_ms: u64,
    ) -> Self {
        Job {
            id,
            url,
            mode,
            options,
            platform,
            title: None,
            channel: None,
            duration_secs: None,
            thumbnail_url: None,
            batch,
            state: JobState::Queued,
            held: false,
            hold_reason: None,
            block: None,
            pct: None,
            bytes_done: None,
            bytes_total: None,
            speed: None,
            eta: None,
            phase: None,
            error_class: None,
            error_sentence: None,
            error_tail: None,
            offer_update_engine: false,
            note: None,
            file_path: None,
            output_base: None,
            preset_label: None,
            selector: None,
            retries_used: 0,
            retry_attempt: None,
            retry_total: None,
            retry_in_secs: None,
            next_retry_at_ms: None,
            cookie_retried: false,
            mkv_retried: false,
            space_bypassed: false,
            created_at_ms: now_ms,
        }
    }
}

/// What the queue needs from the metadata pass (M-7): a `None` result is
/// normal — failures fall back to url-as-title and no size estimate.
#[derive(Debug, Clone, PartialEq)]
pub struct Meta {
    pub title: Option<String>,
    pub channel: Option<String>,
    pub estimated_bytes: Option<u64>,
    pub is_live: bool,
    pub upload_date: Option<String>,
    pub video_id: Option<String>,
    /// H-2: the cover art URL, cached into history when the job completes.
    pub thumbnail: Option<String>,
    /// H-2: media duration in seconds.
    pub duration_secs: Option<u64>,
}

/// Queue events carrying the job id (Q-13). The host maps them onto the
/// `download-event` channel. The full-row snapshot is the point: one event
/// re-renders one row, so the size difference between variants is wanted.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone)]
pub enum QueueEvent {
    /// Full row snapshot — the UI re-renders just this job.
    Job(Job),
    Removed { id: String },
    /// Narrative engine line for one job (the live log, keyed by id).
    Log { id: String, line: String, phase: String },
}

/// `get_queue`'s answer: every listed job (finished ones stay until
/// dismissed, Q-14), the recovery banner count (Q-11) and the queue-level
/// hold (N-6).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueSnapshot {
    pub jobs: Vec<Job>,
    /// N downloads were paused — Resume all (0 = no banner).
    pub recovered_paused: usize,
    /// Queue-wide hold reason key; `Some(HOLD_FOLDER)` blocks dispatch.
    pub hold: Option<String>,
}

/// The app-side seam: settings, engine, metadata probe, folder/space
/// checks, events, history and persistence. The production impl lives in
/// lib.rs; tests fake it.
pub trait Host: Send + Sync + 'static {
    fn settings(&self) -> Settings;
    fn engine(&self) -> Option<(std::path::PathBuf, Option<std::path::PathBuf>)>;
    /// E-3 input: the engine build's age in days (0 = unknown → no offer).
    fn engine_age_days(&self) -> u64;
    /// The metadata-only pass (M-2/M-7); `None` on failure/cancel/timeout.
    /// `request_id` lets a pause cancel a still-running probe.
    #[allow(clippy::too_many_arguments)]
    fn probe_metadata(
        &self,
        url: &str,
        platform: Platform,
        cookie_file: Option<String>,
        cookie_browser: bool,
        proxy_addr: Option<String>,
        impersonate: bool,
        request_id: &str,
    ) -> Option<Meta>;
    fn cancel_metadata(&self, request_id: &str);
    fn download_folder(&self) -> std::path::PathBuf;
    /// N-6: exists + writable (probe file create/delete).
    fn folder_writable(&self) -> Result<(), String>;
    /// N-7 input; `None` = unknown → proceed.
    fn free_bytes(&self) -> Option<u64>;
    fn emit(&self, ev: QueueEvent);
    fn write_history(&self, entry: HistoryEntry);
    /// Atomic write of the unfinished jobs (Q-12).
    fn save_queue(&self, jobs: &[Job]);
    /// Read `queue.json` at startup; recovery happens in the queue.
    fn load_queue(&self) -> Vec<Job>;
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Map a playlist entry id to a per-entry URL. Full URLs pass through
/// untouched; YouTube's 11-char video ids become watch URLs. Other
/// platforms have no generic per-entry URL — their preview supplies ids,
/// so a foreign id rides as a fragment (documented limitation).
fn entry_url(playlist_url: &str, platform: Platform, entry_id: &str) -> String {
    if entry_id.starts_with("http://") || entry_id.starts_with("https://") {
        return entry_id.to_string();
    }
    let looks_like_youtube_id = entry_id.len() == 11
        && entry_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if platform == Platform::Youtube && looks_like_youtube_id {
        return format!("https://www.youtube.com/watch?v={entry_id}");
    }
    format!("{playlist_url}#entry={entry_id}")
}

/// The resolved cookie argv inputs for one platform (A-2): (file, browser).
fn cookie_for(resolved: &ResolvedAuth) -> (Option<String>, bool) {
    match resolved {
        ResolvedAuth::File(path) => (Some(path.clone()), false),
        ResolvedAuth::Browser => (None, true),
        ResolvedAuth::None => (None, false),
    }
}

/// "10.34MiB" → bytes. Handles the `~` estimate marker and "X / Y" split
/// forms yt-dlp prints.
fn parse_size_bytes(text: &str) -> Option<u64> {
    let t = text.trim().trim_start_matches('~');
    let t = t.split('/').next()?.trim();
    let split = t
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(t.len());
    let value: f64 = t[..split].trim().parse().ok()?;
    let mult = match t[split..].trim().to_ascii_uppercase().as_str() {
        "" | "B" => 1.0,
        "KIB" => 1024.0,
        "MIB" => 1024.0 * 1024.0,
        "GIB" => 1024.0 * 1024.0 * 1024.0,
        "TIB" => 1024.0 * 1024.0 * 1024.0 * 1024.0,
        _ => return None,
    };
    Some((value * mult) as u64)
}

/// Total bytes from a `--newline` progress line (" 45.2% of  10.34MiB at …").
fn progress_total_bytes(line: &str) -> Option<u64> {
    let pos = line.find("% of ")?;
    let rest = &line[pos + "% of ".len()..];
    let end = rest.find(" at ").unwrap_or(rest.len());
    parse_size_bytes(&rest[..end])
}

/// Remove a job's partial artifacts (`.part`, `.part-FragN`, `.ytdl`,
/// intermediate `.fNNN…` files, `.temp`); returns how many went away.
/// Only names derived from this job's target base are touched (Q-7/N-5).
fn delete_partials(output_base: Option<&str>) -> usize {
    let Some(base) = output_base else { return 0 };
    let path = std::path::PathBuf::from(base);
    let (dir, stem) = match (path.parent(), path.file_name()) {
        (Some(dir), Some(stem)) => (dir.to_path_buf(), stem.to_string_lossy().to_string()),
        _ => return 0,
    };
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return 0;
    };
    let mut removed = 0;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with(&stem) {
            continue;
        }
        let rest = &name[stem.len()..];
        let intermediate = rest.starts_with(".f") && rest[2..].starts_with(|c: char| c.is_ascii_digit());
        let partial = name.contains(".part")
            || rest.ends_with(".ytdl")
            || name.contains(".temp")
            || intermediate;
        if partial && std::fs::remove_file(entry.path()).is_ok() {
            removed += 1;
        }
    }
    removed
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// The size of a finished file; `None` when it cannot be stat'ed (the
/// caller then keeps the streamed total).
fn file_size_on_disk(path: Option<&str>) -> Option<u64> {
    std::fs::metadata(path?).ok().map(|m| m.len())
}

/// Build the history entry for a finished job (H-1/H-2 + PR 4/5 fields +
/// the batch id).
fn history_entry_for(
    job: &Job,
    ok: bool,
    message: &str,
    file_path: Option<String>,
    class: &str,
    sentence: &str,
    tail: &str,
) -> HistoryEntry {
    let container = file_path
        .as_deref()
        .and_then(|p| p.rsplit_once('.').map(|(_, ext)| ext.to_ascii_lowercase()));
    let file_size = file_size_on_disk(file_path.as_deref()).or(job.bytes_total);
    let mut entry = HistoryEntry {
        url: job.url.clone(),
        title: job.title.clone().unwrap_or_else(|| {
            const TRUNC: usize = 80;
            if ok || message.is_empty() {
                job.url.clone()
            } else {
                message.chars().take(TRUNC).collect()
            }
        }),
        mode: job.mode.clone(),
        ok,
        ts: now_ms() as i64,
        file_path,
        error_class: None,
        error_message: None,
        engine_output: None,
        preset: job.preset_label.clone(),
        selector: job.selector.clone(),
        batch: job.batch.as_ref().map(|b| b.id.clone()),
        // --- H-2/H-10 (PR 9) ---
        id: job.id.clone(),
        platform: Some(crate::history::platform_slug(job.platform).to_string()),
        channel: job.channel.clone(),
        duration_secs: job.duration_secs,
        thumbnail_url: job.thumbnail_url.clone(),
        thumb_path: None, // filled by load() once the cache file exists
        quality: Some(
            job.options
                .resolution
                .filter(|r| *r > 0)
                .map(|r| format!("{r}p"))
                .unwrap_or_else(|| "best".to_string()),
        ),
        container,
        // H-2: the size of the FILE, not of the stream yt-dlp pulled — a
        // converting preset's source is far larger than its result (found
        // live: a 10 MB mp3 was recorded as 400 MB)
        file_size,
        status: Some(if ok { "completed" } else { "failed" }.to_string()),
        started_at_ms: Some(job.created_at_ms as i64),
        finished_at_ms: Some(now_ms() as i64),
    };
    if !ok {
        entry.failure(class, sentence, tail);
    }
    entry
}

/// Q-11/Q-12 recovery: running → paused, waiting → queued-but-held,
/// terminal jobs dropped. Returns the jobs and the paused count for the
/// UI's "N downloads were paused — Resume all" banner.
pub fn recover_jobs(jobs: Vec<Job>) -> (Vec<Job>, usize) {
    let mut out = Vec::new();
    for mut job in jobs {
        match job.state {
            JobState::Preparing | JobState::Downloading | JobState::Postprocessing => {
                job.state = JobState::Paused;
                job.pct = None;
                job.bytes_done = None;
                job.speed = None;
                job.eta = None;
                job.retry_in_secs = None;
                job.next_retry_at_ms = None;
                out.push(job);
            }
            JobState::Queued => {
                job.held = true;
                job.hold_reason = Some(HOLD_RECOVERED.to_string());
                out.push(job);
            }
            JobState::Paused => out.push(job),
            JobState::Completed | JobState::Failed | JobState::Cancelled => {}
        }
    }
    let paused = out.iter().filter(|j| j.state == JobState::Paused).count();
    (out, paused)
}

// ---------------------------------------------------------------------------
// The queue
// ---------------------------------------------------------------------------

struct Inner {
    jobs: Vec<Job>,
    /// N-6: a queue-wide hold ("Choose a download folder") — dispatch
    /// stops until the folder is writable again or the user resumes.
    hold_folder: Option<String>,
    /// Q-11 banner count from recovery.
    recovered_paused: usize,
    /// Set by `shutdown_quit`; workers stop persisting, the final save is
    /// the shutdown's own.
    quitting: bool,
}

pub struct Queue {
    inner: Mutex<Inner>,
    host: Arc<dyn Host>,
    clock: Arc<dyn Clock>,
    runner: Arc<dyn Runner>,
    /// Per-job stop channels, newest dispatch last (pause/cancel/quit
    /// reach every run of the job, stale ones included).
    controls: Mutex<HashMap<String, Vec<Arc<RunControl>>>>,
    /// The generation (dispatch number) each job's current run owns; a
    /// finishing run of an older generation must not touch the job.
    generations: Mutex<HashMap<String, u64>>,
    /// In-flight metadata probes, so a pause can cancel them.
    md_requests: Mutex<HashMap<String, String>>,
    seq: AtomicU64,
}

impl Queue {
    /// Build the queue: loads and recovers `queue.json` through the host.
    pub fn new(host: Arc<dyn Host>, clock: Arc<dyn Clock>, runner: Arc<dyn Runner>) -> Arc<Self> {
        let loaded = host.load_queue();
        let (jobs, recovered_paused) = recover_jobs(loaded);
        Arc::new(Queue {
            inner: Mutex::new(Inner {
                jobs,
                hold_folder: None,
                recovered_paused,
                quitting: false,
            }),
            host,
            clock,
            runner,
            controls: Mutex::new(HashMap::new()),
            generations: Mutex::new(HashMap::new()),
            md_requests: Mutex::new(HashMap::new()),
            seq: AtomicU64::new(0),
        })
    }

    fn next_id(&self) -> String {
        format!("job-{}-{}", now_ms(), self.seq.fetch_add(1, Ordering::Relaxed))
    }

    fn snapshot(&self) -> QueueSnapshot {
        let g = lock(&self.inner);
        QueueSnapshot {
            jobs: g.jobs.clone(),
            recovered_paused: g.recovered_paused,
            hold: g.hold_folder.as_ref().map(|_| HOLD_FOLDER.to_string()),
        }
    }

    pub fn get_queue(&self) -> QueueSnapshot {
        self.snapshot()
    }

    fn persistable(&self) -> Vec<Job> {
        lock(&self.inner)
            .jobs
            .iter()
            .filter(|j| !j.state.is_terminal())
            .cloned()
            .collect()
    }

    fn save_now(&self) {
        if lock(&self.inner).quitting {
            return;
        }
        let jobs = self.persistable();
        self.host.save_queue(&jobs);
    }

    /// Emit a job row snapshot (Q-13: one event re-renders one row).
    fn emit_job(&self, job: &Job) {
        self.host.emit(QueueEvent::Job(job.clone()));
    }

    // -- adds ---------------------------------------------------------------

    /// Q-1/M-7: adding the same link twice is allowed; metadata resolves
    /// inside the job. The new job is an explicit action, so it starts
    /// normally even in a held (recovered) queue.
    pub fn add_to_queue(self: &Arc<Self>, url: String, options: DownloadOptions) -> QueueSnapshot {
        let settings = self.host.settings();
        let mode = derive_mode(&settings, &options);
        let platform = platform::classify(&url).unwrap_or(Platform::Other);
        let job = Job::new(
            self.next_id(),
            url,
            mode,
            options,
            platform,
            None,
            self.clock.now_ms(),
        );
        {
            let mut g = lock(&self.inner);
            g.jobs.push(job.clone());
        }
        self.emit_job(&job);
        self.save_now();
        self.tick();
        self.snapshot()
    }

    /// Q-2: one job per selected entry, all under one batch. The playlist
    /// title comes from a best-effort metadata pass; a failure falls back
    /// to a generic title (the jobs are created regardless).
    pub fn add_playlist(
        self: &Arc<Self>,
        url: String,
        entry_ids: Vec<String>,
        options: DownloadOptions,
    ) -> Result<QueueSnapshot, String> {
        if entry_ids.is_empty() {
            return Err("no entries selected".into());
        }
        let platform = platform::classify(&url).unwrap_or(Platform::Other);
        let settings = self.host.settings();
        let resolved = auth::resolve(platform, &settings.auth);
        let (cookie_file, cookie_browser) = cookie_for(&resolved);
        let proxy_addr = proxy::effective(platform, &settings.proxy, &settings.proxy_overrides);
        let request_id = format!("playlist-{}", self.next_id());
        let title = self
            .host
            .probe_metadata(
                &url,
                platform,
                cookie_file,
                cookie_browser,
                proxy_addr,
                platform::profile(platform).impersonate,
                &request_id,
            )
            .and_then(|m| m.title)
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| "Playlist".to_string());
        let batch_id = self.next_id();
        let total = entry_ids.len() as u32;
        let mut created = Vec::with_capacity(entry_ids.len());
        {
            let mut g = lock(&self.inner);
            for (i, entry) in entry_ids.iter().enumerate() {
                let mode = derive_mode(&settings, &options);
                let mut job = Job::new(
                    self.next_id(),
                    entry_url(&url, platform, entry),
                    mode,
                    options.clone(),
                    platform,
                    None,
                    self.clock.now_ms(),
                );
                job.batch = Some(BatchInfo {
                    id: batch_id.clone(),
                    title: title.clone(),
                    total,
                    index: i as u32 + 1,
                });
                g.jobs.push(job.clone());
                created.push(job);
            }
        }
        for job in &created {
            self.emit_job(job);
        }
        self.save_now();
        self.tick();
        Ok(self.snapshot())
    }

    // -- pause / resume / cancel / retry ------------------------------------

    /// Q-4: pause an active job (stop the process, keep partial files) or
    /// mark a waiting one. The confirmation is the UI's business.
    pub fn pause_job(&self, id: &str) -> Result<QueueSnapshot, String> {
        let ctls: Vec<Arc<RunControl>>;
        let changed;
        {
            let mut g = lock(&self.inner);
            let Some(job) = g.jobs.iter_mut().find(|j| j.id == id) else {
                return Err(format!("no such job: {id}"));
            };
            match job.state {
                JobState::Preparing | JobState::Downloading | JobState::Postprocessing => {
                    set_state(job, JobState::Paused)?;
                    job.hold_reason = None;
                    ctls = lock(&self.controls).get(id).cloned().unwrap_or_default();
                    changed = Some(job.clone());
                }
                JobState::Queued => {
                    set_state(job, JobState::Paused)?;
                    ctls = Vec::new();
                    changed = Some(job.clone());
                }
                JobState::Paused => return Ok(self.snapshot()),
                JobState::Completed | JobState::Failed | JobState::Cancelled => {
                    return Err(format!("job {id} is already finished"));
                }
            }
        }
        for ctl in &ctls {
            ctl.request(runner::REASON_PAUSE);
            ctl.kill_child();
        }
        if let Some(request_id) = lock(&self.md_requests).remove(id) {
            self.host.cancel_metadata(&request_id);
        }
        if let Some(job) = &changed {
            self.emit_job(job);
        }
        self.save_now();
        Ok(self.snapshot())
    }

    /// Q-4/Q-5/N-7: resume restarts with the same selector; a needs-space
    /// job only goes with `force` (Continue anyway). The percentage stays
    /// unknown until the engine reports one again.
    pub fn resume_job(self: &Arc<Self>, id: &str, force: bool) -> Result<QueueSnapshot, String> {
        let changed;
        {
            let mut g = lock(&self.inner);
            let Some(job) = g.jobs.iter_mut().find(|j| j.id == id) else {
                return Err(format!("no such job: {id}"));
            };
            match job.state {
                JobState::Paused | JobState::Queued => {}
                _ => return Err(format!("job {id} cannot be resumed from {}", job.state.as_str())),
            }
            if let Some(JobBlock::NeedsSpace { required_bytes, free_bytes }) = &job.block {
                if !force {
                    return Err(filenames::format_space(*required_bytes, *free_bytes));
                }
                job.space_bypassed = true;
            }
            let release_folder_hold = job.hold_reason.as_deref() == Some(HOLD_FOLDER);
            job.block = None;
            job.held = false;
            job.hold_reason = None;
            if job.state == JobState::Paused {
                set_state(job, JobState::Queued)?;
            }
            job.pct = None;
            job.bytes_done = None;
            job.speed = None;
            job.eta = None;
            changed = Some(job.clone());
            if release_folder_hold {
                // releasing the blocked job releases the queue hold; the
                // tick re-blocks if the folder is still unwritable
                g.hold_folder = None;
            }
        }
        if let Some(job) = &changed {
            self.emit_job(job);
        }
        self.save_now();
        self.tick();
        Ok(self.snapshot())
    }

    /// Q-6: cancel removes the job and never writes history. An active job
    /// is killed and its partial files deleted unless the setting keeps
    /// them (N-5); a waiting/paused job just disappears.
    pub fn cancel_job(&self, id: &str) -> Result<QueueSnapshot, String> {
        let ctls: Vec<Arc<RunControl>>;
        let removed;
        {
            let mut g = lock(&self.inner);
            let Some(pos) = g.jobs.iter().position(|j| j.id == id) else {
                return Err(format!("no such job: {id}"));
            };
            let state = g.jobs[pos].state;
            if state.is_terminal() {
                return Err(format!("job {id} is already finished — dismiss it instead"));
            }
            if state.is_active() {
                ctls = lock(&self.controls).get(id).cloned().unwrap_or_default();
                removed = None; // the worker finalizes once the child is down
            } else {
                let job = g.jobs.remove(pos);
                // also release a queue-level folder hold this job caused
                if job.hold_reason.as_deref() == Some(HOLD_FOLDER) {
                    g.hold_folder = None;
                }
                ctls = Vec::new();
                removed = Some(job);
            }
        }
        for ctl in &ctls {
            ctl.request(runner::REASON_CANCEL);
            ctl.kill_child();
        }
        if let Some(request_id) = lock(&self.md_requests).remove(id) {
            self.host.cancel_metadata(&request_id);
        }
        if let Some(job) = &removed {
            self.host.emit(QueueEvent::Removed { id: job.id.clone() });
            self.save_now();
        }
        Ok(self.snapshot())
    }

    /// Q-7: re-queue a failed job in place, reusing its partial files.
    pub fn retry_job(self: &Arc<Self>, id: &str) -> Result<QueueSnapshot, String> {
        self.requeue(id, false)
    }

    /// Q-7: "Restart from scratch" deletes the partial files first.
    pub fn restart_job(self: &Arc<Self>, id: &str) -> Result<QueueSnapshot, String> {
        self.requeue(id, true)
    }

    fn requeue(self: &Arc<Self>, id: &str, from_scratch: bool) -> Result<QueueSnapshot, String> {
        let changed;
        {
            let mut g = lock(&self.inner);
            let Some(job) = g.jobs.iter_mut().find(|j| j.id == id) else {
                return Err(format!("no such job: {id}"));
            };
            if from_scratch {
                if job.state != JobState::Failed && job.state != JobState::Completed {
                    return Err(format!(
                        "job {id} cannot restart from {}",
                        job.state.as_str()
                    ));
                }
                delete_partials(job.output_base.as_deref());
            } else if job.state != JobState::Failed {
                return Err(format!("only a failed job can be retried: {id}"));
            }
            set_state(job, JobState::Queued)?;
            job.held = false;
            job.hold_reason = None;
            job.block = None;
            job.retries_used = 0;
            job.retry_attempt = None;
            job.retry_total = None;
            job.retry_in_secs = None;
            job.next_retry_at_ms = None;
            job.pct = None;
            job.bytes_done = None;
            job.speed = None;
            job.eta = None;
            job.error_class = None;
            job.error_sentence = None;
            job.error_tail = None;
            job.offer_update_engine = false;
            job.note = None;
            job.cookie_retried = false;
            job.mkv_retried = false;
            if from_scratch {
                job.file_path = None;
            }
            changed = Some(job.clone());
        }
        if let Some(job) = &changed {
            self.emit_job(job);
        }
        self.save_now();
        self.tick();
        Ok(self.snapshot())
    }

    /// Q-4: pause every active job and mark waiting ones.
    pub fn pause_all(&self) -> QueueSnapshot {
        let mut ctls: Vec<Arc<RunControl>> = Vec::new();
        let mut changed = Vec::new();
        {
            let mut g = lock(&self.inner);
            let ctl_map = lock(&self.controls);
            for job in g.jobs.iter_mut() {
                match job.state {
                    JobState::Preparing | JobState::Downloading | JobState::Postprocessing => {
                        let _ = set_state(job, JobState::Paused);
                        job.hold_reason = None;
                        if let Some(list) = ctl_map.get(&job.id) {
                            ctls.extend(list.iter().cloned());
                        }
                        changed.push(job.clone());
                    }
                    JobState::Queued => {
                        let _ = set_state(job, JobState::Paused);
                        changed.push(job.clone());
                    }
                    _ => {}
                }
            }
        }
        for ctl in &ctls {
            ctl.request(runner::REASON_PAUSE);
            ctl.kill_child();
        }
        for request_id in lock(&self.md_requests).values() {
            self.host.cancel_metadata(request_id);
        }
        for job in &changed {
            self.emit_job(job);
        }
        self.save_now();
        self.snapshot()
    }

    /// Q-4/Q-11: release everything held — recovered jobs, paused jobs —
    /// and let the scheduler fill up. Needs-space jobs stay blocked (they
    /// want an explicit per-job Continue anyway).
    pub fn resume_all(self: &Arc<Self>) -> QueueSnapshot {
        let mut changed = Vec::new();
        {
            let mut g = lock(&self.inner);
            g.hold_folder = None;
            for job in g.jobs.iter_mut() {
                match job.state {
                    JobState::Paused => {
                        let _ = set_state(job, JobState::Queued);
                        job.held = false;
                        job.hold_reason = None;
                        job.pct = None;
                        job.bytes_done = None;
                        job.speed = None;
                        job.eta = None;
                        changed.push(job.clone());
                    }
                    JobState::Queued if job.held => {
                        job.held = false;
                        job.hold_reason = None;
                        changed.push(job.clone());
                    }
                    _ => {}
                }
            }
        }
        for job in &changed {
            self.emit_job(job);
        }
        self.save_now();
        self.tick();
        self.snapshot()
    }

    /// Q-14: finished jobs stay listed until dismissed.
    pub fn dismiss_job(&self, id: &str) -> Result<QueueSnapshot, String> {
        {
            let mut g = lock(&self.inner);
            let Some(pos) = g.jobs.iter().position(|j| j.id == id) else {
                return Err(format!("no such job: {id}"));
            };
            if !g.jobs[pos].state.is_terminal() {
                return Err(format!("job {id} is not finished yet"));
            }
            g.jobs.remove(pos);
        }
        self.host.emit(QueueEvent::Removed { id: id.to_string() });
        self.save_now();
        Ok(self.snapshot())
    }

    // -- the scheduler (Q-3) -------------------------------------------------

    /// One scheduling pass. Runs off the UI thread (lib.rs drives it from
    /// a timer thread and the workers call it when a slot frees up).
    pub fn tick(self: &Arc<Self>) {
        let mut changed: Vec<Job> = Vec::new();
        let mut dispatches: Vec<(String, Job, Arc<RunControl>)> = Vec::new();
        {
            let mut g = lock(&self.inner);
            if g.quitting {
                return;
            }
            let settings = self.host.settings();
            let parallel = settings.parallel_downloads.clamp(1, 5) as usize;
            let per_platform = settings.parallel_per_platform.max(1) as usize;

            // N-6: the hold lifts by itself once the folder is writable again
            if g.hold_folder.is_some() && self.host.folder_writable().is_ok() {
                g.hold_folder = None;
                for job in g.jobs.iter_mut() {
                    if job.hold_reason.as_deref() == Some(HOLD_FOLDER) {
                        job.held = false;
                        job.hold_reason = None;
                        job.block = None;
                        changed.push(job.clone());
                    }
                }
            }

            let now = self.clock.now_ms();
            // Q-8: refresh the exposed countdown seconds
            for job in g.jobs.iter_mut() {
                if job.state == JobState::Queued
                    && let Some(at) = job.next_retry_at_ms
                {
                    let remaining = at.saturating_sub(now) / 1000;
                    if job.retry_in_secs != Some(remaining) {
                        job.retry_in_secs = Some(remaining);
                        changed.push(job.clone());
                    }
                }
            }

            let mut active = 0usize;
            let mut platform_active: HashMap<String, usize> = HashMap::new();
            for job in g.jobs.iter() {
                if job.state.is_active() {
                    active += 1;
                    *platform_active.entry(job.platform_str().to_string()).or_default() += 1;
                }
            }
            // N-6: a folder hold stops ALL dispatches (never fail the
            // others one by one)
            let queue_held = g.hold_folder.is_some();
            for job in g.jobs.iter_mut() {
                if queue_held || active >= parallel {
                    break;
                }
                if job.state != JobState::Queued || job.held || job.block.is_some() {
                    continue;
                }
                if job.next_retry_at_ms.is_some_and(|at| at > now) {
                    continue;
                }
                let key = job.platform_str().to_string();
                if platform_active.get(&key).copied().unwrap_or(0) >= per_platform {
                    if job.hold_reason.as_deref() != Some(HOLD_WAITING_PLATFORM) {
                        job.hold_reason = Some(HOLD_WAITING_PLATFORM.to_string());
                        changed.push(job.clone());
                    }
                    continue;
                }
                let _ = set_state(job, JobState::Preparing);
                job.hold_reason = None;
                job.retry_in_secs = None;
                job.next_retry_at_ms = None;
                *platform_active.entry(key).or_default() += 1;
                active += 1;
                let generation = {
                    let mut gens = lock(&self.generations);
                    let entry = gens.entry(job.id.clone()).or_insert(0);
                    *entry += 1;
                    *entry
                };
                let ctl = Arc::new(RunControl::new(self.clock.clone(), generation));
                lock(&self.controls).entry(job.id.clone()).or_default().push(Arc::clone(&ctl));
                dispatches.push((job.id.clone(), job.clone(), ctl));
            }
        }
        for job in &changed {
            self.emit_job(job);
        }
        if !changed.is_empty() {
            self.save_now();
        }
        for (id, job, ctl) in dispatches {
            self.host.emit(QueueEvent::Job(job.clone()));
            let queue = Arc::clone(self);
            std::thread::spawn(move || queue.worker(id, ctl));
        }
    }

    // -- worker finalizations ------------------------------------------------

    /// A superseded run (a pause raced a resume and a new run started)
    /// must not touch the job or the newer run's control.
    fn is_stale(&self, id: &str, ctl: &RunControl) -> bool {
        lock(&self.generations).get(id).copied().unwrap_or(0) != ctl.generation()
    }

    fn release_slot(self: &Arc<Self>, id: &str) {
        lock(&self.controls).remove(id);
        self.tick();
    }

    /// Clean up after any app-requested stop of an active job (E-2).
    fn finalize_stop(self: &Arc<Self>, id: &str, stop_state: JobState) {
        let job = {
            let mut g = lock(&self.inner);
            let Some(job) = g.jobs.iter_mut().find(|j| j.id == id) else {
                return;
            };
            if job.state.is_active() {
                let _ = set_state(job, stop_state);
            }
            job.clone()
        };
        if !lock(&self.inner).quitting {
            self.emit_job(&job);
            self.save_now();
        }
        self.release_slot(id);
    }

    /// Q-6/N-5: kill aftermath — delete partial files unless the setting
    /// keeps them; the job disappears and writes no history.
    fn finalize_cancel(self: &Arc<Self>, id: &str, keep_partial: bool) {
        let base = {
            let mut g = lock(&self.inner);
            let Some(pos) = g.jobs.iter().position(|j| j.id == id) else {
                self.release_slot(id);
                return;
            };
            let mut job = g.jobs.remove(pos);
            let _ = set_state(&mut job, JobState::Cancelled);
            job.output_base.clone()
        };
        if !keep_partial {
            delete_partials(base.as_deref());
        }
        self.host.emit(QueueEvent::Removed { id: id.to_string() });
        self.save_now();
        self.release_slot(id);
    }

    fn finalize_completed(self: &Arc<Self>, id: &str, file_path: Option<String>, note: Option<String>) {
        let job = {
            let mut g = lock(&self.inner);
            let Some(job) = g.jobs.iter_mut().find(|j| j.id == id) else {
                return;
            };
            if set_state(job, JobState::Completed).is_err() {
                return; // a pause/cancel/quit arrived first — the app wins (E-2)
            }
            job.file_path = file_path.clone();
            job.note = note.clone();
            job.phase = Some(JobPhase::Download.as_str().to_string());
            job.clone()
        };
        self.emit_job(&job);
        self.host.write_history(history_entry_for(
            &job, true, "", file_path, "", "", "",
        ));
        self.save_now();
        self.release_slot(id);
    }

    #[allow(clippy::too_many_arguments)]
    fn finalize_failure(
        self: &Arc<Self>,
        id: &str,
        class: &str,
        sentence: &str,
        message: &str,
        tail: &str,
        offer_update_engine: bool,
    ) {
        let job = {
            let mut g = lock(&self.inner);
            let Some(job) = g.jobs.iter_mut().find(|j| j.id == id) else {
                return;
            };
            if set_state(job, JobState::Failed).is_err() {
                return; // pause/cancel/quit arrived first — the app wins (E-2)
            }
            job.error_class = Some(class.to_string());
            job.error_sentence = Some(sentence.to_string());
            job.error_tail = Some(tail.to_string());
            job.offer_update_engine = offer_update_engine;
            job.retry_attempt = None;
            job.retry_total = None;
            job.retry_in_secs = None;
            job.next_retry_at_ms = None;
            job.clone()
        };
        self.emit_job(&job);
        self.host.write_history(history_entry_for(
            &job, false, message, job.file_path.clone(), class, sentence, tail,
        ));
        self.save_now();
        self.release_slot(id);
    }

    /// Q-10: how many jobs are not in a terminal state — the quit guard's
    /// count of unfinished work (running, waiting, paused).
    pub fn unfinished_count(&self) -> usize {
        lock(&self.inner)
            .jobs
            .iter()
            .filter(|j| !j.state.is_terminal())
            .count()
    }

    /// Q-8: schedule the next automatic retry or fail for good. The
    /// transient classes (network, rate_limited, stall) and
    /// postprocess_failed (§6.8: exactly one) get here.
    #[allow(clippy::too_many_arguments)]
    fn schedule_retry_or_fail(
        self: &Arc<Self>,
        id: &str,
        transient: bool,
        class: &str,
        sentence: &str,
        message: &str,
        tail: &str,
        offer_update_engine: bool,
        settings: &Settings,
    ) {
        let max_retries = auto_retry_budget(class, transient, settings.retries);
        let used = {
            let g = lock(&self.inner);
            g.jobs
                .iter()
                .find(|j| j.id == id)
                .map(|j| j.retries_used)
                .unwrap_or(0)
        };
        if used < max_retries {
            let attempt = used + 1;
            let delay = if attempt == 1 { RETRY_FIRST_DELAY_MS } else { RETRY_LATER_DELAY_MS };
            let job = {
                let mut g = lock(&self.inner);
                let Some(job) = g.jobs.iter_mut().find(|j| j.id == id) else {
                    return;
                };
                // two legal hops: the attempt failed, then it re-queues
                if set_state(job, JobState::Failed).is_err() {
                    return;
                }
                if set_state(job, JobState::Queued).is_err() {
                    return;
                }
                job.retries_used = attempt;
                job.retry_attempt = Some(attempt + 1);
                job.retry_total = Some(max_retries + 1);
                job.retry_in_secs = Some(delay / 1000);
                job.next_retry_at_ms = Some(self.clock.now_ms() + delay);
                job.error_class = Some(class.to_string());
                job.error_sentence = Some(sentence.to_string());
                job.error_tail = Some(tail.to_string());
                job.clone()
            };
            self.emit_job(&job);
            self.save_now();
            self.release_slot(id);
        } else {
            self.finalize_failure(id, class, sentence, message, tail, offer_update_engine);
        }
    }

    // -- live event helpers (Q-13) -------------------------------------------

    fn update_progress(
        self: &Arc<Self>,
        id: &str,
        pct: f64,
        speed: Option<String>,
        eta: Option<String>,
        total_bytes: Option<u64>,
        phase: JobPhase,
    ) {
        let job = {
            let mut g = lock(&self.inner);
            let Some(job) = g.jobs.iter_mut().find(|j| j.id == id) else {
                return;
            };
            job.pct = Some(pct);
            job.speed = speed.clone();
            job.eta = eta.clone();
            if let Some(total) = total_bytes {
                job.bytes_total = Some(total);
                job.bytes_done = Some((total as f64 * pct / 100.0) as u64);
            }
            job.phase = Some(phase.as_str().to_string());
            job.clone()
        };
        self.emit_job(&job);
    }

    /// Narrative engine lines. Merge/convert narratives flip the row into
    /// postprocessing; log lines never persist anything.
    fn push_log(self: &Arc<Self>, id: &str, line: &str, phase: JobPhase) {
        let state_changed = {
            let mut g = lock(&self.inner);
            let Some(job) = g.jobs.iter_mut().find(|j| j.id == id) else {
                return;
            };
            if phase != JobPhase::Download
                && job.state == JobState::Downloading
                && set_state(job, JobState::Postprocessing).is_ok()
            {
                job.phase = Some(phase.as_str().to_string());
                true
            } else {
                false
            }
        };
        if state_changed {
            let job = {
                let g = lock(&self.inner);
                g.jobs.iter().find(|j| j.id == id).cloned()
            };
            if let Some(job) = job {
                self.emit_job(&job);
            }
        }
        self.host.emit(QueueEvent::Log {
            id: id.to_string(),
            line: line.to_string(),
            phase: phase.as_str().to_string(),
        });
    }

    /// Q-10/Q-11: stop all children (as today's exit does) and save the
    /// queue: running → paused, waiting → queued-but-held. Workers skip
    /// their own saves after this; this is the final write.
    pub fn shutdown_quit(&self) {
        let mut ctls = Vec::new();
        {
            let mut g = lock(&self.inner);
            g.quitting = true;
            let ctl_map = lock(&self.controls);
            for job in g.jobs.iter_mut() {
                if job.state.is_active() {
                    let _ = set_state(job, JobState::Paused);
                    if let Some(c) = ctl_map.get(&job.id) {
                        ctls.push(c.clone());
                    }
                }
            }
        }
        for list in &ctls {
            for ctl in list {
                ctl.request(runner::REASON_QUIT);
                ctl.kill_child();
            }
        }
        for request_id in lock(&self.md_requests).values() {
            self.host.cancel_metadata(request_id);
        }
        let mut jobs = self.persistable();
        for job in &mut jobs {
            if job.state == JobState::Queued {
                job.held = true;
                job.hold_reason = Some(HOLD_RECOVERED.to_string());
            }
        }
        self.host.save_queue(&jobs);
    }

    // -- the worker: one job's execution --------------------------------------

    fn worker(self: &Arc<Self>, id: String, ctl: Arc<RunControl>) {
        let Some(job) = ({
            let g = lock(&self.inner);
            g.jobs.iter().find(|j| j.id == id).cloned()
        }) else {
            lock(&self.controls).remove(&id);
            return;
        };
        let settings = self.host.settings();
        let platform = job.platform;
        let profile = platform::profile(platform);
        let request_id = format!("queue-{}-{}", id, self.seq.fetch_add(1, Ordering::Relaxed));
        lock(&self.md_requests).insert(id.clone(), request_id.clone());

        // A-2/A-5: resolve the platform's cookie source; an invalid file
        // fails the job with the reason key
        let resolved = auth::resolve(platform, &settings.auth);
        let (cookie_file, cookie_browser) = cookie_for(&resolved);
        if let ResolvedAuth::File(path) = &resolved
            && let Err(problem) = auth::validate_file(path)
        {
            lock(&self.md_requests).remove(&id);
            let reason = problem.as_str().to_string();
            return self.finalize_failure(&id, &reason, &reason, &reason, "", false);
        }

        // N-6: the folder must exist and be writable, or the job does not
        // start and the WHOLE QUEUE holds (never fail them one by one)
        if let Err(reason) = self.host.folder_writable() {
            {
                let mut g = lock(&self.inner);
                if let Some(job) = g.jobs.iter_mut().find(|j| j.id == id) {
                    let _ = set_state(job, JobState::Queued);
                    job.held = true;
                    job.hold_reason = Some(HOLD_FOLDER.to_string());
                    job.block = Some(JobBlock::FolderNotWritable { reason: reason.clone() });
                }
                g.hold_folder = Some(reason);
            }
            let job = {
                let g = lock(&self.inner);
                g.jobs.iter().find(|j| j.id == id).cloned()
            };
            if let Some(job) = job {
                self.emit_job(&job);
            }
            self.save_now();
            return self.release_slot(&id);
        }

        let proxy_addr = proxy::effective(platform, &settings.proxy, &settings.proxy_overrides);
        let Some((engine_path, engine_dir)) = self.host.engine() else {
            lock(&self.md_requests).remove(&id);
            let text = "could not start engine".to_string();
            let c = errors::classify(&text, platform, errors::Phase::Launch);
            return self.finalize_failure(
                &id,
                c.class.as_str(),
                &c.sentence,
                &text,
                &text,
                false,
            );
        };

        // M-7: metadata inside the job (optional — failures use fallbacks)
        let meta = self.host.probe_metadata(
            &job.url,
            platform,
            cookie_file.clone(),
            cookie_browser,
            proxy_addr.clone(),
            profile.impersonate,
            &request_id,
        );
        lock(&self.md_requests).remove(&id);
        if self.is_stale(&id, &ctl) {
            // superseded while the metadata pass ran — the newer run owns
            // the job now (E-2)
            return;
        }
        if ctl.reason() != runner::REASON_RUN {
            return self.finalize_stop(&id, JobState::Paused);
        }
        // M-6: live streams are refused before download
        if meta.as_ref().is_some_and(|m| m.is_live) {
            let text = "Live streams aren't supported yet".to_string();
            return self.finalize_failure(&id, LIVE_CLASS, &text, &text, "", false);
        }

        let Some(preset) = crate::resolve_preset(&settings, &job.mode, job.options.preset.as_deref())
        else {
            let text = format!(
                "unknown preset: {}",
                job.options.preset.as_deref().unwrap_or("")
            );
            return self.finalize_failure(&id, errors::ErrorClass::Unknown.as_str(), &text, &text, "", false);
        };
        let fopts = crate::format_options(&settings, &job.options, preset);
        let selector = presets::selector_string(preset, &fopts);
        let format_args = presets::build_format_args(preset, &fopts);

        // N-7: disk space (1.5× when the preset converts, 1.1× otherwise);
        // a failing space check itself is ignored
        if !job.space_bypassed
            && let Some(required) =
                filenames::space_requirement(meta.as_ref().and_then(|m| m.estimated_bytes), presets::preset_converts(preset))
            && let Some(free) = self.host.free_bytes()
            && free < required
        {
            {
                let mut g = lock(&self.inner);
                if let Some(job) = g.jobs.iter_mut().find(|j| j.id == id) {
                    let _ = set_state(job, JobState::Queued);
                    job.held = true;
                    job.hold_reason = Some(HOLD_SPACE.to_string());
                    job.block = Some(JobBlock::NeedsSpace { required_bytes: required, free_bytes: free });
                }
            }
            let job = {
                let g = lock(&self.inner);
                g.jobs.iter().find(|j| j.id == id).cloned()
            };
            if let Some(job) = job {
                self.emit_job(&job);
            }
            self.save_now();
            return self.release_slot(&id);
        }

        // N-1/N-4: template → collision-free target
        let template = job
            .options
            .template
            .clone()
            .unwrap_or_else(|| settings.filename_template.clone());
        if let Err(e) = filenames::validate_template(&template) {
            return self.finalize_failure(&id, errors::ErrorClass::Unknown.as_str(), &e, &e, "", false);
        }
        let folder = self.host.download_folder();
        let quality = fopts
            .resolution
            .map(|r| format!("{r}p"))
            .unwrap_or_else(|| "best".to_string());
        let (year, date) =
            crate::upload_date_parts(meta.as_ref().and_then(|m| m.upload_date.as_deref()));
        let vars = filenames::TemplateVars {
            title: title_or_url(&job, &meta),
            channel: meta.as_ref().and_then(|m| m.channel.as_deref()).unwrap_or(""),
            platform: profile.display_name,
            quality: &quality,
            year: &year,
            date: &date,
            index: "",
            id: meta.as_ref().and_then(|m| m.video_id.as_deref()).unwrap_or(""),
        };
        let base = filenames::sanitize(&filenames::render(&template, &vars));
        let ext = match preset {
            Preset::Custom => fopts
                .custom
                .as_ref()
                .map(|c| match c.container.as_str() {
                    "mp4" => "mp4",
                    "webm" => "webm",
                    _ => "mkv",
                })
                .unwrap_or("mkv"),
            _ => preset.nominal_ext().unwrap_or("media"),
        };
        let use_subfolders = job.options.subfolders.unwrap_or(settings.subfolders);
        let subfolder = use_subfolders.then(|| filenames::subfolder(platform));
        let target_dir = match subfolder {
            Some(name) => folder.join(name),
            None => folder.clone(),
        };
        // #64: probe the folder the engine will actually write to — with
        // subfolders on that is `folder/<Platform>/`, not `folder/`.
        let target = filenames::free_target(&target_dir, &base, ext);
        let final_base = target
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or(base);
        let output = match subfolder {
            Some(name) => format!(
                "{}{}{}.%(ext)s",
                name,
                std::path::MAIN_SEPARATOR,
                final_base
            ),
            None => format!("{final_base}.%(ext)s"),
        };
        let abs_base = target_dir.join(&final_base);

        // mark the job as downloading and remember what a restart needs
        let stopped_while_preparing = {
            let mut g = lock(&self.inner);
            let mut marked = false;
            if let Some(gj) = g.jobs.iter_mut().find(|j| j.id == id) {
                if let Some(m) = meta.as_ref() {
                    if m.title.is_some() {
                        gj.title = m.title.clone();
                    }
                    gj.channel = m.channel.clone();
                    gj.duration_secs = m.duration_secs;
                    gj.thumbnail_url = m.thumbnail.clone();
                }
                gj.selector = Some(selector.clone());
                gj.preset_label = Some(preset.label().to_string());
                gj.output_base = Some(abs_base.to_string_lossy().to_string());
                marked = set_state(gj, JobState::Downloading).is_ok();
            }
            !marked
        };
        if stopped_while_preparing {
            // a pause/cancel/quit landed while preparing — the app wins (E-2)
            return self.release_slot(&id);
        }
        let job = {
            let g = lock(&self.inner);
            g.jobs.iter().find(|j| j.id == id).cloned()
        };
        let Some(job) = job else { return };
        self.emit_job(&job);
        self.save_now();

        // the attempt loop: cookie chain (A-4) + MKV rescue (F-3) inside,
        // automatic retries (Q-8) around it. Each attempt's outcome is the
        // loop's break value, so nothing dangles across iterations.
        let engine_dir_str = engine_dir.as_ref().map(|p| p.to_string_lossy().to_string());
        let mut config = EngineConfig {
            engine_path,
            engine_dir: engine_dir_str,
            save_path: Some(folder.to_string_lossy().to_string()),
            cookie_file,
            cookie_mode: Some(
                if resolved == ResolvedAuth::Browser { "browser" } else { "none" }.to_string(),
            ),
            proxy: proxy_addr,
            impersonate: profile.impersonate,
            format_args,
            output_template: Some(output),
        };
        let mut cookie_used = resolved != ResolvedAuth::None;
        let mut retried_without_cookies = false;
        let mut mkv_retried = false;
        let dmode = if job.mode == "audio" { DownloadMode::Audio } else { DownloadMode::Video };
        let stall_ms = settings.stall_timeout_secs.saturating_mul(1000);

        /// One attempt's result.
        struct Attempt {
            spawn_error: Option<String>,
            ok: bool,
            stderr_tail: String,
            last_error: Option<String>,
            final_file: Option<String>,
            stall_hit: bool,
        }

        let attempt: Attempt = 'attempts: loop {
            let args = build_args(&config, &job.url, dmode);
            let req = RunRequest {
                key: id.clone(),
                engine_path: config.engine_path.clone(),
                engine_dir: engine_dir.clone(),
                args,
            };
            ctl.touch(); // a fresh stall window for this attempt
            let last_error_slot = Arc::new(Mutex::new(None::<String>));
            let final_file_slot = Arc::new(Mutex::new(None::<String>));
            let throttle = Arc::new(Mutex::new((self.clock.now_ms().saturating_sub(60_000), f64::NEG_INFINITY)));
            let phase_slot = Arc::new(Mutex::new(JobPhase::Download));
            let queue = Arc::clone(self);
            let id2 = id.clone();
            let ctl2 = Arc::clone(&ctl);
            let clock = Arc::clone(&self.clock);
            let les = Arc::clone(&last_error_slot);
            let ffs = Arc::clone(&final_file_slot);
            let mut on_line = move |line: &str| {
                ctl2.touch();
                let phase = presets::classify_phase(line);
                *lock(&phase_slot) = phase;
                if let Some(p) = parse_progress_line(line) {
                    // Q-13: the Rust throttle — at least 100 ms or 1 % — is
                    // per job because every job runs in its own worker
                    let now = clock.now_ms();
                    let mut th = lock(&throttle);
                    if now - th.0 >= 100 || (p.pct - th.1).abs() >= 1.0 {
                        th.0 = now;
                        th.1 = p.pct;
                        drop(th);
                        let total = progress_total_bytes(line);
                        queue.update_progress(&id2, p.pct, p.speed.clone(), p.eta.clone(), total, phase);
                    }
                    return;
                }
                queue.push_log(&id2, line, phase);
                if let Some(err) = parse_error_line(line) {
                    *lock(&les) = Some(err);
                }
                if let Some(file) = parse_final_file(line) {
                    *lock(&ffs) = Some(file);
                }
            };

            // Q-9: the stall watchdog — no engine output for the timeout is
            // a transient failure; the engine's own retries stay enabled
            let wd_ctl = Arc::clone(&ctl);
            let wd_clock = Arc::clone(&self.clock);
            let watchdog = std::thread::spawn(move || loop {
                wd_clock.sleep_ms(250);
                if wd_ctl.is_finished() {
                    return;
                }
                match wd_ctl.reason() {
                    runner::REASON_RUN => {}
                    _ => return,
                }
                if wd_clock.now_ms() - wd_ctl.last_progress() > stall_ms {
                    wd_ctl.request(runner::REASON_STALL);
                    wd_ctl.kill_child();
                    return;
                }
            });

            let result = self.runner.run(&req, &mut on_line, &ctl);
            ctl.finish(); // stop the watchdog before joining it
            let _ = watchdog.join();
            if self.is_stale(&id, &ctl) {
                // a pause raced a resume and a newer run of this job
                // started — it owns the job's final state now (E-2)
                return;
            }
            let last_error = lock(&last_error_slot).take();
            let final_file = lock(&final_file_slot).take();

            let (ok, stderr_tail, spawn_error) = match result {
                Ok(r) => (r.ok, r.stderr_tail, None),
                Err(e) => (false, String::new(), Some(format!("could not start engine: {e}"))),
            };

            match ctl.reason() {
                runner::REASON_PAUSE => return self.finalize_stop(&id, JobState::Paused),
                runner::REASON_CANCEL => return self.finalize_cancel(&id, settings.keep_partial),
                runner::REASON_QUIT => return self.finalize_stop(&id, JobState::Paused),
                runner::REASON_STALL => {
                    break 'attempts Attempt {
                        spawn_error: None,
                        ok,
                        stderr_tail,
                        last_error,
                        final_file,
                        stall_hit: true,
                    };
                }
                _ => {}
            }

            // A-4: a cookie-shaped failure retries once without cookies
            if crate::downloader::should_retry_without_cookies(cookie_used, ok, &stderr_tail, platform)
                && !retried_without_cookies
            {
                retried_without_cookies = true;
                cookie_used = false;
                config.cookie_file = None;
                config.cookie_mode = Some("none".to_string());
                // the missing-store family gets its own words (live run
                // 2026-12-12): the user must learn the browser store was
                // not there, not that "cookies" generically failed
                let store_missing = crate::errors::is_cookie_store_missing(&stderr_tail);
                self.push_log(
                    &id,
                    if store_missing {
                        "Browser cookie store not found on this computer — the job continues without cookies"
                    } else {
                        "Cookies unavailable — retrying without cookies"
                    },
                    JobPhase::Download,
                );
                continue 'attempts;
            }
            // F-3: a refusing container retries once as MKV
            if !ok && !mkv_retried && presets::should_retry_mkv(ok, &stderr_tail) {
                mkv_retried = true;
                config.format_args = presets::swap_merge_to_mkv(&config.format_args);
                self.push_log(&id, "The MP4 container refused these streams — retrying as MKV", JobPhase::Merge);
                continue 'attempts;
            }
            break 'attempts Attempt {
                spawn_error,
                ok,
                stderr_tail,
                last_error,
                final_file,
                stall_hit: false,
            };
        };
        lock(&self.md_requests).remove(&id);

        if let Some(text) = attempt.spawn_error {
            let c = errors::classify(&text, platform, errors::Phase::Launch);
            return self.finalize_failure(&id, c.class.as_str(), &c.sentence, &text, &text, false);
        }
        if attempt.ok {
            let note = if mkv_retried {
                self.push_log(&id, presets::MKV_NOTE, JobPhase::Convert);
                Some(presets::MKV_NOTE.to_string())
            } else {
                None
            };
            return self.finalize_completed(&id, attempt.final_file, note);
        }

        // failure: classify once, then either schedule an automatic retry
        // (transient classes only) or fail for good
        let message = attempt.last_error.unwrap_or_else(|| "download failed".to_string());
        let stderr_tail = attempt.stderr_tail;
        let text = format!("{message}\n{stderr_tail}");
        let (class, sentence, transient, offer_update_engine) = if attempt.stall_hit {
            (
                STALL_CLASS.to_string(),
                format!("The download stalled — no data for {} s.", settings.stall_timeout_secs),
                true,
                false,
            )
        } else {
            let c = errors::classify(&text, platform, errors::Phase::Run);
            let offer = errors::offers_update_engine(c.class, self.host.engine_age_days());
            (
                c.class.as_str().to_string(),
                c.sentence.to_string(),
                matches!(c.class, errors::ErrorClass::Network | errors::ErrorClass::RateLimited),
                offer,
            )
        };
        self.schedule_retry_or_fail(
            &id,
            transient,
            &class,
            &sentence,
            &message,
            &stderr_tail,
            offer_update_engine,
            &settings,
        );
    }
}

impl Job {
    pub fn platform_str(&self) -> &'static str {
        match self.platform {
            Platform::Youtube => "youtube",
            Platform::Instagram => "instagram",
            Platform::Vk => "vk",
            Platform::Rutube => "rutube",
            Platform::Other => "other",
        }
    }
}

fn title_or_url<'a>(job: &'a Job, meta: &'a Option<Meta>) -> &'a str {
    if let Some(m) = meta
        && let Some(t) = &m.title
        && !t.is_empty()
    {
        return t;
    }
    job.url.as_str()
}

/// The legacy mode family a job resolves its preset in: audio presets are
/// "audio", everything else "video".
fn derive_mode(settings: &Settings, options: &DownloadOptions) -> String {
    let preset_id = options
        .preset
        .clone()
        .unwrap_or_else(|| settings.preset.clone());
    let audio = presets::parse_preset(&preset_id)
        .map(crate::audio_family)
        .unwrap_or(false);
    if audio { "audio" } else { "video" }.to_string()
}
