//! Settings persistence: JSON file of `{ save_path, cookie_file }` in the app
//! config dir. Store behavior is path-injectable so tests use a temp dir.

use serde::{Deserialize, Serialize};

#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub save_path: Option<String>,
    pub cookie_file: Option<String>,
    /// "none" | "chrome" | "file"; absent (legacy) behaves as chrome.
    #[serde(default)]
    pub cookie_mode: Option<String>,
    /// Manual engine-binary override; empty string means "auto chain".
    #[serde(default)]
    pub engine_path: Option<String>,
}

pub struct SettingsStore {
    path: std::path::PathBuf,
}

impl SettingsStore {
    pub fn new(path: &std::path::Path) -> Self {
        Self { path: path.to_path_buf() }
    }

    pub fn load(&self) -> Settings {
        std::fs::read(&self.path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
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

    #[test]
    fn missing_file_loads_defaults() {
        let path = temp_dir("missing");
        let store = SettingsStore::new(&path);
        let s = store.load();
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
    fn corrupt_file_loads_defaults() {
        let path = temp_dir("corrupt");
        std::fs::write(&path, "{not json").unwrap();
        let store = SettingsStore::new(&path);
        let s = store.load();
        assert_eq!(s.save_path, None);
        assert_eq!(s.cookie_file, None);
    }

    #[test]
    fn partial_file_backfills_missing_fields() {
        let path = temp_dir("partial");
        std::fs::write(&path, r#"{ "save_path": "/x" }"#).unwrap();
        let store = SettingsStore::new(&path);
        let s = store.load();
        assert_eq!(s.save_path.as_deref(), Some("/x"));
        assert_eq!(s.cookie_file, None);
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
}
