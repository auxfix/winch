//! The metadata command (M-2): run the engine in metadata-only mode —
//! it downloads nothing and writes nothing — with the platform's cookie
//! source and proxy applied, a hard 25 s timeout, and per-request
//! cancellation. Live streams are recognisable in the result so the UI
//! can refuse them (M-6). Engine failures go through PR 4's classifier.
//!
//! Pure parts (argv building, JSON parsing, failure classification) are
//! unit-tested without network from small fixture strings.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::errors::{self, ClassifiedError, Phase};
use crate::platform::Platform;
use serde::Serialize;

/// Hard cap on the metadata probe (M-2).
pub const METADATA_TIMEOUT: Duration = Duration::from_secs(25);

/// The first 100 entries of a playlist reach the preview (M-5); the
/// total count travels separately.
pub const PLAYLIST_PREVIEW: u32 = 100;

/// How the preview runs the engine: same connection surface as a
/// download (cookies + proxy + P-7 impersonate), no output flags.
#[derive(Debug, Clone, Default)]
pub struct MetadataConfig {
    pub cookie_file: Option<String>,
    /// "none" | "browser"; None behaves as none (no cookie flags).
    pub cookie_mode: Option<String>,
    pub proxy: Option<String>,
    pub impersonate: bool,
}

/// The metadata-only argv (M-2): `--dump-single-json` with a flat,
/// bounded playlist listing downloads nothing.
pub fn metadata_args(config: &MetadataConfig, url: &str) -> Vec<String> {
    let mut args: Vec<String> = [
        "--dump-single-json",
        "--flat-playlist",
        "--playlist-items",
        &format!("1-{PLAYLIST_PREVIEW}"),
        "--no-warnings",
        "--skip-download",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    if let Some(file) = &config.cookie_file {
        args.extend(["--cookies".to_string(), file.clone()]);
    } else if matches!(config.cookie_mode.as_deref(), Some("browser") | Some("chrome")) {
        args.extend(["--cookies-from-browser".to_string(), "chrome".to_string()]);
    }
    if let Some(addr) = &config.proxy {
        args.extend(["--proxy".to_string(), addr.clone()]);
    }
    if config.impersonate {
        args.extend(["--impersonate".to_string(), "chrome".to_string()]);
    }
    args.push("--".to_string());
    args.push(url.to_string());
    args
}

/// The preview payload (M-3): camelCase over the wire.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MetadataInfo {
    pub platform: Platform,
    pub title: String,
    pub channel: Option<String>,
    /// Seconds.
    pub duration_secs: Option<u64>,
    pub thumbnail: Option<String>,
    /// `video` | `audio` | `playlist` | `live`.
    pub kind: &'static str,
    /// M-6: live streams are refused before download.
    pub is_live: bool,
    /// Available heights, sorted descending, deduplicated.
    pub heights: Vec<u32>,
    pub playlist: Option<PlaylistInfo>,
    /// Estimated size in bytes when the engine reports one.
    pub estimated_bytes: Option<u64>,
    /// "YYYYMMDD" — feeds the `{year}`/`{date}` template tokens.
    pub upload_date: Option<String>,
    /// The engine's own id — feeds the `{id}` template token.
    pub video_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistInfo {
    pub total: u32,
    pub entries: Vec<PlaylistEntry>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistEntry {
    pub id: String,
    pub title: String,
    pub duration_secs: Option<u64>,
}

/// The classified failure of a metadata run (M-4: the preview error
/// uses §6.8's messages).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MetadataError {
    pub class: String,
    pub sentence: String,
    /// The raw engine line the classification came from.
    pub message: String,
}

impl From<ClassifiedError> for MetadataError {
    fn from(c: ClassifiedError) -> Self {
        MetadataError {
            class: c.class.as_str().to_string(),
            sentence: c.sentence,
            message: String::new(),
        }
    }
}

/// Parse one `--dump-single-json` document. The JSON may be preceded by
/// stray output — parsing starts at the first `{`. `None` = not JSON.
pub fn parse_metadata(platform: Platform, stdout: &str) -> Option<MetadataInfo> {
    let json = &stdout[stdout.find('{')?..];
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    Some(match v.get("_type").and_then(|t| t.as_str()) {
        Some("playlist") => playlist_info(platform, &v),
        _ => media_info(platform, &v),
    })
}

fn as_u64(v: &serde_json::Value) -> Option<u64> {
    v.as_f64().map(|f| f.max(0.0) as u64).or_else(|| v.as_u64())
}

fn opt_str(v: &serde_json::Value, key: &str) -> Option<String> {
    v.get(key)
        .and_then(|x| x.as_str())
        .map(|s| s.to_string())
        .filter(|s| !s.is_empty())
}

fn media_info(platform: Platform, v: &serde_json::Value) -> MetadataInfo {
    let is_live = v.get("is_live").and_then(|x| x.as_bool()).unwrap_or(false);
    let formats = v.get("formats").and_then(|f| f.as_array());
    // heights of every video-capable format, descending, deduplicated
    let mut heights: Vec<u32> = formats
        .map(|fs| {
            fs.iter()
                .filter(|f| {
                    f.get("vcodec")
                        .and_then(|c| c.as_str())
                        .map(|c| c != "none")
                        .unwrap_or(false)
                })
                .filter_map(|f| f.get("height").and_then(|h| h.as_f64()))
                .map(|h| h as u32)
                .collect()
        })
        .unwrap_or_default();
    heights.sort_unstable();
    heights.dedup();
    heights.reverse();
    // audio-only: video-capable formats exist but none carries a real
    // video stream height, or the engine reports none at all
    let audio_only = heights.is_empty() && !is_live;
    let kind = if is_live {
        "live"
    } else if audio_only {
        "audio"
    } else {
        "video"
    };
    // best available size estimate: the engine's own top-level figure,
    // else the largest per-format figure
    let estimated = as_u64(v.get("filesize_approx").unwrap_or(&serde_json::Value::Null))
        .or_else(|| as_u64(v.get("filesize").unwrap_or(&serde_json::Value::Null)))
        .or_else(|| {
            formats?
                .iter()
                .filter_map(|f| {
                    f.get("filesize_approx")
                        .or_else(|| f.get("filesize"))
                        .and_then(as_u64)
                })
                .max()
        });
    MetadataInfo {
        platform,
        title: opt_str(v, "title").unwrap_or_default(),
        channel: opt_str(v, "channel").or_else(|| opt_str(v, "uploader")),
        duration_secs: v.get("duration").and_then(as_u64),
        thumbnail: opt_str(v, "thumbnail"),
        kind,
        is_live,
        heights,
        playlist: None,
        estimated_bytes: estimated,
        upload_date: opt_str(v, "upload_date"),
        video_id: opt_str(v, "id"),
    }
}

fn playlist_info(platform: Platform, v: &serde_json::Value) -> MetadataInfo {
    let entries = v
        .get("entries")
        .and_then(|e| e.as_array())
        .cloned()
        .unwrap_or_default();
    let total = v
        .get("playlist_count")
        .and_then(|c| c.as_u64())
        .map(|c| c as u32)
        .unwrap_or(entries.len() as u32);
    let preview: Vec<PlaylistEntry> = entries
        .iter()
        .take(PLAYLIST_PREVIEW as usize)
        .map(|e| PlaylistEntry {
            id: opt_str(e, "id").unwrap_or_default(),
            title: opt_str(e, "title").unwrap_or_default(),
            duration_secs: e.get("duration").and_then(as_u64),
        })
        .collect();
    // a flat playlist has no thumbnail of its own — the first entry's
    // thumbnail is the closest thing to a cover
    let thumbnail = opt_str(v, "thumbnail")
        .or_else(|| entries.first().and_then(|e| opt_str(e, "thumbnail")));
    MetadataInfo {
        platform,
        title: opt_str(v, "title").unwrap_or_default(),
        channel: opt_str(v, "channel").or_else(|| opt_str(v, "uploader")),
        duration_secs: None,
        thumbnail,
        kind: "playlist",
        is_live: false,
        heights: Vec::new(),
        playlist: Some(PlaylistInfo { total, entries: preview }),
        estimated_bytes: None,
        upload_date: opt_str(v, "upload_date"),
        video_id: opt_str(v, "id"),
    }
}

/// A small YouTube oEmbed answer — the queue's metadata fallback when
/// yt-dlp's anonymous metadata probe hits YouTube's intermittent bot-check
/// (the download itself may still pass; without a title/thumbnail the job
/// was named after the URL and had no picture). oEmbed needs no cookies.
#[derive(Debug, Clone, PartialEq)]
pub struct OEmbedInfo {
    pub title: String,
    pub channel: Option<String>,
    pub thumbnail: Option<String>,
    pub video_id: Option<String>,
}

fn percent_encode_query(value: &str) -> String {
    let mut out = String::with_capacity(value.len() * 2);
    for b in value.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(b as char);
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// The public YouTube oEmbed endpoint for one video URL.
pub fn youtube_oembed_url(url: &str) -> String {
    format!(
        "https://www.youtube.com/oembed?url={}&format=json",
        percent_encode_query(url)
    )
}

/// Parse YouTube's oEmbed JSON: title is required; channel, https
/// thumbnail and the video id (from `/vi/<id>/` in the thumbnail URL)
/// are optional.
pub fn parse_oembed(body: &str) -> Option<OEmbedInfo> {
    let v: serde_json::Value = serde_json::from_str(body).ok()?;
    let title = opt_str(&v, "title")?;
    let thumbnail = opt_str(&v, "thumbnail_url").filter(|u| u.starts_with("https://"));
    let video_id = thumbnail.as_deref().and_then(|u| {
        let rest = u.split("/vi/").nth(1)?;
        let id = rest.split('/').next()?.trim();
        (!id.is_empty()).then(|| id.to_string())
    });
    Some(OEmbedInfo {
        title,
        channel: opt_str(&v, "author_name"),
        thumbnail,
        video_id,
    })
}

/// Fetch and parse the public YouTube oEmbed answer. Bounded, proxy-aware
/// and silent on any failure — this is a best-effort fallback only.
pub fn fetch_youtube_oembed(url: &str, proxy: Option<&str>) -> Option<OEmbedInfo> {
    let proxy = proxy.map(str::to_string).filter(|a| !a.trim().is_empty());
    let mut builder = reqwest::blocking::Client::builder().timeout(Duration::from_secs(10));
    if let Some(addr) = proxy.as_deref() {
        builder = builder.proxy(reqwest::Proxy::all(addr).ok()?);
    }
    let client = builder.build().ok()?;
    let response = client
        .get(youtube_oembed_url(url))
        .header(reqwest::header::USER_AGENT, "Winch")
        .send()
        .ok()?;
    if !response.status().is_success() {
        return None;
    }
    parse_oembed(&response.text().ok()?)
}

/// The failure classification for a metadata run: engine output through
/// the one classifier (run phase — the engine started and answered).
pub fn classify_failure(tail: &str, platform: Platform) -> ClassifiedError {
    errors::classify(tail, platform, Phase::Run)
}

/// Whether this config reads the browser's cookie store: no cookies.txt
/// file and an explicit browser mode (`None` means no cookies and never
/// retries — #52).
fn uses_browser_cookies(config: &MetadataConfig) -> bool {
    config.cookie_file.is_none()
        && matches!(config.cookie_mode.as_deref(), Some("browser") | Some("chrome"))
}

/// The fallback probe config: the same run, signed out (A-4).
fn without_browser_cookies(config: &MetadataConfig) -> MetadataConfig {
    let mut config = config.clone();
    config.cookie_mode = Some("none".to_string());
    config
}

/// A-4 for the preview: run the metadata probe; when a BROWSER cookie
/// source was configured and the first attempt fails in the
/// cookie-store-missing family ("could not find chrome cookies
/// database in …"), retry EXACTLY ONCE without the browser flag — same
/// request id, same timeout, same cancel rules, so a cancelled or
/// timed-out first attempt never retries. `probe` is the engine runner
/// (the real [`run`] in lib.rs, a scripted stub in tests); returns the
/// final outcome and how many attempts ran.
pub fn run_with_browser_fallback(
    config: &MetadataConfig,
    url: &str,
    probe: &mut dyn FnMut(&[String]) -> RunOutcome,
) -> (RunOutcome, usize) {
    let first = probe(&metadata_args(config, url));
    if let RunOutcome::Failed(tail) = &first
        && uses_browser_cookies(config)
        && errors::is_cookie_store_missing(tail)
    {
        let second = probe(&metadata_args(&without_browser_cookies(config), url));
        return (second, 2);
    }
    (first, 1)
}

// --- cancellation registry (M-2: a 25 s timeout that can be cancelled) ---

fn registry() -> &'static Mutex<HashMap<String, Arc<AtomicBool>>> {
    use std::sync::OnceLock;
    static REGISTRY: OnceLock<Mutex<HashMap<String, Arc<AtomicBool>>>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Cancel an in-flight metadata run by request id; a finished or
/// unknown id is a no-op.
pub fn cancel(request_id: &str) {
    if let Some(flag) = registry()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(request_id)
    {
        flag.store(true, Ordering::SeqCst);
    }
}

/// Why a metadata run did not produce JSON.
#[derive(Debug, Clone, PartialEq)]
pub enum RunOutcome {
    Json(String),
    Cancelled,
    Timeout,
    /// The engine exited non-zero (or without JSON); the tail feeds the
    /// classifier.
    Failed(String),
}

/// Run the engine for metadata and collect stdout, bounded by `timeout`
/// and the cancel flag (M-2). Blocks the calling thread — the command
/// is `async`, so that is a worker, not the main thread.
pub fn run(
    engine_path: &std::path::Path,
    args: &[String],
    request_id: &str,
    timeout: Duration,
    env_path: Option<std::ffi::OsString>,
) -> RunOutcome {
    let cancelled = Arc::new(AtomicBool::new(false));
    registry()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(request_id.to_string(), cancelled.clone());

    let mut cmd = std::process::Command::new(engine_path);
    cmd.args(args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    crate::downloader::hide_console_window(&mut cmd);
    if let Some(p) = env_path {
        cmd.env("PATH", p);
    }
    let Ok(mut child) = cmd.spawn() else {
        registry()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(request_id);
        return RunOutcome::Failed("could not start engine".to_string());
    };

    // stdout + stderr collectors so the pipes never back up a blocked engine.
    // Results come over channels with a bounded receive after the child ends:
    // a grandchild that inherited the pipes must never pin the probe forever
    // (#61 — a metadata run that appeared to hang the app).
    let (out_tx, out_rx) = std::sync::mpsc::channel();
    let (err_tx, err_rx) = std::sync::mpsc::channel();
    {
        let mut out = child.stdout.take().expect("stdout piped");
        std::thread::spawn(move || {
            use std::io::Read;
            let mut buf = String::new();
            let _ = out.read_to_string(&mut buf);
            let _ = out_tx.send(buf);
        });
    }
    {
        let mut err = child.stderr.take().expect("stderr piped");
        std::thread::spawn(move || {
            use std::io::Read;
            let mut buf = Vec::new();
            let _ = err.read_to_end(&mut buf);
            let _ = err_tx.send(String::from_utf8_lossy(&buf).to_string());
        });
    }

    let deadline = Instant::now() + timeout;
    let status = loop {
        if cancelled.load(Ordering::SeqCst) {
            let _ = child.kill();
            let _ = child.wait();
            break None;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            break None;
        }
        match child.try_wait() {
            Ok(Some(st)) => break Some(st),
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(_) => break None,
        }
    };

    registry()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .remove(request_id);

    // Killed by timeout or cancellation: do not wait on pipe readers at all
    // if the child left something behind holding them open.
    let Some(status) = status else {
        return if cancelled.load(Ordering::SeqCst) {
            RunOutcome::Cancelled
        } else {
            RunOutcome::Timeout
        };
    };
    let output_deadline = Instant::now() + Duration::from_secs(1);
    let remaining = || {
        output_deadline
            .checked_duration_since(Instant::now())
            .unwrap_or_default()
    };
    let stdout = out_rx.recv_timeout(remaining()).unwrap_or_default();
    let tail = err_rx.recv_timeout(remaining()).unwrap_or_default();
    if status.success() && !stdout.trim().is_empty() {
        // exit 0 with no JSON is still a failure to preview
        RunOutcome::Json(stdout)
    } else {
        let tail = if tail.trim().is_empty() {
            stdout.trim().to_string()
        } else {
            tail
        };
        RunOutcome::Failed(tail)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIDEO_JSON: &str = r#"{"_type":"video","id":"abc123","title":"A Song 🎵","channel":"C sharper","uploader":"fallback uploader","duration":213.5,"thumbnail":"https://i.ytimg.com/vi/abc/hq.jpg","is_live":false,"formats":[
        {"format_id":"18","vcodec":"avc1.64001F","acodec":"mp4a.40.2","height":360,"filesize_approx":10485760},
        {"format_id":"137","vcodec":"avc1.640028","acodec":"none","height":1080,"filesize_approx":52428800},
        {"format_id":"248","vcodec":"vp9","acodec":"none","height":1080},
        {"format_id":"140","vcodec":"none","acodec":"mp4a.40.2","height":null,"filesize_approx":3145728},
        {"format_id":"271","vcodec":"vp9","acodec":"none","height":1440,"filesize_approx":104857600}
    ]}"#;

    const AUDIO_JSON: &str = r#"{"_type":"video","id":"aud1","title":"Only audio","duration":30,"formats":[
        {"format_id":"140","vcodec":"none","acodec":"mp4a.40.2","filesize":123456}
    ]}"#;

    const LIVE_JSON: &str = r#"{"_type":"video","id":"live1","title":"News stream","channel":"News","is_live":true,"duration":null,"formats":[
        {"format_id":"93","vcodec":"h264","acodec":"mp4a","height":360}
    ]}"#;

    const PLAYLIST_JSON: &str = r#"{"_type":"playlist","id":"PL1","title":"My playlist","playlist_count":250,"entries":[
        {"_type":"url","id":"v1","title":"First","duration":100,"thumbnail":"https://t/1.jpg"},
        {"_type":"url","id":"v2","title":"Second","duration":null}
    ]}"#;

    fn platform() -> Platform {
        Platform::Youtube
    }

    // --- argv building (with and without cookie/proxy) ----------------------

    #[test]
    fn metadata_args_download_nothing_and_bound_the_playlist() {
        let args = metadata_args(&MetadataConfig::default(), "https://youtu.be/abc");
        for flag in [
            "--dump-single-json",
            "--flat-playlist",
            "--skip-download",
        ] {
            assert!(args.contains(&flag.to_string()), "{flag} must be present");
        }
        // bounded listing: first 100 entries only
        let pos = args.iter().position(|a| a == "--playlist-items").unwrap();
        assert_eq!(args[pos + 1], "1-100");
        // the URL is last, after `--`
        assert_eq!(args.last().unwrap(), "https://youtu.be/abc");
        assert_eq!(args[args.len() - 2], "--");
    }

    #[test]
    fn metadata_args_carry_cookies_proxy_and_impersonate() {
        let config = MetadataConfig {
            cookie_file: Some("/tmp/cookies.txt".into()),
            cookie_mode: Some("file".into()),
            proxy: Some("socks5h://127.0.0.1:9050".into()),
            impersonate: true,
        };
        let args = metadata_args(&config, "https://youtu.be/abc");
        let (pos, v) = (args.iter().position(|a| a == "--cookies").unwrap(), &args);
        assert_eq!(v[pos + 1], "/tmp/cookies.txt");
        // a cookie file suppresses the browser-store default
        assert!(!args.contains(&"--cookies-from-browser".to_string()));
        let pos = args.iter().position(|a| a == "--proxy").unwrap();
        assert_eq!(args[pos + 1], "socks5h://127.0.0.1:9050");
        assert!(args.contains(&"--impersonate".to_string()));

        // negative: no proxy, impersonate off, no cookie source → none of
        // those flags appear (#52: default is cookie-free)
        let plain = metadata_args(
            &MetadataConfig { impersonate: false, ..MetadataConfig::default() },
            "https://youtu.be/abc",
        );
        assert!(!plain.contains(&"--proxy".to_string()));
        assert!(!plain.contains(&"--impersonate".to_string()));
        assert!(!plain.contains(&"--cookies-from-browser".to_string()));
        assert!(!plain.contains(&"--cookies".to_string()));
        // an explicit browser mode still passes the Chrome store
        let browser = metadata_args(&browser_config(), "https://youtu.be/abc");
        let i = browser
            .iter()
            .position(|a| a == "--cookies-from-browser")
            .unwrap();
        assert_eq!(browser[i + 1], "chrome");
    }

    // --- JSON parsing fixtures ----------------------------------------------

    #[test]
    fn parses_single_video_with_sorted_unique_heights() {
        let m = parse_metadata(platform(), VIDEO_JSON).unwrap();
        assert_eq!(m.kind, "video");
        assert!(!m.is_live);
        assert_eq!(m.title, "A Song 🎵");
        assert_eq!(m.channel.as_deref(), Some("C sharper"));
        assert_eq!(m.duration_secs, Some(213));
        assert_eq!(m.thumbnail.as_deref(), Some("https://i.ytimg.com/vi/abc/hq.jpg"));
        // sorted descending, deduplicated, audio-only heights excluded
        assert_eq!(m.heights, vec![1440, 1080, 360]);
        // the largest per-format estimate is the estimate
        assert_eq!(m.estimated_bytes, Some(104857600));
        assert!(m.playlist.is_none());
        assert_eq!(m.video_id.as_deref(), Some("abc123"));
        assert_eq!(m.upload_date, None);
    }

    #[test]
    fn parses_audio_only_video() {
        let m = parse_metadata(platform(), AUDIO_JSON).unwrap();
        assert_eq!(m.kind, "audio");
        assert!(!m.is_live);
        assert!(m.heights.is_empty());
        assert_eq!(m.estimated_bytes, Some(123456));
    }

    #[test]
    fn parses_live_stream_as_live() {
        let m = parse_metadata(platform(), LIVE_JSON).unwrap();
        assert_eq!(m.kind, "live");
        assert!(m.is_live, "M-6: the UI must be able to refuse live");
        assert_eq!(m.heights, vec![360]);
        assert_eq!(m.duration_secs, None);
    }

    #[test]
    fn parses_playlist_with_bounded_entries_and_total() {
        let m = parse_metadata(platform(), PLAYLIST_JSON).unwrap();
        assert_eq!(m.kind, "playlist");
        let pl = m.playlist.as_ref().unwrap();
        assert_eq!(pl.total, 250);
        assert_eq!(pl.entries.len(), 2);
        assert_eq!(pl.entries[0].id, "v1");
        assert_eq!(pl.entries[0].title, "First");
        assert_eq!(pl.entries[0].duration_secs, Some(100));
        assert_eq!(pl.entries[1].duration_secs, None);
        // the first entry's thumbnail stands in for a playlist cover
        assert_eq!(m.thumbnail.as_deref(), Some("https://t/1.jpg"));
    }

    #[test]
    fn playlist_preview_is_hard_capped_at_100_entries() {
        // 150 flat entries → exactly 100 come through, total stays 150
        let entries: Vec<String> = (0..150)
            .map(|i| {
                format!(r#"{{"_type":"url","id":"v{i}","title":"T{i}","duration":{i}}}"#)
            })
            .collect();
        let json = format!(
            r#"{{"_type":"playlist","title":"big","playlist_count":150,"entries":[{}]}}"#,
            entries.join(",")
        );
        let m = parse_metadata(platform(), &json).unwrap();
        let pl = m.playlist.unwrap();
        assert_eq!(pl.total, 150);
        assert_eq!(pl.entries.len(), 100);
    }

    #[test]
    fn stray_prefix_and_bad_json_are_handled() {
        // engine noise before the JSON must not break parsing
        let m = parse_metadata(platform(), "[youtube] fetching\n{...real json omitted");
        assert!(m.is_none(), "the truncated object is not valid JSON");
        let v = format!("warning line\n{VIDEO_JSON}");
        let m = parse_metadata(platform(), &v).unwrap();
        assert_eq!(m.title, "A Song 🎵");
        // not JSON at all
        assert!(parse_metadata(platform(), "total nonsense").is_none());
    }

    // --- oEmbed fallback (#59/#60) ------------------------------------------

    #[test]
    fn oembed_url_percent_encodes_the_video_url() {
        assert_eq!(
            youtube_oembed_url("https://www.youtube.com/watch?v=z_NSw3aLWwk"),
            "https://www.youtube.com/oembed?url=https%3A%2F%2Fwww.youtube.com%2Fwatch%3Fv%3Dz_NSw3aLWwk&format=json"
        );
    }

    #[test]
    fn parses_oembed_title_channel_thumbnail_and_id() {
        let body = r#"{"title":"ChatGPT Skydive is truly a game changer!","author_name":"Maximilian Schwarzm\u00fcller","thumbnail_url":"https://i.ytimg.com/vi/z_NSw3aLWwk/hqdefault.jpg","provider_name":"YouTube"}"#;
        let o = parse_oembed(body).unwrap();
        assert_eq!(o.title, "ChatGPT Skydive is truly a game changer!");
        assert_eq!(o.channel.as_deref(), Some("Maximilian Schwarzmüller"));
        assert_eq!(
            o.thumbnail.as_deref(),
            Some("https://i.ytimg.com/vi/z_NSw3aLWwk/hqdefault.jpg")
        );
        assert_eq!(o.video_id.as_deref(), Some("z_NSw3aLWwk"));
    }

    #[test]
    fn oembed_rejects_bad_or_insecure_answers() {
        assert!(parse_oembed("not json").is_none());
        assert!(parse_oembed(r#"{"author_name":"Nobody"}"#).is_none());
        assert!(parse_oembed(r#"{"title":""}"#).is_none());
        let insecure = parse_oembed(
            r#"{"title":"Video","thumbnail_url":"http://i.ytimg.com/vi/x/hq.jpg"}"#,
        )
        .unwrap();
        assert_eq!(insecure.thumbnail, None);
        assert_eq!(insecure.video_id, None);
    }

    // --- error classification -------------------------------------------------

    #[test]
    fn age_restricted_failure_classifies_as_auth_required() {
        let tail = "ERROR: [youtube] abc: Sign in to confirm your age. \
                    This video may be inappropriate for some users.";
        let c = classify_failure(tail, platform());
        assert_eq!(c.class, errors::ErrorClass::AuthRequired);
        assert!(!c.sentence.is_empty());
    }

    #[test]
    fn not_a_video_failure_classifies_through_the_classifier() {
        let c = classify_failure("ERROR: Unsupported URL: https://example.invalid/x", platform());
        assert_eq!(c.class, errors::ErrorClass::UnsupportedUrl);
    }

    // --- cancel registry -------------------------------------------------------

    #[test]
    fn cancel_flips_the_registered_flag_and_ignores_unknown_ids() {
        let id = format!("req-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().subsec_nanos());
        cancel(&id); // unknown → no-op, must not panic
        registry()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(id.clone(), Arc::new(AtomicBool::new(false)));
        cancel(&id);
        let flag = registry()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&id)
            .unwrap()
            .clone();
        assert!(flag.load(Ordering::SeqCst));
        registry()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&id);
    }

    // --- A-4 for the preview: the cookie-store-missing fallback ---------------

    const ERR_NO_STORE: &str =
        "ERROR: could not find chrome cookies database in \"/home/u/.config/google-chrome\"";

    fn browser_config() -> MetadataConfig {
        MetadataConfig { cookie_mode: Some("browser".into()), ..Default::default() }
    }

    #[test]
    fn preview_retries_exactly_once_without_the_browser_flag() {
        let seen: Mutex<Vec<Vec<String>>> = Mutex::new(Vec::new());
        let mut attempt = 0;
        let probe = &mut |args: &[String]| -> RunOutcome {
            seen.lock().unwrap().push(args.to_vec());
            attempt += 1;
            if attempt == 1 {
                RunOutcome::Failed(ERR_NO_STORE.to_string())
            } else {
                RunOutcome::Json(VIDEO_JSON.to_string())
            }
        };
        let (outcome, attempts) = run_with_browser_fallback(
            &browser_config(),
            "https://www.youtube.com/watch?v=abc123",
            probe,
        );
        assert_eq!(attempts, 2, "the fallback runs exactly one extra attempt");
        assert!(matches!(outcome, RunOutcome::Json(_)), "the cookie-less retry succeeds");
        let seen = seen.lock().unwrap();
        assert_eq!(seen.len(), 2);
        assert!(
            seen[0].iter().any(|a| a == "--cookies-from-browser"),
            "the first attempt reads the browser store"
        );
        assert!(
            !seen[1].iter().any(|a| a == "--cookies-from-browser"),
            "the retry runs signed out: {:?}",
            seen[1]
        );
    }

    #[test]
    fn preview_without_a_browser_source_never_retries() {
        let configs = vec![
            MetadataConfig { cookie_mode: Some("none".into()), ..Default::default() },
            MetadataConfig {
                cookie_file: Some("c.txt".into()),
                cookie_mode: Some("file".into()),
                ..Default::default()
            },
        ];
        for config in configs {
            let mut calls = 0;
            let probe = &mut |_args: &[String]| -> RunOutcome {
                calls += 1;
                RunOutcome::Failed(ERR_NO_STORE.to_string())
            };
            let (_, attempts) = run_with_browser_fallback(
                &config,
                "https://www.youtube.com/watch?v=abc123",
                probe,
            );
            assert_eq!(attempts, 1, "no browser source, no retry ({config:?})");
            assert_eq!(calls, 1, "no browser source, no retry ({config:?})");
        }
    }

    #[cfg(unix)]
    #[test]
    fn run_does_not_hang_on_a_grandchild_holding_the_pipes() {
        let started = Instant::now();
        let outcome = run(
            std::path::Path::new("/bin/sh"),
            &["-c".to_string(), "(sleep 2) & exit 0".to_string()],
            &format!("grandchild-{}", std::process::id()),
            Duration::from_secs(5),
            None,
        );
        assert!(
            matches!(outcome, RunOutcome::Failed(_)),
            "no JSON on stdout, so this is a failure: {outcome:?}"
        );
        assert!(
            started.elapsed() < Duration::from_millis(1800),
            "must not wait for the inherited pipe: {:?}",
            started.elapsed()
        );
    }

    #[cfg(unix)]
    #[test]
    fn run_times_out_and_kills_a_hung_engine() {
        let started = Instant::now();
        let outcome = run(
            std::path::Path::new("/bin/sh"),
            &["-c".to_string(), "sleep 5".to_string()],
            &format!("timeout-{}", std::process::id()),
            Duration::from_millis(150),
            None,
        );
        assert_eq!(outcome, RunOutcome::Timeout);
        assert!(
            started.elapsed() < Duration::from_secs(2),
            "the timeout must return promptly: {:?}",
            started.elapsed()
        );
    }

    #[test]
    fn preview_other_failures_and_non_failures_never_retry() {
        let config = browser_config();
        let firsts = vec![
            RunOutcome::Failed("ERROR: Sign in to confirm you're not a bot".to_string()),
            RunOutcome::Timeout,
            RunOutcome::Cancelled,
            RunOutcome::Json(VIDEO_JSON.to_string()),
        ];
        for first in firsts {
            let mut calls = 0;
            let probe = &mut |_args: &[String]| -> RunOutcome {
                calls += 1;
                if calls == 1 {
                    first.clone()
                } else {
                    panic!("a {first:?} first attempt must not retry")
                }
            };
            let (outcome, attempts) = run_with_browser_fallback(
                &config,
                "https://www.youtube.com/watch?v=abc123",
                probe,
            );
            assert_eq!(attempts, 1, "no retry after {first:?}");
            assert_eq!(calls, 1, "no retry after {first:?}");
            assert_eq!(outcome, first);
        }
    }
}
