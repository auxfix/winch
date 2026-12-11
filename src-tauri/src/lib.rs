use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use downloader::{
    build_args, classify_is_cookie_issue, parse_error_line, parse_final_file, parse_progress_line,
    run_engine_tracked, should_retry_without_cookies, DownloadMode, EngineConfig,
};
use history::{HistoryEntry, HistoryStore};
use serde::Serialize;
use settings::{Settings, SettingsStore};
use tauri::{AppHandle, Emitter, Manager, State};

mod downloader;
mod engine;
mod health;
mod history;
mod migrate;
mod platform;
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
        message: String,
        stderr_tail: String,
        cookie_issue: bool,
    },
    /// Non-progress engine narrative (warnings, retries) for the live log.
    Log {
        line: String,
    },
}

const EVENT: &str = "download-event";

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
fn update_engine(app: AppHandle) -> Result<String, String> {
    let os = if cfg!(windows) { "windows" } else { "linux" };
    let json = reqwest::blocking::Client::builder()
        .user_agent("winch")
        .build()
        .map_err(|e| e.to_string())?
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
    updater::download_to_file(&pick.url, &dest, |candidate| {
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

#[tauri::command]
fn set_settings(state: State<AppState>, settings: Settings) -> Result<(), String> {
    lock(&state.store).save(&settings)
}

#[tauri::command]
fn set_cookie_file(state: State<AppState>, path: String) -> Result<(), String> {
    let store = lock(&state.store);
    // merge over current settings so save_path survives
    let mut current = store.load();
    current.cookie_file = Some(path);
    store.save(&current)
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
    let (engine_path, engine_dir) = resolved_engine(&app, &settings);
    let mut config = EngineConfig {
        engine_path,
        engine_dir: engine_dir.map(|p| p.to_string_lossy().to_string()),
        save_path: settings.save_path,
        cookie_file: settings.cookie_file,
        cookie_mode: settings.cookie_mode,
    };

    let app = app.clone();
    let running = state.running.clone();
    let history = state.history.clone();
    let child_slot = state.child.clone();
    std::thread::spawn(move || {
        let _ = app.emit(EVENT, DownloadEvent::Started { url: url.clone() });
        let mut last_error: Option<String>;
        let mut final_file: Option<String>;

        // cookies are optional: if the chrome attempt fails for a cookie reason,
        // retry exactly once with no cookies before surfacing the failure
        let mut used_chrome =
            config.cookie_file.is_none() && config.cookie_mode.as_deref() != Some("none");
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
                    record_history(
                        &history,
                        &app,
                        &history_entry(&url, &mode, false, "could not start engine", None),
                    );
                    let _ = app.emit(
                        EVENT,
                        DownloadEvent::Finished {
                            ok: false,
                            message: format!("could not start engine: {e}"),
                            stderr_tail: format!("could not start engine: {e}"),
                            cookie_issue: false,
                        },
                    );
                    return;
                }
            };

            if should_retry_without_cookies(used_chrome, handle.ok, &handle.stderr_tail)
                && !retried_without_cookies
            {
                retried_without_cookies = true;
                used_chrome = false;
                config.cookie_file = None;
                config.cookie_mode = Some("none".to_string());
                let _ = app.emit(
                    EVENT,
                    DownloadEvent::Log {
                        line: "Chrome cookies unavailable — retrying without cookies".to_string(),
                    },
                );
                continue 'attempts;
            }

            break 'attempts handle;
        };

        let message = if handle.ok {
            String::new()
        } else {
            last_error.unwrap_or_else(|| "download failed".to_string())
        };
        record_history(
            &history,
            &app,
            &history_entry(&url, &mode, handle.ok, &message, final_file),
        );
        let _ = app.emit(
            EVENT,
            DownloadEvent::Finished {
                ok: handle.ok,
                message,
                cookie_issue: classify_is_cookie_issue(&handle.stderr_tail),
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
            classify_link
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
