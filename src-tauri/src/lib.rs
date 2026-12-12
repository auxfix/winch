use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use auth::ResolvedAuth;
use downloader::{
    build_args, parse_error_line, parse_final_file, parse_progress_line, run_engine_tracked,
    should_retry_without_cookies, DownloadMode, EngineConfig,
};
use history::{HistoryEntry, HistoryStore};
use platform::Platform;
use serde::Serialize;
use settings::{Settings, SettingsStore};
use tauri::{AppHandle, Emitter, Manager, State};

mod auth;
mod downloader;
mod engine;
mod errors;
mod health;
mod history;
mod migrate;
mod platform;
mod proxy;
mod settings;
mod updater;

struct AppState {
    store: Mutex<SettingsStore>,
    running: Arc<AtomicBool>,
    history: Arc<HistoryStore>,
    /// Outcome of the one-time 0.0.x data import (ran during setup, before
    /// anything read settings or history); surfaced via `migration_status`.
    migration: migrate::MigrationReport,
    /// The live download child process, kept so app exit can kill it instead
    /// of orphaning yt-dlp/ffmpeg to keep writing after the window closes.
    child: Arc<Mutex<Option<std::process::Child>>>,
}

/// Mutex lock that survives poisoning: one panic under the store lock must
/// not brick every later settings/history command.
fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase", tag = "type")]
enum DownloadEvent {
    Started {
        url: String,
    },
    Progress {
        pct: f64,
        speed: Option<String>,
        eta: Option<String>,
    },
    Finished {
        ok: bool,
        /// The parsed engine error line (kept for the history title fallback).
        message: String,
        /// E-1: the classifier's plain sentence — what the failure UI shows.
        sentence: String,
        /// E-1/E-4: the error class (`errors::ErrorClass::as_str`).
        error_class: String,
        /// E-3: the engine build is stale enough that updating may fix it.
        offer_update_engine: bool,
        stderr_tail: String,
    },
    /// Non-progress engine narrative (warnings, retries) for the live log.
    Log {
        line: String,
    },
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
fn resolved_engine(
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
fn update_engine(app: AppHandle, state: State<AppState>) -> Result<String, String> {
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
    let json = updater::blocking_client(proxy.as_deref())?
        .get(updater::latest_url())
        .send()
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .text()
        .map_err(|e| e.to_string())?;
    let pick = updater::pick_asset(&json, os).ok_or("no asset for this OS")?;
    let data_dir = app
        .path()
        .app_data_dir()
        .unwrap_or_else(|_| std::env::temp_dir());
    let dest = data_dir.join(engine_file_name());
    // download to a side file, verify it really is yt-dlp, then atomically
    // replace: resolve_engine prefers app-data over the bundled copy, so a
    // partial or wrong download written straight to `dest` would poison
    // every later download until the user manually clears the override
    updater::download_to_file(&pick.url, &dest, proxy.as_deref(), |candidate| {
        match health::probe_engine_version(candidate, Duration::from_secs(5)) {
            Some(v) if health::looks_like_ytdlp(&v) => Ok(()),
            Some(v) => Err(format!("downloaded engine is not yt-dlp (reported: {v})")),
            None => Err("downloaded engine failed verification".to_string()),
        }
    })?;
    Ok(pick.tag)
}

fn file_title(file: Option<&str>) -> Option<String> {
    file.and_then(|f| {
        std::path::Path::new(f)
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
    })
}

/// E-3 input: the age of the engine build in whole days, parsed from the
/// nightly version stamp ("2025.12.07.232815"). An unparseable or probing
/// failure yields 0 — no offer, never a wrong one.
fn engine_age_days(engine_path: &std::path::Path) -> u64 {
    health::probe_engine_version(engine_path, Duration::from_secs(5))
        .and_then(|v| errors::engine_age_days_now(&v))
        .unwrap_or(0)
}

fn history_entry(
    url: &str,
    mode: &str,
    ok: bool,
    message: &str,
    file_path: Option<String>,
) -> HistoryEntry {
    HistoryEntry {
        url: url.to_string(),
        title: file_title(file_path.as_deref()).unwrap_or_else(|| {
            // long robot-wall text pollutes the history list; truncate
            const TRUNC: usize = 80;
            if ok || message.is_empty() {
                url.to_string()
            } else {
                message.chars().take(TRUNC).collect::<String>()
            }
        }),
        mode: mode.to_string(),
        ok,
        ts: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0),
        file_path,
        error_class: None,
        error_message: None,
        engine_output: None,
    }
}

/// Persist a history entry without letting a write failure hide the download
/// result — but never silently either.
fn record_history(history: &HistoryStore, app: &AppHandle, entry: &HistoryEntry) {
    if let Err(e) = history.append(entry) {
        let _ = app.emit(
            EVENT,
            DownloadEvent::Log {
                line: format!("history write failed: {e}"),
            },
        );
    }
}

/// Settings plus the at-most-one migration notice; the UI shows the notice
/// once and the theme lives in the settings now.
#[tauri::command]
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

#[tauri::command]
fn set_settings(state: State<AppState>, settings: Settings) -> Result<(), String> {
    validate_settings(&settings)?;
    lock(&state.store).save(&settings)
}

/// The failure-banner pick (A-4's "Add cookies.txt" path): a global-shaped
/// shortcut that lands the file where the A-3 migration put the 0.0.x
/// source — YouTube AND the Other-sites default — so one pick covers both
/// surfaces; per-platform sources stay adjustable in Settings. The file is
/// validated (A-5) and refused with the reason key when invalid.
#[tauri::command]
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

#[tauri::command]
fn get_history(state: State<AppState>) -> Vec<HistoryEntry> {
    state.history.load()
}

/// Whether the one-time 0.0.x import ran at startup and how much it carried;
/// the frontend shows a dismissible banner once when `imported` is true.
#[tauri::command]
fn migration_status(state: State<AppState>) -> migrate::MigrationReport {
    state.migration.clone()
}

#[tauri::command]
fn start_download(
    app: AppHandle,
    state: State<AppState>,
    url: String,
    mode: String,
) -> Result<(), String> {
    if state.running.swap(true, Ordering::SeqCst) {
        return Err("A download is already running".into());
    }

    let dmode = match mode.as_str() {
        "audio" => DownloadMode::Audio,
        "video" => DownloadMode::Video,
        _ => {
            state.running.store(false, Ordering::SeqCst);
            return Err(format!("unknown mode: {mode}"));
        }
    };
    let settings = lock(&state.store).load();
    let platform = platform::classify(&url).unwrap_or(Platform::Other);
    // A-2: the per-platform source through the resolution chain
    let resolved = auth::resolve(platform, &settings.auth);
    // A-5: a cookies.txt is validated again when a job starts — an invalid
    // file is refused with the reason key (the frontend maps it to prose)
    let cookie_file = match &resolved {
        ResolvedAuth::File(path) => {
            auth::validate_file(path).map_err(|p| p.as_str().to_string())?;
            Some(path.clone())
        }
        _ => None,
    };
    // X-1/X-3: the platform override wins over the global address
    let proxy_addr = proxy::effective(platform, &settings.proxy, &settings.proxy_overrides);
    let (engine_path, engine_dir) = resolved_engine(&app, &settings);
    let mut config = EngineConfig {
        engine_path,
        engine_dir: engine_dir.map(|p| p.to_string_lossy().to_string()),
        save_path: settings.save_path,
        cookie_file,
        cookie_mode: Some(
            if resolved == ResolvedAuth::Browser { "browser" } else { "none" }.to_string(),
        ),
        proxy: proxy_addr,
    };

    let app = app.clone();
    let running = state.running.clone();
    let history = state.history.clone();
    let child_slot = state.child.clone();
    std::thread::spawn(move || {
        let _ = app.emit(EVENT, DownloadEvent::Started { url: url.clone() });
        // X-5: the address reaches the log only in its masked form
        if let Some(addr) = &config.proxy {
            let _ = app.emit(
                EVENT,
                DownloadEvent::Log {
                    line: format!("Using proxy {}", proxy::mask(addr)),
                },
            );
        }
        let mut last_error: Option<String>;
        let mut final_file: Option<String>;

        // A-4, per platform: a cookie-shaped failure is retried once without
        // cookies; if that fails too, the classifier's auth_required error
        // (action "Add cookies.txt") surfaces
        let mut used_cookies = resolved != ResolvedAuth::None;
        let mut retried_without_cookies = false;

        let handle = 'attempts: loop {
            last_error = None;
            final_file = None;
            let args = build_args(&config, &url, dmode);

            let mut cmd = std::process::Command::new(&config.engine_path);
            cmd.args(&args);
            // bundled siblings (ffmpeg/ffprobe/deno) must be findable by the
            // engine subprocesses; Tauri app bundles don't carry them on PATH
            if let Some(dir) = &config.engine_dir {
                let sep = if cfg!(windows) { ";" } else { ":" };
                let current = std::env::var_os("PATH").unwrap_or_default();
                let mut paths = vec![std::path::PathBuf::from(dir)];
                paths.extend(std::env::split_paths(&current));
                cmd.env(
                    "PATH",
                    std::env::join_paths(&paths)
                        .unwrap_or_else(|_| std::ffi::OsString::from(format!("{dir}{sep}"))),
                );
            }
            // Throttle progress events: yt-dlp can emit several --newline
            // lines per second and each one is a serde + IPC round-trip.
            // Emit on a time budget or a meaningful pct jump, whichever
            // comes first; the frontend renders the latest value it hears.
            let mut last_emit = Instant::now() - Duration::from_secs(60);
            let mut last_pct = f64::NEG_INFINITY;
            let result = run_engine_tracked(
                &mut cmd,
                &mut |line| {
                    if let Some(p) = parse_progress_line(line) {
                        let now = Instant::now();
                        if now.duration_since(last_emit) >= Duration::from_millis(100)
                            || (p.pct - last_pct).abs() >= 1.0
                        {
                            last_emit = now;
                            last_pct = p.pct;
                            let _ = app.emit(
                                EVENT,
                                DownloadEvent::Progress {
                                    pct: p.pct,
                                    speed: p.speed,
                                    eta: p.eta,
                                },
                            );
                        }
                        return;
                    }
                    // everything else is narrative: show it live in the engine log
                    let _ = app.emit(
                        EVENT,
                        DownloadEvent::Log {
                            line: line.to_string(),
                        },
                    );
                    if let Some(err) = parse_error_line(line) {
                        last_error = Some(err);
                    }
                    if let Some(file) = parse_final_file(line) {
                        final_file = Some(file);
                    }
                },
                &child_slot,
            );

            let handle = match result {
                Ok(r) => r,
                // spawn error: engine binary missing / not executable
                Err(e) => {
                    running.store(false, Ordering::SeqCst);
                    let text = format!("could not start engine: {e}");
                    // Launch phase: the engine binary itself is the problem
                    let c = errors::classify(&text, platform, errors::Phase::Launch);
                    let mut entry = history_entry(&url, &mode, false, &text, None);
                    entry.failure(c.class.as_str(), &c.sentence, &text);
                    record_history(&history, &app, &entry);
                    let _ = app.emit(
                        EVENT,
                        DownloadEvent::Finished {
                            ok: false,
                            message: text.clone(),
                            sentence: c.sentence,
                            error_class: c.class.as_str().to_string(),
                            offer_update_engine: false,
                            stderr_tail: text,
                        },
                    );
                    return;
                }
            };

            if should_retry_without_cookies(used_cookies, handle.ok, &handle.stderr_tail, platform)
                && !retried_without_cookies
            {
                retried_without_cookies = true;
                used_cookies = false;
                config.cookie_file = None;
                config.cookie_mode = Some("none".to_string());
                let _ = app.emit(
                    EVENT,
                    DownloadEvent::Log {
                        line: "Cookies unavailable — retrying without cookies".to_string(),
                    },
                );
                continue 'attempts;
            }

            break 'attempts handle;
        };

        let message = if handle.ok {
            String::new()
        } else {
            last_error.clone().unwrap_or_else(|| "download failed".to_string())
        };
        // E-1/E-4: classify the failure once — one sentence, one class
        let classified = if handle.ok {
            None
        } else {
            let text = format!("{}\n{}", message, handle.stderr_tail);
            Some(errors::classify(&text, platform, errors::Phase::Run))
        };
        let mut entry = history_entry(&url, &mode, handle.ok, &message, final_file);
        if let Some(c) = &classified {
            entry.failure(c.class.as_str(), &c.sentence, &handle.stderr_tail);
        }
        record_history(&history, &app, &entry);
        // E-3: auth/unsupported/not-found failures on a stale engine (older
        // than 14 days) additionally offer "Update engine"
        let offer_update_engine = classified.as_ref().is_some_and(|c| {
            errors::offers_update_engine(c.class, engine_age_days(&config.engine_path))
        });
        let _ = app.emit(
            EVENT,
            DownloadEvent::Finished {
                ok: handle.ok,
                message,
                sentence: classified
                    .as_ref()
                    .map(|c| c.sentence.clone())
                    .unwrap_or_default(),
                error_class: classified
                    .as_ref()
                    .map(|c| c.class.as_str().to_string())
                    .unwrap_or_default(),
                offer_update_engine,
                stderr_tail: handle.stderr_tail,
            },
        );
        running.store(false, Ordering::SeqCst);
    });

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    apply_linux_webkit_defaults();
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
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
            let store = SettingsStore::new(&config_dir.join("settings.json"));
            app.manage(AppState {
                store: Mutex::new(store),
                running: Arc::new(AtomicBool::new(false)),
                history: Arc::new(HistoryStore::new(&data_dir.join("history.json"))),
                migration,
                child: Arc::new(Mutex::new(None)),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_settings,
            set_settings,
            set_cookie_file,
            get_history,
            migration_status,
            start_download,
            engine_version,
            health_check,
            update_engine,
            classify_link,
            auth_status,
            test_proxy,
            open_guide
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            // kill a live download child on exit so quitting doesn't orphan
            // yt-dlp/ffmpeg to keep writing files after the window is gone
            if let tauri::RunEvent::Exit = event
                && let Some(state) = app.try_state::<AppState>()
                && let Ok(mut guard) = state.child.lock()
                && let Some(child) = guard.as_mut()
            {
                let _ = child.kill();
                let _ = child.wait();
            }
        });
}
