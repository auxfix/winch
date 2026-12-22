use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use auth::ResolvedAuth;
use history::{HistoryEntry, HistoryStore};
use metadata::{MetadataConfig, MetadataError, MetadataInfo, RunOutcome};
use platform::Platform;
use presets::{AudioBitrate, CustomFormat, FormatOptions, Preset};
use serde::{Deserialize, Serialize};
use settings::{Settings, SettingsStore};
use tauri::{AppHandle, Emitter, Manager, State};

mod auth;
mod downloader;
mod engine;
mod errors;
mod file_actions;
mod filenames;
mod health;
mod history;
mod metadata;
mod migrate;
mod platform;
mod presets;
mod proxy;
mod queue;
mod quit_guard;
#[cfg(test)]
mod async_gate;
mod settings;
mod thumbnail;
mod updater;

struct AppState {
    store: Arc<Mutex<SettingsStore>>,
    history: Arc<HistoryStore>,
    /// Outcome of the one-time 0.0.x data import (ran during setup, before
    /// anything read settings or history); surfaced via `migration_status`.
    migration: migrate::MigrationReport,
    /// The live download child process, kept so app exit can kill it instead
    /// of orphaning yt-dlp/ffmpeg to keep writing after the window closes.
    child: Arc<Mutex<Option<std::process::Child>>>,
    /// The persistent download queue (PR 7): scheduler, workers, recovery.
    queue: Arc<queue::Queue>,
    /// Q-10: the quit guard — off until the UI enables it, so the exit
    /// path stays exactly the pre-guard one until then.
    quit_guard: quit_guard::QuitGuard,
}

/// Mutex lock that survives poisoning: one panic under the store lock must
/// not brick every later settings/history command.
fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Queue events carry a full row on purpose (one event re-renders one
/// row); every variant is keyed by job id (Q-13).
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase", tag = "type")]
enum DownloadEvent {
    /// Full row snapshot for one job (add/pause/resume/progress/retry…).
    QueueJob { job: queue::Job },
    /// The job left the queue (cancelled or dismissed).
    QueueRemoved { id: String },
    /// Narrative engine line for one job (the live log, keyed by id).
    JobLog {
        id: String,
        line: String,
        /// F-9: the phase the line came from.
        phase: String,
    },
    /// App-level diagnostic line (no job behind it: history/queue store
    /// failures). The queue UI ignores it.
    AppLog {
        line: String,
        phase: String,
    },
    /// Startup recovery found paused downloads (Q-11's banner count).
    QueueRecovered { paused: usize },
    /// Q-10: the quit guard intercepted the window close with unfinished
    /// jobs — the UI must ask and call `confirm_quit` to really exit.
    QuitRequested { unfinished: usize },
}

const EVENT: &str = "download-event";

/// The landing site (A-10): brand.json is the source of truth; this const
/// mirrors its `website` value. `open_guide` only ever appends the cookies
/// guide path + the profile's anchor, and the opener capability in
/// `capabilities/default.json` scopes the plugin to https URLs on this host.
const WEBSITE: &str = "https://auxfix.github.io/winch-site/";

/// Default value for a WebKitGTK env knob, applied only when the user hasn't
/// set it: disabling the DMA-BUF renderer avoids the Wayland crash
/// `Gdk-Message: Error 71 (Protocol error)`, verified on real GPUs.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn env_default_if_absent(current: Option<&std::ffi::OsStr>) -> Option<&'static str> {
    current.is_none().then_some("1")
}

#[cfg(target_os = "linux")]
fn apply_linux_webkit_defaults() {
    const KEY: &str = "WEBKIT_DISABLE_DMABUF_RENDERER";
    // The DMA-BUF renderer causes the Wayland crash `Gdk-Message: Error 71
    // (Protocol error)`, verified on real GPUs. Disabling it costs rendering
    // performance on X11 and newer stacks, so only apply the fix for Wayland
    // sessions.
    let on_wayland = std::env::var_os("WAYLAND_DISPLAY").is_some();
    if on_wayland {
        let current = std::env::var_os(KEY);
        if let Some(value) = env_default_if_absent(current.as_deref()) {
            // SAFETY: called once at process start, before any threads exist
            unsafe {
                std::env::set_var(KEY, value);
            }
        }
    }
}

#[cfg(not(target_os = "linux"))]
fn apply_linux_webkit_defaults() {}

#[cfg(test)]
mod env_tests {
    use super::*;
    use std::ffi::OsStr;

    #[test]
    fn renderer_fix_applies_only_when_unset() {
        assert_eq!(env_default_if_absent(None), Some("1"));
        assert_eq!(
            env_default_if_absent(Some(OsStr::new("0"))),
            None,
            "explicit user setting must win"
        );
    }
}

#[cfg(test)]
mod start_helpers_tests {
    use super::*;

    fn settings_with_preset(id: &str) -> Settings {
        Settings { preset: id.into(), ..Settings::default() }
    }

    #[test]
    fn legacy_mode_pulls_the_remembered_preset_into_its_family() {
        let s = settings_with_preset("video-best");
        // legacy audio button keeps today's behavior even though the
        // remembered preset is a video one
        assert_eq!(resolve_preset(&s, "audio", None), Some(Preset::AudioMp3));
        assert_eq!(resolve_preset(&s, "video", None), Some(Preset::VideoBest));
        let audio = settings_with_preset("audio-m4a");
        assert_eq!(resolve_preset(&audio, "audio", None), Some(Preset::AudioM4a));
        // a remembered audio preset must not leak into a video start
        assert_eq!(resolve_preset(&audio, "video", None), Some(Preset::VideoMp4));
    }

    #[test]
    fn explicit_preset_wins_and_unknown_ids_are_refused() {
        let s = settings_with_preset("video-best");
        assert_eq!(resolve_preset(&s, "video", Some("custom")), Some(Preset::Custom));
        assert_eq!(resolve_preset(&s, "audio", Some("audio-original")), Some(Preset::AudioOriginal));
        assert_eq!(resolve_preset(&s, "video", Some("nope")), None);
    }

    #[test]
    fn resolution_zero_means_best_available() {
        let s = Settings::default();
        let o = DownloadOptions { resolution: Some(0), ..DownloadOptions::default() };
        let f = format_options(&s, &o, Preset::VideoMp4);
        assert_eq!(f.resolution, None, "0 = best available, never a 0px cap");
        let o = DownloadOptions { resolution: Some(720), ..DownloadOptions::default() };
        assert_eq!(format_options(&s, &o, Preset::VideoMp4).resolution, Some(720));
        // absent option → the remembered setting (1080 default)
        assert_eq!(format_options(&s, &DownloadOptions::default(), Preset::VideoMp4).resolution, Some(1080));
    }

    #[test]
    fn custom_preset_options_land_in_custom_format() {
        let s = Settings::default();
        let o = DownloadOptions {
            custom_container: Some("webm".into()),
            custom_video_codec: Some("vp9".into()),
            custom_fps_cap: Some(60),
            custom_sdr_only: Some(true),
            ..DownloadOptions::default()
        };
        let f = format_options(&s, &o, Preset::Custom);
        let c = f.custom.unwrap();
        assert_eq!(c.container, "webm");
        assert_eq!(c.video_codec, "vp9");
        assert_eq!(c.fps_cap, Some(60));
        assert!(c.sdr_only);
        // non-Custom presets carry no custom format
        assert!(format_options(&s, &o, Preset::VideoBest).custom.is_none());
    }

    #[test]
    fn folders_resolve_explicit_then_system_default_then_fallback() {
        // temp_dir is absolute on every platform (a Unix-style `/home/...`
        // is not absolute to `Path::is_absolute` on Windows, which made this
        // test fail on the Windows CI job).
        let videos = std::env::temp_dir().join("winch-videos-default");
        assert_eq!(
            resolve_folder(Some("/media/music"), Some(videos.clone())),
            std::path::PathBuf::from("/media/music"),
            "an explicit configured path always wins (#51)"
        );
        assert_eq!(
            resolve_folder(Some("  /media/music  "), None),
            std::path::PathBuf::from("/media/music")
        );
        assert_eq!(resolve_folder(Some(""), Some(videos.clone())), videos, "blank path uses the default");
        assert_eq!(resolve_folder(None, Some(videos.clone())), videos);
        // a relative system default is ignored; the Downloads fallback runs
        assert_eq!(resolve_folder(None, Some("relative".into())), resolve_folder(None, None));
        // fallback exists (XDG or HOME/Downloads or cwd)
        assert!(resolve_folder(None, None).is_absolute() || resolve_folder(None, None).is_relative());
    }

    #[test]
    fn upload_dates_split_into_year_and_iso_date() {
        assert_eq!(upload_date_parts(Some("20241115")), ("2024".into(), "2024-11-15".into()));
        assert_eq!(upload_date_parts(Some("19991231")), ("1999".into(), "1999-12-31".into()));
        // missing or garbage → empty tokens, the sanitizer handles the rest
        assert_eq!(upload_date_parts(None), (String::new(), String::new()));
        assert_eq!(upload_date_parts(Some("n/a")), (String::new(), String::new()));
    }

    #[test]
    fn path_env_prepends_the_engine_dir() {
        let dir = std::env::temp_dir().join("winch-env-test");
        let env = path_env_with(Some(&dir)).unwrap();
        let mut parts = std::env::split_paths(&env);
        assert_eq!(parts.next(), Some(dir), "the sibling dir comes first");
        // no engine dir → no override
        assert_eq!(path_env_with(None), None);
    }
}

fn engine_file_name() -> &'static str {
    if cfg!(windows) {
        "yt-dlp.exe"
    } else {
        "yt-dlp"
    }
}

fn current_engine(app: &AppHandle) -> engine::EngineOrigin {
    let data_dir = app
        .path()
        .app_data_dir()
        .unwrap_or_else(|_| std::env::temp_dir());
    engine::resolve_engine(engine::EngineSources {
        user_engine: Some(data_dir.join(engine_file_name())),
        bundled_engine: bundled_engine_path(app),
        fallback: "yt-dlp".to_string(),
    })
}

/// The yt-dlp shipped inside the app bundle (`<resources>/engine/yt-dlp`).
fn bundled_engine_path(app: &AppHandle) -> Option<std::path::PathBuf> {
    app.path()
        .resource_dir()
        .ok()
        .map(|r| r.join("engine").join(engine_file_name()))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct EngineInfo {
    version: Option<String>,
    origin: String,
}

/// Resolve the engine actually used for downloads: settings override first,
/// then the auto chain. Returns the engine binary and the directory holding
/// its sibling tools — which is *not* necessarily the engine's own directory
/// (an updated or overridden yt-dlp keeps using the bundled ffmpeg/ffprobe/
/// deno; see `engine::sibling_dir`).
pub(crate) fn resolved_engine(
    app: &AppHandle,
    settings: &Settings,
) -> (std::path::PathBuf, Option<std::path::PathBuf>) {
    let override_path = settings
        .engine_path
        .clone()
        .filter(|p| !p.trim().is_empty())
        .map(std::path::PathBuf::from);
    let engine = override_path.or_else(|| match current_engine(app) {
        engine::EngineOrigin::User(p) => Some(p),
        engine::EngineOrigin::Bundled(p) => Some(p),
        engine::EngineOrigin::Path(_) => None,
    });
    let siblings = engine::sibling_dir(bundled_engine_path(app).as_deref(), engine.as_deref());
    match engine {
        Some(path) => (path, siblings),
        None => (std::path::PathBuf::from("yt-dlp"), siblings),
    }
}

/// async so the engine probe never runs on the main thread (sync commands
/// do), and probed with a hard timeout: a wrong or hung binary must not
/// stall the UI forever.
#[tauri::command(async)]
fn engine_version(app: AppHandle, state: State<AppState>) -> EngineInfo {
    let settings = lock(&state.store).load();
    let override_set = settings
        .engine_path
        .as_deref()
        .is_some_and(|p| !p.trim().is_empty());
    let origin = if override_set {
        "override"
    } else {
        match current_engine(&app) {
            engine::EngineOrigin::User(_) => "user",
            engine::EngineOrigin::Bundled(_) => "bundled",
            engine::EngineOrigin::Path(_) => "path",
        }
    };
    let (engine_path, _) = resolved_engine(&app, &settings);
    let version = health::probe_engine_version(&engine_path, Duration::from_secs(5));
    EngineInfo {
        version,
        origin: origin.to_string(),
    }
}

/// Preflight: complain about missing engine pieces before a download starts.
#[tauri::command(async)]
fn health_check(app: AppHandle, state: State<AppState>) -> health::HealthReport {
    let settings = lock(&state.store).load();
    let (engine_path, engine_dir) = resolved_engine(&app, &settings);
    let components =
        health::verified_engine_components(&engine_path, engine_dir.as_deref());
    health::HealthReport::from_components(components)
}

#[tauri::command(async)]
fn update_engine(app: AppHandle, state: State<AppState>) -> Result<String, errors::UpdateError> {
    // X-3: the updater goes through the global proxy when one is configured
    let proxy = {
        let settings = lock(&state.store).load();
        if proxy::is_empty(&settings.proxy) {
            None
        } else {
            Some(settings.proxy.trim().to_string())
        }
    };
    let os = if cfg!(windows) { "windows" } else { "linux" };
    let client = updater::blocking_client(proxy.as_deref())
        .map_err(|message| errors::UpdateError::Other { message })?;
    let json = updater::fetch_release_json(&client)?;
    let pick = updater::pick_asset(&json, os)
        .ok_or_else(|| errors::UpdateError::NoAsset { os: os.to_string() })?;
    // #80: the checksum list must come from the same release as the asset;
    // a release without one is refused rather than activated unverified
    let sums_url = pick
        .sums_url
        .as_deref()
        .ok_or(errors::UpdateError::ChecksumUnavailable)?;
    let sums = updater::fetch_sums(&client, sums_url)?;
    let data_dir = app
        .path()
        .app_data_dir()
        .unwrap_or_else(|_| std::env::temp_dir());
    let dest = data_dir.join(engine_file_name());
    // download to a side file, verify its SHA-256 against SHA2-256SUMS and
    // that it really is yt-dlp, then atomically replace: resolve_engine
    // prefers app-data over the bundled copy, so a partial, tampered or
    // wrong download written straight to `dest` would poison every later
    // download until the user manually clears the override
    updater::download_engine(&client, &pick.url, &dest, &pick.asset, &sums, |candidate| {
        match health::probe_engine_version(candidate, Duration::from_secs(5)) {
            Some(v) if health::looks_like_ytdlp(&v) => Ok(()),
            Some(v) => Err(errors::UpdateError::VerificationFailed {
                message: format!("downloaded engine is not yt-dlp (reported: {v})"),
            }),
            None => Err(errors::UpdateError::VerificationFailed {
                message: "downloaded engine failed verification".to_string(),
            }),
        }
    })?;
    Ok(pick.tag)
}

/// E-3 input: the age of the engine build in whole days, parsed from the
/// nightly version stamp ("2025.12.07.232815"). An unparseable or probing
/// failure yields 0 — no offer, never a wrong one.
fn engine_age_days(engine_path: &std::path::Path) -> u64 {
    health::probe_engine_version(engine_path, Duration::from_secs(5))
        .and_then(|v| errors::engine_age_days_now(&v))
        .unwrap_or(0)
}

/// Persist a history entry without letting a write failure hide the download
/// result — but never silently either.
fn record_history(history: &HistoryStore, app: &AppHandle, entry: &HistoryEntry) {
    if let Err(e) = history.append(entry) {
        let _ = app.emit(
            EVENT,
            DownloadEvent::AppLog {
                line: format!("history write failed: {e}"),
                phase: presets::JobPhase::Download.as_str().to_string(),
            },
        );
    }
}

// ---------------------------------------------------------------------------
// PR 7 — the queue's app-side seam, persistence and commands
// ---------------------------------------------------------------------------

/// queue.json lives in app-data, written atomically (Q-12), holding only
/// unfinished jobs and what is needed to resume them.
struct QueueHost {
    app: AppHandle,
    store: Arc<Mutex<SettingsStore>>,
    history: Arc<HistoryStore>,
    queue_path: std::path::PathBuf,
}

impl queue::Host for QueueHost {
    fn settings(&self) -> Settings {
        lock(&self.store).load()
    }

    fn engine(&self) -> Option<(std::path::PathBuf, Option<std::path::PathBuf>)> {
        let settings = lock(&self.store).load();
        Some(resolved_engine(&self.app, &settings))
    }

    fn engine_age_days(&self) -> u64 {
        let settings = lock(&self.store).load();
        let (path, _) = resolved_engine(&self.app, &settings);
        engine_age_days(&path)
    }

    fn probe_metadata(
        &self,
        url: &str,
        platform: Platform,
        cookie_file: Option<String>,
        cookie_browser: bool,
        proxy_addr: Option<String>,
        impersonate: bool,
        request_id: &str,
    ) -> Option<queue::Meta> {
        let (engine_path, engine_dir) = self.engine()?;
        let config = MetadataConfig {
            cookie_file,
            cookie_mode: Some(if cookie_browser { "browser" } else { "none" }.to_string()),
            proxy: proxy_addr.clone(),
            impersonate,
        };
        // A-4: the same fallback as the preview (below in fetch_metadata).
        // Without it a default cookie source on a machine without the
        // browser left every job without metadata — URL-named files, no
        // title, no cached thumbnail (found by the live run).
        let env_path = path_env_with(engine_dir.as_deref());
        let request = request_id.to_string();
        let (outcome, _) = metadata::run_with_browser_fallback(
            &config,
            url,
            &mut |args| {
                metadata::run(
                    &engine_path,
                    args,
                    &request,
                    metadata::METADATA_TIMEOUT,
                    env_path.clone(),
                )
            },
        );
        let fallback_allowed = matches!(
            &outcome,
            RunOutcome::Json(_) | RunOutcome::Failed(_) | RunOutcome::Timeout
        );
        let parsed = match outcome {
            RunOutcome::Json(stdout) => metadata::parse_metadata(platform, &stdout),
            _ => None,
        };
        if let Some(m) = parsed {
            let needs_oembed =
                platform == Platform::Youtube && m.title.is_empty() && !m.is_live;
            if !needs_oembed {
                return Some(queue::Meta {
                    title: Some(m.title).filter(|t| !t.is_empty()),
                    channel: m.channel.clone(),
                    estimated_bytes: m.estimated_bytes,
                    is_live: m.is_live,
                    upload_date: m.upload_date,
                    video_id: m.video_id,
                    thumbnail: m.thumbnail,
                    duration_secs: m.duration_secs,
                });
            }
        }
        // #59/#60: YouTube's anonymous metadata probe can hit its bot-check
        // while the download passes. oEmbed supplies the title and cover
        // image without cookies, so the job is named from metadata and the
        // queue/history thumbnails are not lost to a silent `None`.
        if platform == Platform::Youtube && fallback_allowed {
            return metadata::fetch_youtube_oembed(url, proxy_addr.as_deref()).map(|o| {
                queue::Meta {
                    title: Some(o.title),
                    channel: o.channel,
                    estimated_bytes: None,
                    is_live: false,
                    upload_date: None,
                    video_id: o.video_id,
                    thumbnail: o.thumbnail,
                    duration_secs: None,
                }
            });
        }
        None
    }

    fn cancel_metadata(&self, request_id: &str) {
        metadata::cancel(request_id);
    }

    fn download_folder(&self) -> std::path::PathBuf {
        let settings = lock(&self.store).load();
        resolve_folder(settings.save_path.as_deref(), system_default_folder(&self.app))
    }

    fn folder_writable(&self) -> Result<(), String> {
        filenames::ensure_folder_writable(&self.download_folder())
            .map_err(|problem| problem.as_str().to_string())
    }

    fn free_bytes(&self) -> Option<u64> {
        filenames::free_bytes(&self.download_folder())
    }

    fn emit(&self, ev: queue::QueueEvent) {
        let event = match ev {
            queue::QueueEvent::Job(job) => DownloadEvent::QueueJob { job },
            queue::QueueEvent::Removed { id } => DownloadEvent::QueueRemoved { id },
            queue::QueueEvent::Log { id, line, phase } => DownloadEvent::JobLog { id, line, phase },
        };
        let _ = self.app.emit(EVENT, event);
    }

    fn write_history(&self, entry: HistoryEntry) {
        record_history(&self.history, &self.app, &entry);
        // H-2: cache a completed job's thumbnail under app-data
        // thumbnails/<id> through the allowlisted door, so the history tab
        // works offline. Fire-and-forget: a failure is ignored and never
        // blocks or fails the job; load() fills thumbPath when the file
        // exists.
        if entry.ok
            && !entry.id.is_empty()
            && let (Some(url), Some(dir)) = (
                entry.thumbnail_url.clone(),
                self.history.thumbs_dir().map(|p| p.to_path_buf()),
            )
        {
            let id = entry.id.clone();
            // the same proxy the platform's downloads use (X-1)
            let proxy = thumbnail::proxy_for(&url, &lock(&self.store).load());
            tauri::async_runtime::spawn(async move {
                let _ = history::cache_thumbnail(&dir, &id, &url, proxy.as_deref()).await;
            });
        }
    }

    fn save_queue(&self, jobs: &[queue::Job]) {
        if let Err(e) = write_json_atomic(
            &self.queue_path,
            &serde_json::json!({ "version": 1, "jobs": jobs }),
        ) {
            let _ = self.app.emit(
                EVENT,
                DownloadEvent::AppLog {
                    line: format!("queue save failed: {e}"),
                    phase: presets::JobPhase::Download.as_str().to_string(),
                },
            );
        }
    }

    fn load_queue(&self) -> Vec<queue::Job> {
        let Ok(bytes) = std::fs::read(&self.queue_path) else {
            return Vec::new();
        };
        serde_json::from_slice::<serde_json::Value>(&bytes)
            .ok()
            .and_then(|v| v.get("jobs").cloned())
            .and_then(|jobs| serde_json::from_value::<Vec<queue::Job>>(jobs).ok())
            .unwrap_or_default()
    }
}

/// Atomic JSON write (tmp file + rename) for queue.json.
fn write_json_atomic(path: &std::path::Path, value: &serde_json::Value) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("json.tmp");
    let bytes = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    std::fs::write(&tmp, bytes).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())
}

/// Settings plus the at-most-one migration notice; the UI shows the notice
/// once and the theme lives in the settings now.
#[tauri::command(async)]
fn get_settings(state: State<AppState>) -> settings::LoadedSettings {
    lock(&state.store).load_with_notice()
}

/// Pure, offline link classification for the Download tab badge (P-3…P-5):
/// never blocks the UI, makes no network call, and the prose for invalid
/// input stays in the frontend strings module.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ClassifyOutcome {
    normalized: Option<String>,
    platform: platform::Platform,
    display_name: String,
}

#[tauri::command(async)]
fn classify_link(input: String) -> ClassifyOutcome {
    let normalized = platform::normalize(&input).ok();
    let platform = platform::classify(&input).unwrap_or(platform::Platform::Other);
    ClassifyOutcome {
        normalized,
        platform,
        display_name: platform::profile(platform).display_name.into(),
    }
}

/// X-2/A-5: saved values are validated — the global proxy, every per-platform
/// override, and every cookies.txt path (refused with the reason key when
/// the file is not a valid cookies.txt).
fn validate_settings(settings: &Settings) -> Result<(), String> {
    let check_proxy = |addr: &str| -> Result<(), String> {
        if !proxy::is_empty(addr) {
            proxy::validate(addr).map_err(|p| p.as_str().to_string())?;
        }
        Ok(())
    };
    check_proxy(&settings.proxy)?;
    for addr in [
        &settings.proxy_overrides.youtube,
        &settings.proxy_overrides.instagram,
        &settings.proxy_overrides.vk,
        &settings.proxy_overrides.rutube,
        &settings.proxy_overrides.other,
    ] {
        check_proxy(addr)?;
    }
    for source in [
        &settings.auth.youtube,
        &settings.auth.instagram,
        &settings.auth.vk,
        &settings.auth.rutube,
        &settings.auth.other,
    ] {
        if source.mode == "file"
            && let Some(path) = source.path.as_deref().filter(|p| !p.trim().is_empty())
        {
            auth::validate_file(path).map_err(|p| p.as_str().to_string())?;
        }
    }
    Ok(())
}

#[tauri::command(async)]
fn set_settings(state: State<AppState>, settings: Settings) -> Result<(), String> {
    validate_settings(&settings)?;
    lock(&state.store).save(&settings)
}

/// The failure-banner pick (A-4's "Add cookies.txt" path): a global-shaped
/// shortcut that lands the file where the A-3 migration put the 0.0.x
/// source — YouTube AND the Other-sites default — so one pick covers both
/// surfaces; per-platform sources stay adjustable in Settings. The file is
/// validated (A-5) and refused with the reason key when invalid.
#[tauri::command(async)]
fn set_cookie_file(state: State<AppState>, path: String) -> Result<(), String> {
    auth::validate_file(&path).map_err(|p| p.as_str().to_string())?;
    let store = lock(&state.store);
    // merge over current settings so save_path survives
    let mut current = store.load();
    let source = settings::CookieSource { mode: "file".into(), path: Some(path.clone()) };
    current.auth.youtube = source.clone();
    current.auth.other = source;
    current.cookie_file = Some(path);
    store.save(&current)
}

/// A-9: the locally-computed status chips (no network probing) — the
/// Authorization section refetches this whenever settings change.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PlatformAuthStatus {
    platform: String,
    display_name: String,
    guide_anchor: String,
    login_expected: bool,
    chip: String,
    resolved: String,
    reason: Option<String>,
    warnings: Vec<String>,
}

#[tauri::command(async)]
fn auth_status(state: State<AppState>) -> Vec<PlatformAuthStatus> {
    let settings = lock(&state.store).load();
    [Platform::Youtube, Platform::Instagram, Platform::Vk, Platform::Rutube, Platform::Other]
        .map(|p| {
            let profile = platform::profile(p);
            let st = auth::status(p, &settings.auth);
            PlatformAuthStatus {
                platform: format!("{p:?}").to_lowercase(),
                display_name: profile.display_name.into(),
                guide_anchor: profile.guide_anchor.into(),
                login_expected: profile.login_expected,
                chip: st.chip.into(),
                resolved: st.resolved.into(),
                reason: st.reason.map(str::to_string),
                warnings: st.warnings.iter().map(|w| w.to_string()).collect(),
            }
        })
        .into_iter()
        .collect()
}

/// X-4: a bounded (10 s) connectivity probe through the global proxy —
/// GET https://www.youtube.com/generate_204, ANY HTTP status counts as
/// success. An unreachable proxy classifies as `proxy_error` (X-6).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProxyTestResult {
    ok: bool,
    ms: u64,
    /// Empty on success; the classifier's class otherwise.
    class: String,
}

#[tauri::command(async)]
fn test_proxy(state: State<AppState>) -> ProxyTestResult {
    let settings = lock(&state.store).load();
    let addr = if proxy::is_empty(&settings.proxy) {
        None
    } else {
        Some(settings.proxy.trim().to_string())
    };
    let started = Instant::now();
    let outcome = (|| -> Result<reqwest::blocking::Response, String> {
        let client = updater::blocking_client(addr.as_deref())?;
        client
            .get("https://www.youtube.com/generate_204")
            .timeout(Duration::from_secs(10))
            .send()
            .map_err(|e| e.to_string())
    })();
    let ms = started.elapsed().as_millis() as u64;
    match outcome {
        Ok(_) => ProxyTestResult { ok: true, ms, class: String::new() },
        Err(e) => {
            let class = errors::classify(&e.to_string(), Platform::Other, errors::Phase::Run).class;
            ProxyTestResult { ok: false, ms, class: class.as_str().into() }
        }
    }
}

/// A-10: open the platform's cookies-guide section on the landing site.
/// The URL is assembled from the website host + the profile's guide anchor;
/// the opener capability scopes the plugin to https URLs on that host.
#[tauri::command(async)]
fn open_guide(app: AppHandle, platform: String) -> Result<(), String> {
    let p = match platform.as_str() {
        "youtube" => Platform::Youtube,
        "instagram" => Platform::Instagram,
        "vk" => Platform::Vk,
        "rutube" => Platform::Rutube,
        _ => Platform::Other,
    };
    let url = format!("{}cookies-guide{}", WEBSITE, platform::profile(p).guide_anchor);
    use tauri_plugin_opener::OpenerExt;
    app.opener().open_url(url, None::<&str>).map_err(|e| e.to_string())
}

/// #24: the app version from the bundle metadata (About box + update check).
#[tauri::command(async)]
fn app_version(app: AppHandle) -> String {
    app.package_info().version.to_string()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UpdateCheck {
    current: String,
    latest: String,
    update_available: bool,
    url: String,
}

/// #24: reads the schema-1 release manifest on an explicit button click
/// (never on a timer or at startup) and answers whether a newer release
/// exists. The fetch goes through the global proxy like every other fetch.
#[tauri::command(async)]
fn check_for_update(app: AppHandle, state: State<AppState>) -> Result<UpdateCheck, String> {
    let proxy = {
        let settings = lock(&state.store).load();
        if proxy::is_empty(&settings.proxy) {
            None
        } else {
            Some(settings.proxy.trim().to_string())
        }
    };
    let current = app.package_info().version.to_string();
    let json = updater::blocking_client(proxy.as_deref())?
        .get(updater::RELEASE_MANIFEST_URL)
        .timeout(Duration::from_secs(10))
        .send()
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .text()
        .map_err(|e| e.to_string())?;
    let latest = updater::manifest_latest(&json).ok_or_else(|| "invalid release manifest".to_string())?;
    Ok(UpdateCheck {
        update_available: updater::is_newer_version(&latest, &current),
        current,
        latest,
        url: WEBSITE.to_string(),
    })
}

/// Allowlist for links the About box / update prompt may open. The opener
/// plugin is scoped to the landing host; Rust-side links are validated here
/// so a future caller cannot open an arbitrary URL.
fn allowed_external_url(url: &str) -> bool {
    if url.starts_with(WEBSITE) {
        return true;
    }
    const REPO: &str = "https://github.com/auxfix/winch";
    url == REPO
        || url.starts_with(&format!("{REPO}/"))
        || url.starts_with(&format!("{REPO}?"))
        || url.starts_with(&format!("{REPO}#"))
}

#[tauri::command(async)]
fn open_link(app: AppHandle, url: String) -> Result<(), String> {
    if !allowed_external_url(&url) {
        return Err("link is not on the Winch allowlist".to_string());
    }
    use tauri_plugin_opener::OpenerExt;
    app.opener().open_url(url, None::<&str>).map_err(|e| e.to_string())
}

/// #10: read the clipboard only when the UI's optional watcher asks for it
/// while enabled and focused. Rust-side plugin access needs no extra
/// capability; the UI never writes to the clipboard here.
#[tauri::command(async)]
fn read_clipboard_text(app: AppHandle) -> Result<String, String> {
    use tauri_plugin_clipboard_manager::ClipboardExt;
    app.clipboard().read_text().map_err(|e| e.to_string())
}

#[tauri::command(async)]
fn get_history(state: State<AppState>) -> Vec<HistoryEntry> {
    state.history.load()
}

/// H-6: ONE batched answer `[{ id, exists }]` for all visible entries;
/// the frontend refreshes it on tab activation and after file actions.
#[tauri::command(async)]
fn check_history_files(
    state: State<AppState>,
    ids: Vec<String>,
) -> Vec<history::HistoryFileStatus> {
    state.history.check_files(&ids)
}

/// H-7/H-9: remove records only — downloaded files and cached thumbnails
/// are never touched. Answers with the number of entries removed.
#[tauri::command(async)]
fn remove_history_entries(state: State<AppState>, ids: Vec<String>) -> usize {
    state.history.remove(&ids)
}

/// H-9: "Clear history" clears records only — files are never deleted by
/// it. Answers with the number of entries removed.
#[tauri::command(async)]
fn clear_history(state: State<AppState>) -> usize {
    state.history.clear()
}

/// H-8: delete an entry's FILE — to the system trash (`mode: "trash"`),
/// or permanently only with the explicit second confirmation
/// (`mode: "permanent"`, `confirmed: true`; the UI asks twice and names
/// the file). The entry is removed once the file is gone. Typed errors
/// carry the path for the dialogs; a platform without trash says so.
/// PR 9 UI: the cached thumbnail of one history entry as a `data:` URL
/// (the CSP allows neither local files nor remote hosts — rule 17). The
/// path comes only from the id inside the thumbnails directory, never
/// from the client. Async: the file read sits on the thread pool (U-7).
#[tauri::command(async)]
async fn load_cached_thumbnail(state: State<'_, AppState>, id: String) -> Result<String, String> {
    let Some(dir) = state.history.thumbs_dir().map(|p: &std::path::Path| p.to_path_buf()) else {
        return Err("no_thumbnails_dir".into());
    };
    tauri::async_runtime::spawn_blocking(move || history::load_thumb_data_url(&dir, &id))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command(async)]
fn delete_history_file(
    state: State<AppState>,
    id: String,
    mode: String,
    confirmed: bool,
) -> Result<(), history::DeleteFileError> {
    history::delete_file_with(&state.history, &history::RealTrash, &id, &mode, confirmed)
}

/// Whether the one-time 0.0.x import ran at startup and how much it carried;
/// the frontend shows a dismissible banner once when `imported` is true.
#[tauri::command]
fn migration_status(state: State<AppState>) -> migrate::MigrationReport {
    state.migration.clone()
}

/// One download start's typed outcome. `FolderNotWritable` is N-6's
/// "Choose a download folder" (the job did not start); `NeedSpace` is
/// The format/job choices a preset start can carry. Every field is
/// optional and falls back to the remembered settings, so the legacy
/// `{ url, mode }` call keeps working unchanged.
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct DownloadOptions {
    preset: Option<String>,
    /// Maximum resolution in p; 0 = best available (F-1).
    resolution: Option<u32>,
    /// "auto" | "128" | "192" | "320" (F-5).
    audio_bitrate: Option<String>,
    embed_metadata: Option<bool>,
    embed_chapters: Option<bool>,
    embed_cover: Option<bool>,
    /// N-1 template; unknown tokens are refused with the valid list.
    template: Option<String>,
    /// N-2 platform subfolders.
    subfolders: Option<bool>,
    /// Custom-preset choices (container, codec preferences, fps, HDR).
    custom_container: Option<String>,
    custom_video_codec: Option<String>,
    custom_audio_codec: Option<String>,
    custom_fps_cap: Option<u32>,
    custom_sdr_only: Option<bool>,
}

pub(crate) fn audio_family(p: Preset) -> bool {
    matches!(p, Preset::AudioMp3 | Preset::AudioM4a | Preset::AudioOriginal)
}

/// Preset resolution: an explicit option wins, then the remembered
/// setting (F-1); the legacy audio/video mode pulls the remembered
/// preset into its own family so today's `{ url, mode }` behavior is
/// preserved exactly (audio → MP3 flags, video → capped MP4).
pub(crate) fn resolve_preset(settings: &Settings, mode: &str, explicit: Option<&str>) -> Option<Preset> {
    if let Some(id) = explicit {
        return presets::parse_preset(id);
    }
    let remembered = presets::parse_preset(&settings.preset);
    match mode {
        "audio" => match remembered {
            Some(p) if audio_family(p) => Some(p),
            _ => Some(Preset::AudioMp3),
        },
        "video" => match remembered {
            Some(p) if !audio_family(p) => Some(p),
            _ => Some(Preset::VideoMp4),
        },
        _ => remembered,
    }
}

/// The effective FormatOptions for one start: per-call options over the
/// remembered settings; resolution 0 means best available (F-1).
pub(crate) fn format_options(settings: &Settings, options: &DownloadOptions, preset: Preset) -> FormatOptions {
    FormatOptions {
        // an explicit 0 is "Best available", not a 0px cap
        resolution: match options.resolution {
            Some(0) => None,
            Some(r) => Some(r),
            None => (settings.resolution > 0).then_some(settings.resolution),
        },
        audio_bitrate: options
            .audio_bitrate
            .as_deref()
            .and_then(AudioBitrate::parse)
            .or_else(|| AudioBitrate::parse(&settings.audio_bitrate))
            .unwrap_or(AudioBitrate::Auto),
        embed_metadata: options.embed_metadata.unwrap_or(settings.embed_metadata),
        embed_chapters: options.embed_chapters.unwrap_or(settings.embed_chapters),
        embed_cover: options.embed_cover.unwrap_or(settings.embed_cover),
        custom: (preset == Preset::Custom).then(|| CustomFormat {
            container: options
                .custom_container
                .clone()
                .unwrap_or_else(|| settings.custom_container.clone()),
            video_codec: options
                .custom_video_codec
                .clone()
                .unwrap_or_else(|| settings.custom_video_codec.clone()),
            audio_codec: options
                .custom_audio_codec
                .clone()
                .unwrap_or_else(|| settings.custom_audio_codec.clone()),
            // 0 (the default) = no cap (F-1's "no frame-rate ceiling")
            fps_cap: options
                .custom_fps_cap
                .or((settings.custom_fps_cap > 0).then_some(settings.custom_fps_cap)),
            sdr_only: options.custom_sdr_only.unwrap_or(settings.custom_sdr_only),
        }),
    }
}

/// The platform's default save folder when the user has not configured
/// one (#51): on Windows the per-user Videos known folder, resolved through
/// Tauri's path resolver (the OS shell known-folder API, so a moved Videos
/// folder is honored); other platforms return None and keep the system
/// Downloads folder (S-3).
fn system_default_folder(app: &AppHandle) -> Option<std::path::PathBuf> {
    #[cfg(windows)]
    {
        app.path().video_dir().ok()
    }
    #[cfg(not(windows))]
    {
        let _ = app;
        None
    }
}

/// The save folder of a job: the configured path, else the platform default
/// (`system_default_folder`), else the system Downloads folder (S-3),
/// resolved when the job starts.
fn resolve_folder(
    save_path: Option<&str>,
    system_default: Option<std::path::PathBuf>,
) -> std::path::PathBuf {
    if let Some(p) = save_path.map(str::trim).filter(|p| !p.is_empty()) {
        return std::path::PathBuf::from(p);
    }
    if let Some(p) = system_default.filter(|p| p.is_absolute()) {
        return p;
    }
    std::env::var_os("XDG_DOWNLOAD_DIR")
        .map(std::path::PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join("Downloads")))
        .or_else(|| {
            std::env::var_os("USERPROFILE").map(|h| std::path::PathBuf::from(h).join("Downloads"))
        })
        .unwrap_or_else(|| {
            std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."))
        })
}

/// `{year}`/`{date}` values from the engine's "YYYYMMDD" upload date;
/// empty strings when the engine did not report one.
pub(crate) fn upload_date_parts(upload_date: Option<&str>) -> (String, String) {
    let digits: Vec<char> = upload_date
        .unwrap_or("")
        .chars()
        .filter(|c| c.is_ascii_digit())
        .collect();
    if digits.len() >= 8 {
        let year: String = digits[..4].iter().collect();
        let month: String = digits[4..6].iter().collect();
        let day: String = digits[6..8].iter().collect();
        (year.clone(), format!("{year}-{month}-{day}"))
    } else {
        (String::new(), String::new())
    }
}

/// Bundled siblings (ffmpeg/ffprobe/deno) must be findable by the engine
/// subprocesses; Tauri app bundles don't carry them on PATH. None when
/// the engine itself came from PATH.
pub(crate) fn path_env_with(engine_dir: Option<&std::path::Path>) -> Option<std::ffi::OsString> {
    engine_dir.map(|dir| {
        let current = std::env::var_os("PATH").unwrap_or_default();
        let mut paths = vec![dir.to_path_buf()];
        paths.extend(std::env::split_paths(&current));
        let sep = if cfg!(windows) { ";" } else { ":" };
        std::env::join_paths(&paths)
            .unwrap_or_else(|_| std::ffi::OsString::from(format!("{}{sep}", dir.display())))
    })
}

/// The metadata-only link preview (M-2): runs the engine with the
/// platform's cookie source and proxy applied, a 25 s timeout and
/// cancellation by request id. Downloads nothing, writes nothing.
/// `Err` carries the classifier's sentence (M-4).
#[tauri::command(async)]
fn fetch_metadata(
    app: AppHandle,
    state: State<AppState>,
    url: String,
    request_id: String,
) -> Result<MetadataInfo, MetadataError> {
    let platform = platform::classify(&url).map_err(|_| MetadataError {
        class: "unknown".to_string(),
        sentence: "That doesn't look like a link.".to_string(),
        message: String::new(),
    })?;
    let settings = lock(&state.store).load();
    let resolved = auth::resolve(platform, &settings.auth);
    let cookie_file = match &resolved {
        ResolvedAuth::File(path) => {
            if let Err(p) = auth::validate_file(path) {
                return Err(MetadataError {
                    class: p.as_str().to_string(),
                    sentence: "The cookies file is not valid.".to_string(),
                    message: String::new(),
                });
            }
            Some(path.clone())
        }
        _ => None,
    };
    let proxy_addr = proxy::effective(platform, &settings.proxy, &settings.proxy_overrides);
    let (engine_path, engine_dir) = resolved_engine(&app, &settings);
    let config = MetadataConfig {
        cookie_file,
        cookie_mode: Some(
            if resolved == ResolvedAuth::Browser { "browser" } else { "none" }.to_string(),
        ),
        proxy: proxy_addr,
        impersonate: platform::profile(platform).impersonate,
    };
    // A-4: a browser cookie source that hits the missing-store family
    // gets exactly one more probe without the browser flag; every other
    // failure surfaces as-is. The sentence the caller sees is the
    // classifier's plain language either way.
    let env_path = path_env_with(engine_dir.as_deref());
    let (outcome, _attempts) = metadata::run_with_browser_fallback(
        &config,
        &url,
        &mut |args| {
            metadata::run(
                &engine_path,
                args,
                &request_id,
                metadata::METADATA_TIMEOUT,
                env_path.clone(),
            )
        },
    );
    match outcome {
        RunOutcome::Json(stdout) => metadata::parse_metadata(platform, &stdout).ok_or_else(|| {
            MetadataError {
                class: "unknown".to_string(),
                sentence: "The engine returned nothing usable for this link.".to_string(),
                message: String::new(),
            }
        }),
        RunOutcome::Cancelled => Err(MetadataError {
            class: "cancelled".to_string(),
            sentence: "Preview cancelled.".to_string(),
            message: String::new(),
        }),
        RunOutcome::Timeout => Err(MetadataError {
            class: "timeout".to_string(),
            sentence: "The link took too long to preview.".to_string(),
            message: String::new(),
        }),
        RunOutcome::Failed(tail) => {
            let c = metadata::classify_failure(&tail, platform);
            Err(MetadataError {
                class: c.class.as_str().to_string(),
                sentence: c.sentence,
                message: errors::tail_for_storage(&tail),
            })
        }
    }
}

/// Cancel an in-flight preview by request id (M-2); a finished or
/// unknown id is a no-op.
#[tauri::command]
fn cancel_metadata(request_id: String) {
    metadata::cancel(&request_id);
}

/// V-2: the ONE allowlisted way a remote thumbnail reaches the webview —
/// host allowlist + https + size cap, answered as a `data:` URL (the CSP
/// has no remote `img-src`). Preview (PR 6) and history (PR 9) both go
/// through here. Async: the fetch is network I/O.
#[tauri::command(async)]
async fn fetch_thumbnail(state: State<'_, AppState>, url: String) -> Result<String, String> {
    let proxy = thumbnail::proxy_for(&url, &lock(&state.store).load());
    thumbnail::fetch(&url, proxy.as_deref()).await
}

/// F-6 data for the picker: which post-processing toggles the currently
/// remembered preset + options cannot honour, with the one-line reason
/// each. Resolved exactly like a start would (explicit option >
/// remembered setting > legacy mode family).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ToggleSupportEntry {
    /// `metadata` | `chapters` | `cover`.
    toggle: String,
    reason: String,
}

#[tauri::command(async)]
fn toggle_support(
    state: State<AppState>,
    mode: String,
    options: Option<DownloadOptions>,
) -> Vec<ToggleSupportEntry> {
    let settings = lock(&state.store).load();
    let options = options.unwrap_or_default();
    let Some(preset) = resolve_preset(&settings, &mode, options.preset.as_deref()) else {
        return Vec::new();
    };
    let fopts = format_options(&settings, &options, preset);
    presets::unsupported_toggles(preset, &fopts)
        .iter()
        .map(|u| ToggleSupportEntry {
            toggle: u.toggle.as_str().to_string(),
            reason: u.reason.to_string(),
        })
        .collect()
}

// --- Queue commands (Q-1…Q-13). All async: they read the store, probe
// the folder/space or dispatch workers, so none may sit on the main
// thread. The confirmation dialogs are the UI's business. ---

/// Q-1/M-7: add a link; the same link twice is allowed and metadata
/// resolves inside the job. Returns the whole snapshot so a caller can
/// refresh its list in one round trip.
#[tauri::command(async)]
fn add_to_queue(
    state: State<AppState>,
    url: String,
    options: Option<DownloadOptions>,
) -> Result<queue::QueueSnapshot, String> {
    Ok(state.queue.add_to_queue(url, options.unwrap_or_default()))
}

/// Q-2: one job per selected entry, all under one batch.
#[tauri::command(async)]
fn add_playlist(
    state: State<AppState>,
    url: String,
    entry_ids: Vec<String>,
    options: Option<DownloadOptions>,
) -> Result<queue::QueueSnapshot, String> {
    state.queue.add_playlist(url, entry_ids, options.unwrap_or_default())
}

/// Q-4: pause an active job (process stopped, partial files kept) or mark
/// a waiting one.
#[tauri::command(async)]
fn pause_job(state: State<AppState>, id: String) -> Result<queue::QueueSnapshot, String> {
    state.queue.pause_job(&id)
}

/// Q-4/Q-5/N-7: resume; `force` is N-7's "Continue anyway" for a job
/// waiting for disk space.
#[tauri::command(async)]
fn resume_job(
    state: State<AppState>,
    id: String,
    force: Option<bool>,
) -> Result<queue::QueueSnapshot, String> {
    state.queue.resume_job(&id, force.unwrap_or(false))
}

/// Q-6: cancel; the confirmation dialog is the UI's.
#[tauri::command(async)]
fn cancel_job(state: State<AppState>, id: String) -> Result<queue::QueueSnapshot, String> {
    state.queue.cancel_job(&id)
}

/// Q-7: re-queue a failed job in place, reusing partial files.
#[tauri::command(async)]
fn retry_job(state: State<AppState>, id: String) -> Result<queue::QueueSnapshot, String> {
    state.queue.retry_job(&id)
}

/// Q-7: "Restart from scratch" — deletes the partial files first.
#[tauri::command(async)]
fn restart_job(state: State<AppState>, id: String) -> Result<queue::QueueSnapshot, String> {
    state.queue.restart_job(&id)
}

/// Q-4: pause every active job and mark waiting ones.
#[tauri::command(async)]
fn pause_all(state: State<AppState>) -> queue::QueueSnapshot {
    state.queue.pause_all()
}

/// Q-4/Q-11: release everything held (recovery banner's "Resume all").
#[tauri::command(async)]
fn resume_all(state: State<AppState>) -> queue::QueueSnapshot {
    state.queue.resume_all()
}

/// Q-14: finished jobs stay listed until dismissed.
#[tauri::command(async)]
fn dismiss_job(state: State<AppState>, id: String) -> Result<queue::QueueSnapshot, String> {
    state.queue.dismiss_job(&id)
}

/// The queue list + the recovery banner count + the queue-level hold.
#[tauri::command(async)]
fn get_queue(state: State<AppState>) -> queue::QueueSnapshot {
    state.queue.get_queue()
}

// ---------------------------------------------------------------------------
// PR 8: local file actions (L-1…L-5) and the quit guard (Q-10). The commands
// are thin wrappers (the async-command gate reads their attributes here);
// all logic lives behind file_actions::SystemBridge / quit_guard::decide.
// ---------------------------------------------------------------------------

/// L-1: start the file with the system's default handler. `noHandler`
/// means none is registered — the UI offers Show in folder instead.
#[tauri::command(async)]
fn open_file(
    app: AppHandle,
    path: std::path::PathBuf,
) -> Result<file_actions::OpenOutcome, file_actions::FileActionError> {
    file_actions::open_with(&file_actions::RealBridge { app }, &path)
}

/// L-2: file manager with the file selected where the system supports it
/// (Explorer, Finder, D-Bus), otherwise the parent folder.
#[tauri::command(async)]
fn show_in_folder(
    app: AppHandle,
    path: std::path::PathBuf,
) -> Result<file_actions::RevealOutcome, file_actions::FileActionError> {
    file_actions::show_in_folder_with(&file_actions::RealBridge { app }, &path)
}

/// L-3: the full path on the clipboard.
#[tauri::command(async)]
fn copy_file_path(
    app: AppHandle,
    path: std::path::PathBuf,
) -> Result<(), file_actions::FileActionError> {
    file_actions::copy_path_with(&file_actions::RealBridge { app }, &path)
}

/// Q-10: the UI enables the guard once it can handle `quitRequested`.
#[tauri::command(async)]
fn set_quit_guard(state: State<'_, AppState>, enabled: bool) -> Result<(), String> {
    state.quit_guard.set(enabled);
    Ok(())
}

/// Q-10: the user confirmed — exit exactly the way a native quit does:
/// `RunEvent::Exit` below runs `shutdown_quit()` (queue saved) and kills
/// the live children.
#[tauri::command(async)]
fn confirm_quit(app: AppHandle) -> Result<(), String> {
    app.exit(0);
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    apply_linux_webkit_defaults();
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .setup(|app| {
            let config_dir = app
                .path()
                .app_config_dir()
                .unwrap_or_else(|_| std::env::temp_dir());
            let data_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| std::env::temp_dir());
            // one-time import of a 0.0.x install's settings/history/engine:
            // the legacy directories are the new ones' siblings named with
            // the old identifier. Must run before any store reads a file.
            let legacy_config = config_dir
                .parent()
                .map(|p| p.join(migrate::LEGACY_IDENTIFIER))
                .unwrap_or_else(|| config_dir.clone());
            let legacy_data = data_dir
                .parent()
                .map(|p| p.join(migrate::LEGACY_IDENTIFIER))
                .unwrap_or_else(|| data_dir.clone());
            let marker = data_dir.join(migrate::MARKER_FILE);
            let migration = migrate::run(
                &migrate::MigrationDirs {
                    legacy_config: &legacy_config,
                    legacy_data: &legacy_data,
                    new_config: &config_dir,
                    new_data: &data_dir,
                },
                &marker,
            );
            let store = Arc::new(Mutex::new(SettingsStore::new(&config_dir.join("settings.json"))));
            // H-2: history entries carry cached thumbnails from
            // thumbnails/<job id>; H-3 eviction deletes them with the entry.
            let history = Arc::new(
                HistoryStore::new(&data_dir.join("history.json"))
                    .with_thumbs_dir(data_dir.join("thumbnails")),
            );
            // The persistent queue (Q-12): loads and recovers queue.json
            // right here — running jobs come back paused, waiting jobs come
            // back queued-but-held (Q-11).
            let host = Arc::new(QueueHost {
                app: app.handle().clone(),
                store: Arc::clone(&store),
                history: Arc::clone(&history),
                queue_path: data_dir.join(queue::QUEUE_FILE),
            });
            let queue = queue::Queue::new(
                host,
                Arc::new(queue::runner::SystemClock),
                Arc::new(queue::runner::RealRunner),
            );
            // Q-11: the recovery banner — "N downloads were paused"
            let recovered = queue.get_queue().recovered_paused;
            if recovered > 0 {
                let _ = app.emit(EVENT, DownloadEvent::QueueRecovered { paused: recovered });
            }
            // The scheduler runs off the UI thread (rule 4); workers live in
            // their own threads too.
            {
                let queue = Arc::clone(&queue);
                std::thread::spawn(move || loop {
                    std::thread::sleep(Duration::from_millis(250));
                    queue.tick();
                });
            }
            app.manage(AppState {
                store,
                history,
                migration,
                child: Arc::new(Mutex::new(None)),
                queue,
                quit_guard: quit_guard::QuitGuard::default(),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_settings,
            set_settings,
            set_cookie_file,
            get_history,
            check_history_files,
            remove_history_entries,
            delete_history_file,
            load_cached_thumbnail,
            clear_history,
            migration_status,
            engine_version,
            health_check,
            update_engine,
            classify_link,
            auth_status,
            test_proxy,
            open_guide,
            app_version,
            check_for_update,
            open_link,
            read_clipboard_text,
            fetch_metadata,
            cancel_metadata,
            fetch_thumbnail,
            toggle_support,
            add_to_queue,
            add_playlist,
            pause_job,
            resume_job,
            cancel_job,
            retry_job,
            restart_job,
            pause_all,
            resume_all,
            dismiss_job,
            get_queue,
            open_file,
            show_in_folder,
            copy_file_path,
            set_quit_guard,
            confirm_quit
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| match event {
            // kill live download children on exit so quitting doesn't orphan
            // yt-dlp/ffmpeg to keep writing files after the window is gone;
            // the queue stops its own children and saves itself first (Q-10)
            tauri::RunEvent::Exit => {
                if let Some(state) = app.try_state::<AppState>() {
                    state.queue.shutdown_quit();
                    if let Ok(mut guard) = state.child.lock()
                        && let Some(child) = guard.as_mut()
                    {
                        let _ = child.kill();
                        let _ = child.wait();
                    }
                }
            }
            // Q-10: with the quit guard enabled and unfinished jobs, the
            // close is prevented and `quitRequested { unfinished }` goes to
            // the UI; guard off (the default) closes exactly as before.
            tauri::RunEvent::WindowEvent {
                event: tauri::WindowEvent::CloseRequested { api, .. },
                ..
            } => {
                if let Some(state) = app.try_state::<AppState>()
                    && let quit_guard::QuitDecision::Ask { unfinished } =
                        quit_guard::decide(state.quit_guard.enabled(), state.queue.unfinished_count())
                {
                    api.prevent_close();
                    let _ = app.emit(EVENT, DownloadEvent::QuitRequested { unfinished });
                }
            }
            _ => {}
        });
}
