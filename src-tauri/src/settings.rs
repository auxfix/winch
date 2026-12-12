//! Settings persistence with a versioned schema (S-1…S-5). The current
//! schema version is written into the file; EVERY load goes through one
//! migration function (`migrate`) — the version-less 0.0.x format migrates
//! forward, unknown keys are preserved, an invalid value falls back to its
//! default and yields one non-blocking notice for the UI. Store behavior is
//! path-injectable so tests use a temp dir.
//!
//! The defaults table (S-3/S-4) lives in exactly one place: the `Default`
//! impl below, asserted row by row by `s3_defaults_table`.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

pub const SCHEMA_VERSION: u32 = 2;

/// `system | light | dark` (S-3 Interface). `null`/missing in the file
/// behaves as System — there is no carry-over from a 0.0.x install: its
/// theme choice lived in the old app's webview storage, which this app
/// never reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    #[serde(rename = "schemaVersion")]
    pub schema_version: u32,
    // --- Downloads (S-3) ---
    /// `None` = the system Downloads folder (resolved when a job starts).
    pub save_path: Option<String>,
    pub filename_template: String,
    pub subfolders: bool,
    // --- Output (F-1: audio-mp3 | audio-m4a | audio-original | video-mp4 |
    //     video-best | custom) ---
    /// First run: Video · Universal MP4 at 1080p; afterwards this remembers
    /// the last used preset.
    pub preset: String,
    /// Maximum resolution in p (F-1: it is a cap, never an upscale).
    pub resolution: u32,
    /// F-5 audio quality for the presets that convert:
    /// "auto" | "128" | "192" | "320".
    pub audio_bitrate: String,
    /// Custom-preset choices (§6.3 table); applied only when the
    /// remembered preset is `custom`.
    pub custom_container: String,   // "mp4" | "webm" | "mkv"
    pub custom_video_codec: String, // "" | "h264" | "vp9" | "av1" ("" = best)
    pub custom_audio_codec: String, // "" | "aac" | "mp3" | "opus" ("" = best)
    /// Frame-rate cap in fps; 0 = no cap.
    pub custom_fps_cap: u32,
    /// HDR policy: true = prefer SDR only.
    pub custom_sdr_only: bool,
    // --- Queue ---
    pub parallel_downloads: u32,
    pub parallel_per_platform: u32,
    pub retries: u32,
    pub stall_timeout_secs: u64,
    pub keep_partial: bool,
    // --- Post-processing (F-6) ---
    pub embed_metadata: bool,
    pub embed_chapters: bool,
    pub embed_cover: bool,
    // --- Network ---
    pub proxy: String,
    /// X-1: optional per-platform override of the global proxy address.
    pub proxy_overrides: ProxyOverrides,
    // --- Interface ---
    pub theme: Option<Theme>,
    // --- Authorization (A-1: per platform since PR 4; the two legacy keys
    //     below are only read by the A-3 migration, never at runtime) ---
    /// A cookie source per first-class platform + the Other-sites profile.
    pub auth: AuthSettings,
    pub cookie_file: Option<String>,
    /// "none" | "chrome" | "file"; absent (legacy) behaves as chrome.
    pub cookie_mode: Option<String>,
    /// Manual engine-binary override; empty string means "auto chain".
    pub engine_path: Option<String>,
    /// Keys this schema does not know (future or hand-edited) — kept on
    /// every load and written back unchanged on save (S-1).
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl Default for Settings {
    /// The one defaults table (S-4) — `s3_defaults_table` asserts it row by
    /// row against the assignment's S-3 table.
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            save_path: None, // the system Downloads folder
            filename_template: "{title}".into(),
            subfolders: true,
            preset: "video-mp4".into(), // Video · Universal MP4
            resolution: 1080,
            audio_bitrate: "auto".into(),
            custom_container: "mkv".into(),
            custom_video_codec: String::new(), // "best"
            custom_audio_codec: String::new(), // "best"
            custom_fps_cap: 0,                 // no cap
            custom_sdr_only: true,
            parallel_downloads: 2,
            parallel_per_platform: 1,
            retries: 2,
            stall_timeout_secs: 180,
            keep_partial: false,
            embed_metadata: true,
            embed_chapters: true,
            embed_cover: false,
            proxy: String::new(),
            proxy_overrides: ProxyOverrides::default(),
            theme: Some(Theme::System),
            auth: AuthSettings::table(),
            cookie_file: None,
            cookie_mode: None, // caller treats None as chrome
            engine_path: None,
            extra: Map::new(),
        }
    }
}

/// One per-platform cookie source (A-1). `mode` is one of
/// [`auth::MODES`](crate::auth::MODES): `default` (first-class platforms:
/// use the Other-sites profile), `browser` (Chrome), `file` (a cookies.txt
/// path), `none`. Only the path is stored (A-7) — the file is never copied.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CookieSource {
    pub mode: String,
    #[serde(default)]
    pub path: Option<String>,
}

impl Default for CookieSource {
    fn default() -> Self {
        Self { mode: "default".into(), path: None }
    }
}

/// A cookie source per first-class platform plus the Other-sites profile
/// (A-1). The DEFAULT TABLE (S-4) is `table()`: first-class rows say
/// `default` and the Other profile says `browser` — that keeps the 0.0.x
/// behavior (Chrome everywhere) while every row stays individually
/// overridable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AuthSettings {
    pub youtube: CookieSource,
    pub instagram: CookieSource,
    pub vk: CookieSource,
    pub rutube: CookieSource,
    pub other: CookieSource,
}

impl AuthSettings {
    pub fn table() -> Self {
        Self {
            youtube: CookieSource::default(),
            instagram: CookieSource::default(),
            vk: CookieSource::default(),
            rutube: CookieSource::default(),
            other: CookieSource { mode: "browser".into(), path: None },
        }
    }
}

impl Default for AuthSettings {
    fn default() -> Self {
        Self::table()
    }
}

/// Optional per-platform proxy override (X-1); an empty string inherits the
/// global address.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ProxyOverrides {
    pub youtube: String,
    pub instagram: String,
    pub vk: String,
    pub rutube: String,
    pub other: String,
}

/// Settings plus the at-most-one migration notice (S-1).
#[derive(Debug, PartialEq, Serialize)]
pub struct LoadedSettings {
    pub settings: Settings,
    pub notice: Option<String>,
}

impl LoadedSettings {
    fn clean(settings: Settings) -> Self {
        Self { settings, notice: None }
    }
}

pub struct SettingsStore {
    path: std::path::PathBuf,
}

impl SettingsStore {
    pub fn new(path: &std::path::Path) -> Self {
        Self { path: path.to_path_buf() }
    }

    /// Every read goes through `migrate` (S-1); missing and corrupt files
    /// load the defaults silently (there is nothing to point at).
    pub fn load_with_notice(&self) -> LoadedSettings {
        let raw = std::fs::read(&self.path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
        match raw {
            Some(value) => migrate(value),
            None => LoadedSettings::clean(Settings::default()),
        }
    }

    pub fn load(&self) -> Settings {
        self.load_with_notice().settings
    }

    /// Write via temp file + rename: readers never observe a half-written
    /// settings.json, and a crash mid-write can't destroy the old one.
    pub fn save(&self, settings: &Settings) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_vec_pretty(settings).map_err(|e| e.to_string())?;
        atomic_write(&self.path, &json)
    }
}

pub(crate) fn atomic_write(path: &std::path::Path, bytes: &[u8]) -> Result<(), String> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())
}

const NOTICE: &str = "Some settings had invalid values and were reset to their defaults.";

/// The ONE migration function every load passes through (S-1). Accepts the
/// version-less 0.0.x format, the current v2 format, and anything in
/// between: unknown keys survive, invalid values fall back to their default
/// and produce exactly one notice.
pub fn migrate(raw: Value) -> LoadedSettings {
    let mut obj = match raw {
        Value::Object(map) => map,
        _ => return LoadedSettings::clean(Settings::default()),
    };
    match obj.get("schemaVersion").and_then(Value::as_u64) {
        // version-less file: the 0.0.x format
        None => legacy_to_v2(&mut obj),
        // current (or future) version: load what we know, keep the rest
        Some(_) => {
            let (settings, invalid) = sanitize_and_parse(&mut obj);
            LoadedSettings {
                settings,
                notice: invalid.then_some(NOTICE.to_string()),
            }
        }
    }
}

/// Map the 0.0.x settings into v2: carry the four legacy keys (type-checked)
/// and default everything else, theme included (System — the old webview
/// choice is unreachable). A-3: the 0.0.x global cookie source becomes BOTH
/// YouTube's source and the Other-sites default (0.0.x applied it to every
/// link); Instagram, VK and Rutube start as `default` and inherit it.
fn legacy_to_v2(obj: &mut Map<String, Value>) -> LoadedSettings {
    let mut settings = Settings::default();
    let mut invalid = false;
    settings.save_path = opt_string(obj, "save_path", &mut invalid);
    settings.cookie_file = opt_string(obj, "cookie_file", &mut invalid);
    settings.engine_path = opt_string(obj, "engine_path", &mut invalid);
    settings.cookie_mode = opt_enum(obj, "cookie_mode", &["none", "chrome", "file"], &mut invalid);
    // the legacy source; an absent cookie_mode behaves as chrome
    let source = match settings.cookie_mode.as_deref() {
        Some("none") => CookieSource { mode: "none".into(), path: None },
        Some("file") => CookieSource {
            mode: "file".into(),
            path: settings.cookie_file.clone().filter(|p| !p.trim().is_empty()),
        },
        _ => CookieSource { mode: "browser".into(), path: None },
    };
    settings.auth.youtube = source.clone();
    settings.auth.other = source;
    LoadedSettings {
        settings,
        notice: invalid.then_some(NOTICE.to_string()),
    }
}

fn opt_string(obj: &Map<String, Value>, key: &str, invalid: &mut bool) -> Option<String> {
    match obj.get(key) {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) => Some(s.clone()),
        Some(_) => {
            *invalid = true;
            None
        }
    }
}

fn opt_enum(obj: &Map<String, Value>, key: &str, allowed: &[&str], invalid: &mut bool) -> Option<String> {
    match opt_string(obj, key, invalid) {
        Some(s) if allowed.contains(&s.as_str()) => Some(s),
        Some(_) => {
            *invalid = true;
            None
        }
        None => None,
    }
}

/// Remove a known key whose value has the wrong type or an out-of-domain
/// value, marking the load invalid for the one notice (S-1).
fn remove_if_bad(obj: &mut Map<String, Value>, key: &str, ok: bool, invalid: &mut bool) {
    if !ok {
        obj.remove(key);
        *invalid = true;
    }
}

fn is_string_in(v: Option<&Value>, allowed: &[&str]) -> bool {
    matches!(v, Some(Value::String(s)) if allowed.contains(&s.as_str()))
}

const AUTH_KEYS: [&str; 5] = ["youtube", "instagram", "vk", "rutube", "other"];

/// Validate the nested `auth` object: a per-platform source whose `mode` is
/// in the domain and whose `path` is a string-or-null; anything else drops
/// that subkey (the defaults table fills it back in) and raises the notice.
fn sanitize_auth(obj: &mut Map<String, Value>, key: &str, invalid: &mut bool) {
    let ok_container = matches!(obj.get(key), None | Some(Value::Null) | Some(Value::Object(_)));
    if !ok_container {
        obj.remove(key);
        *invalid = true;
        return;
    }
    let Some(Value::Object(auth)) = obj.get_mut(key) else {
        return;
    };
    for platform in AUTH_KEYS {
        let ok = match auth.get(platform) {
            None | Some(Value::Null) => true,
            Some(Value::Object(source)) => {
                let mode_ok = is_string_in(source.get("mode"), &crate::auth::MODES)
                    || matches!(source.get("mode"), None | Some(Value::Null));
                let path_ok = matches!(
                    source.get("path"),
                    None | Some(Value::Null) | Some(Value::String(_))
                );
                mode_ok && path_ok
            }
            Some(_) => false,
        };
        if !ok {
            auth.remove(platform);
            *invalid = true;
        }
    }
}

/// Validate the nested per-platform proxy overrides: every known platform
/// key must be a string (or absent); anything else drops that subkey.
fn sanitize_overrides(obj: &mut Map<String, Value>, key: &str, invalid: &mut bool) {
    let ok_container = matches!(obj.get(key), None | Some(Value::Null) | Some(Value::Object(_)));
    if !ok_container {
        obj.remove(key);
        *invalid = true;
        return;
    }
    let Some(Value::Object(over)) = obj.get_mut(key) else {
        return;
    };
    for platform in AUTH_KEYS {
        let ok = matches!(
            over.get(platform),
            None | Some(Value::Null) | Some(Value::String(_))
        );
        if !ok {
            over.remove(platform);
            *invalid = true;
        }
    }
}

/// Remove known keys whose value has the wrong type or an out-of-domain
/// value, then parse. Unknown keys are left in place (they land in
/// `extra`); the notice is about the removed ones.
fn sanitize_and_parse(obj: &mut Map<String, Value>) -> (Settings, bool) {
    let mut invalid = false;
    for key in [
        "save_path",
        "cookie_file",
        "engine_path",
        "filename_template",
        "preset",
        "proxy",
    ] {
        let ok = matches!(obj.get(key), None | Some(Value::Null) | Some(Value::String(_)));
        remove_if_bad(obj, key, ok, &mut invalid);
    }
    for key in [
        "subfolders",
        "keep_partial",
        "embed_metadata",
        "embed_chapters",
        "embed_cover",
    ] {
        let ok = matches!(obj.get(key), None | Some(Value::Bool(_)));
        remove_if_bad(obj, key, ok, &mut invalid);
    }
    for key in [
        "resolution",
        "parallel_downloads",
        "parallel_per_platform",
        "retries",
        "stall_timeout_secs",
    ] {
        // absent is fine (default fills in); a float or negative number is not
        let ok = match obj.get(key) {
            None | Some(Value::Null) => true,
            Some(Value::Number(n)) => n.as_u64().is_some(),
            _ => false,
        };
        remove_if_bad(obj, key, ok, &mut invalid);
    }
    remove_if_bad(
        obj,
        "schemaVersion",
        matches!(obj.get("schemaVersion"), Some(Value::Number(_))),
        &mut invalid,
    );
    remove_if_bad(
        obj,
        "theme",
        matches!(obj.get("theme"), None | Some(Value::Null))
            || is_string_in(obj.get("theme"), &["system", "light", "dark"]),
        &mut invalid,
    );
    remove_if_bad(
        obj,
        "cookie_mode",
        matches!(obj.get("cookie_mode"), None | Some(Value::Null))
            || is_string_in(obj.get("cookie_mode"), &["none", "chrome", "file"]),
        &mut invalid,
    );
    sanitize_auth(obj, "auth", &mut invalid);
    sanitize_overrides(obj, "proxy_overrides", &mut invalid);
    match serde_json::from_value::<Settings>(Value::Object(obj.clone())) {
        Ok(settings) => (settings, invalid),
        // sanitize missed something: fall back to the defaults rather than
        // lose user data to a parse failure
        Err(_) => (Settings::default(), true),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn temp_dir(tag: &str) -> PathBuf {
        let base = std::env::temp_dir();
        let dir = base.join(format!("winch_settings_test_{}_{}", tag, std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir.join("settings.json")
    }

    fn load_str(json: &str) -> LoadedSettings {
        migrate(serde_json::from_str(json).unwrap())
    }

    // --- S-4: the one defaults table, asserted row by row -----------------

    #[test]
    fn s3_defaults_table() {
        let d = Settings::default();
        assert_eq!(d.schema_version, 2);
        assert_eq!(d.save_path, None, "Download folder: the system Downloads folder");
        assert_eq!(d.filename_template, "{title}", "Filename template");
        assert!(d.subfolders, "Subfolders: on");
        assert_eq!(d.preset, "video-mp4", "Preset: Video · Universal MP4 on first run");
        assert_eq!(d.resolution, 1080, "Resolution: 1080p on first run");
        assert_eq!(d.parallel_downloads, 2, "Parallel downloads");
        assert_eq!(d.parallel_per_platform, 1, "Parallel per platform");
        assert_eq!(d.retries, 2, "Automatic retries");
        assert_eq!(d.stall_timeout_secs, 180, "Stall timeout: 180 s");
        assert!(!d.keep_partial, "Keep partial files on cancel: off");
        assert!(d.embed_metadata, "Embed metadata: on");
        assert!(d.embed_chapters, "Embed chapters: on");
        assert!(!d.embed_cover, "Embed cover: off");
        assert_eq!(d.proxy, "", "Proxy: empty");
        assert_eq!(d.proxy_overrides, ProxyOverrides::default(), "no per-platform proxy overrides");
        assert_eq!(d.theme, Some(Theme::System), "Theme: system");
        // A-1/A-3 defaults: first-class rows inherit the Other profile; the
        // Other profile keeps the 0.0.x behavior (Chrome everywhere)
        for (name, source) in [
            ("youtube", &d.auth.youtube),
            ("instagram", &d.auth.instagram),
            ("vk", &d.auth.vk),
            ("rutube", &d.auth.rutube),
        ] {
            assert_eq!(source.mode, "default", "{name}: default (inherits Other)");
            assert_eq!(source.path, None);
        }
        assert_eq!(d.auth.other.mode, "browser", "Other sites: Chrome");
        assert_eq!(d.auth.other.path, None);
        assert_eq!(d.cookie_file, None);
        assert_eq!(d.cookie_mode, None, "cookie_mode: absent behaves as chrome");
        assert_eq!(d.engine_path, None, "Engine override: auto chain");
        assert!(d.extra.is_empty());
    }

    // --- S-1: version-less 0.0.x format migrates forward -------------------

    #[test]
    fn legacy_file_migrates_to_v2_with_defaults() {
        let loaded = load_str(r#"{ "save_path": "/home/me/Music" }"#);
        assert_eq!(loaded.settings.schema_version, SCHEMA_VERSION);
        assert_eq!(loaded.settings.save_path.as_deref(), Some("/home/me/Music"));
        assert_eq!(
            loaded.settings.theme,
            Some(Theme::System),
            "theme defaults to system; the old webview choice is unreachable"
        );
        assert!(loaded.settings.subfolders, "defaults fill the rest");
        assert_eq!(loaded.notice, None);
    }

    #[test]
    fn legacy_file_carries_all_four_legacy_keys() {
        let loaded = load_str(
            r#"{
                "save_path": "/x",
                "cookie_file": "/c.txt",
                "cookie_mode": "none",
                "engine_path": "/opt/yt-dlp"
            }"#,
        );
        let s = loaded.settings;
        assert_eq!(s.save_path.as_deref(), Some("/x"));
        assert_eq!(s.cookie_file.as_deref(), Some("/c.txt"));
        assert_eq!(s.cookie_mode.as_deref(), Some("none"));
        assert_eq!(s.engine_path.as_deref(), Some("/opt/yt-dlp"));
        assert_eq!(loaded.notice, None);
    }

    #[test]
    fn legacy_file_with_invalid_value_falls_back_and_notices() {
        let loaded = load_str(r#"{ "save_path": 5, "cookie_mode": "safari" }"#);
        assert_eq!(loaded.settings.save_path, None);
        assert_eq!(loaded.settings.cookie_mode, None);
        assert_eq!(loaded.notice.as_deref(), Some(NOTICE));
    }

    // --- S-1: current format loads, invalid values fall back ----------------

    #[test]
    fn v2_file_loads_as_is() {
        let json = r#"{
            "schemaVersion": 2,
            "save_path": "/videos",
            "theme": "dark",
            "resolution": 2160,
            "keep_partial": true
        }"#;
        let loaded = load_str(json);
        assert_eq!(loaded.settings.save_path.as_deref(), Some("/videos"));
        assert_eq!(loaded.settings.theme, Some(Theme::Dark));
        assert_eq!(loaded.settings.resolution, 2160);
        assert!(loaded.settings.keep_partial);
        assert_eq!(loaded.notice, None);
    }

    #[test]
    fn invalid_values_fall_back_to_their_default_with_one_notice() {
        let json = r#"{
            "schemaVersion": 2,
            "subfolders": "yes",
            "theme": "blue",
            "resolution": -4,
            "parallel_downloads": 2
        }"#;
        let loaded = load_str(json);
        let s = loaded.settings;
        assert!(s.subfolders, "invalid bool → default");
        assert_eq!(s.theme, Some(Theme::System), "invalid enum → default");
        assert_eq!(s.resolution, 1080, "invalid number → default");
        assert_eq!(s.parallel_downloads, 2, "valid neighbour kept");
        assert_eq!(loaded.notice.as_deref(), Some(NOTICE), "exactly one notice");
    }

    #[test]
    fn unknown_keys_are_preserved_across_a_roundtrip() {
        let path = temp_dir("unknown_keys");
        std::fs::write(
            &path,
            r#"{ "schemaVersion": 2, "future_key": { "a": 1 }, "another": "kept" }"#,
        )
        .unwrap();
        let store = SettingsStore::new(&path);
        let loaded = store.load_with_notice();
        assert_eq!(loaded.notice, None);
        assert_eq!(
            loaded.settings.extra.get("future_key"),
            Some(&serde_json::json!({ "a": 1 })),
            "unknown keys land in extra"
        );
        store.save(&loaded.settings).unwrap();
        let raw: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(raw.get("future_key"), Some(&serde_json::json!({ "a": 1 })));
        assert_eq!(raw.get("another"), Some(&Value::String("kept".into())));
        assert_eq!(raw.get("schemaVersion"), Some(&Value::from(SCHEMA_VERSION)));
    }

    #[test]
    fn theme_null_means_no_choice_yet_and_theme_values_validate() {
        assert_eq!(load_str(r#"{"schemaVersion": 2, "theme": null}"#).settings.theme, None);
        assert_eq!(
            load_str(r#"{"schemaVersion": 2, "theme": "light"}"#).settings.theme,
            Some(Theme::Light)
        );
    }

    #[test]
    fn schema_and_theme_only_file_loads_fully_defaulted_without_notice() {
        let loaded = load_str(r#"{"schemaVersion": 2, "theme": "dark"}"#);
        let want = Settings { theme: Some(Theme::Dark), ..Settings::default() };
        assert_eq!(loaded.settings, want, "missing keys are defaults");
        assert_eq!(
            loaded.notice, None,
            "missing keys are defaults, not invalid values"
        );
    }

    #[test]
    fn unknown_schema_version_still_loads_preserving_keys() {
        let loaded = load_str(r#"{"schemaVersion": 3, "save_path": "/future"}"#);
        assert_eq!(loaded.settings.save_path.as_deref(), Some("/future"));
        assert_eq!(loaded.notice, None);
    }

    // --- store behavior (unchanged contract, through migrate) --------------

    #[test]
    fn missing_file_loads_defaults() {
        let store = SettingsStore::new(&temp_dir("missing"));
        let s = store.load();
        assert_eq!(s, Settings::default());
        assert_eq!(s.save_path, None);
        assert_eq!(s.cookie_file, None);
    }

    #[test]
    fn save_then_load_roundtrips() {
        let path = temp_dir("roundtrip");
        let store = SettingsStore::new(&path);
        let mut s = store.load();
        s.save_path = Some("/home/me/Music".into());
        s.cookie_file = Some("/home/me/cookies.txt".into());
        store.save(&s).unwrap();

        let reloaded = SettingsStore::new(&path).load();
        assert_eq!(reloaded.save_path.as_deref(), Some("/home/me/Music"));
        assert_eq!(
            reloaded.cookie_file.as_deref(),
            Some("/home/me/cookies.txt")
        );
        assert_eq!(reloaded.theme, Some(Theme::System));
    }

    #[test]
    fn save_is_atomic_and_leaves_no_temp_file() {
        let path = temp_dir("atomic");
        let store = SettingsStore::new(&path);
        store
            .save(&Settings { save_path: Some("/x".into()), ..Default::default() })
            .unwrap();
        assert!(path.exists());
        assert!(
            !path.with_extension("tmp").exists(),
            "temp file must be renamed away"
        );
    }

    #[test]
    fn corrupt_file_loads_defaults_silently() {
        let path = temp_dir("corrupt");
        std::fs::write(&path, "{not json").unwrap();
        let store = SettingsStore::new(&path);
        let loaded = store.load_with_notice();
        assert_eq!(loaded.settings, Settings::default());
        assert_eq!(loaded.notice, None, "nothing parseable, nothing to point at");
    }

    #[test]
    fn partial_v2_file_backfills_missing_fields() {
        let path = temp_dir("partial");
        std::fs::write(&path, r#"{ "schemaVersion": 2, "save_path": "/x" }"#).unwrap();
        let store = SettingsStore::new(&path);
        let s = store.load();
        assert_eq!(s.save_path.as_deref(), Some("/x"));
        assert_eq!(s.cookie_file, None);
        assert_eq!(s, Settings { save_path: Some("/x".into()), ..Default::default() });
    }

    #[test]
    fn engine_path_override_persists() {
        let path = temp_dir("engine_override");
        let store = SettingsStore::new(&path);
        let mut s = store.load();
        assert_eq!(s.engine_path, None);
        s.engine_path = Some("/opt/newest/yt-dlp".into());
        store.save(&s).unwrap();
        let reloaded = SettingsStore::new(&path).load();
        assert_eq!(reloaded.engine_path.as_deref(), Some("/opt/newest/yt-dlp"));
    }

    #[test]
    fn cookie_mode_persists_and_defaults_to_chrome_semantics() {
        let path = temp_dir("cookie_mode");
        let store = SettingsStore::new(&path);
        let mut s = store.load();
        assert_eq!(s.cookie_mode, None); // caller treats None as chrome
        s.cookie_mode = Some("none".into());
        store.save(&s).unwrap();
        let reloaded = SettingsStore::new(&path).load();
        assert_eq!(reloaded.cookie_mode.as_deref(), Some("none"));
    }

    // --- A-1…A-3: per-platform auth sources ----------------------------------

    #[test]
    fn v2_file_without_auth_key_gets_the_defaults_table() {
        let loaded = load_str(r#"{"schemaVersion": 2, "theme": "dark"}"#);
        assert_eq!(
            loaded.settings.auth,
            AuthSettings::table(),
            "missing key = defaults, not invalid"
        );
        assert_eq!(loaded.notice, None);
    }

    #[test]
    fn auth_sources_persist_across_a_roundtrip() {
        let path = temp_dir("auth_sources");
        let store = SettingsStore::new(&path);
        let mut s = store.load();
        s.auth.instagram = CookieSource { mode: "file".into(), path: Some("/i.txt".into()) };
        s.auth.other = CookieSource { mode: "none".into(), path: None };
        s.auth.vk = CookieSource { mode: "browser".into(), path: None };
        store.save(&s).unwrap();
        let r = SettingsStore::new(&path).load();
        assert_eq!(r.auth.instagram.mode, "file");
        assert_eq!(r.auth.instagram.path.as_deref(), Some("/i.txt"));
        assert_eq!(r.auth.other.mode, "none");
        assert_eq!(r.auth.vk.mode, "browser");
        assert_eq!(r.auth.rutube.mode, "default", "untouched rows keep their default");
    }

    #[test]
    fn invalid_auth_values_drop_with_a_notice() {
        let loaded = load_str(
            r#"{"schemaVersion": 2, "auth": { "youtube": { "mode": "safari" }, "instagram": 5, "vk": { "mode": "file", "path": 7 } }}"#,
        );
        let s = loaded.settings;
        assert_eq!(s.auth.youtube.mode, "default", "bad mode → row default");
        assert_eq!(s.auth.instagram.mode, "default", "non-object row → row default");
        assert_eq!(s.auth.vk.mode, "default", "bad path type → row default");
        assert_eq!(s.auth.other.mode, "browser", "untouched row kept");
        assert_eq!(loaded.notice.as_deref(), Some(NOTICE));
    }

    #[test]
    fn non_object_auth_container_drops_entirely() {
        let loaded = load_str(r#"{"schemaVersion": 2, "auth": "chrome-everywhere"}"#);
        assert_eq!(loaded.settings.auth, AuthSettings::table());
        assert_eq!(loaded.notice.as_deref(), Some(NOTICE));
    }

    // --- X-1: per-platform proxy overrides ------------------------------------

    #[test]
    fn proxy_overrides_persist_across_a_roundtrip() {
        let path = temp_dir("proxy_overrides");
        let store = SettingsStore::new(&path);
        let mut s = store.load();
        s.proxy = "socks5h://127.0.0.1:10808".into();
        s.proxy_overrides.instagram = "socks5://10.0.0.9:1080".into();
        store.save(&s).unwrap();
        let r = SettingsStore::new(&path).load();
        assert_eq!(r.proxy, "socks5h://127.0.0.1:10808");
        assert_eq!(r.proxy_overrides.instagram, "socks5://10.0.0.9:1080");
        assert_eq!(r.proxy_overrides.youtube, "", "other rows stay global");
    }

    #[test]
    fn invalid_proxy_overrides_drop_with_a_notice() {
        let loaded = load_str(
            r#"{"schemaVersion": 2, "proxy_overrides": { "vk": 4, "youtube": "ok" }}"#,
        );
        assert_eq!(loaded.settings.proxy_overrides.vk, "", "non-string dropped");
        assert_eq!(loaded.settings.proxy_overrides.youtube, "ok", "string kept");
        assert_eq!(loaded.notice.as_deref(), Some(NOTICE));
    }
}
