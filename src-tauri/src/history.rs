//! Download history persistence: JSON of entries in app-data dir, newest
//! first, capped. Same path-injectable pattern as settings.

use crate::errors::tail_for_storage;

pub const HISTORY_MAX: usize = 200;

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct HistoryEntry {
    pub url: String,
    pub title: String,
    pub mode: String,
    pub ok: bool,
    pub ts: i64,
    pub file_path: Option<String>,
    // --- E-4: failure classification (missing on 0.0.x/PR-3 entries, which
    // load as None and render with sensible defaults) ---
    /// The classifier's class (`errors::ErrorClass::as_str`).
    pub error_class: Option<String>,
    /// The plain sentence shown to the user.
    pub error_message: Option<String>,
    /// At most the LAST 2000 characters of raw engine output.
    pub engine_output: Option<String>,
    // --- F-8: the preset label and the exact selector used, so a repeat
    // download reproduces itself (missing on pre-PR-5 entries → None) ---
    /// The preset label verbatim (`presets::Preset::label`).
    pub preset: Option<String>,
    /// The exact format selector argv (`presets::selector_string`), or
    /// `None` for legacy-mode entries.
    pub selector: Option<String>,
    /// H-2: the playlist batch the job belonged to (PR 7 queue batches;
    /// `None` for pre-queue entries).
    pub batch: Option<String>,
}

impl HistoryEntry {
    /// Fill the failure fields (E-4): class, sentence, and the engine
    /// output tail truncated for storage. Never stores a cookie value —
    /// the A-7 test in `auth` scans serialized entries.
    pub fn failure(&mut self, class: &str, sentence: &str, engine_output: &str) {
        self.error_class = Some(class.to_string());
        self.error_message = Some(sentence.to_string());
        self.engine_output = Some(tail_for_storage(engine_output));
    }
}

pub struct HistoryStore {
    path: std::path::PathBuf,
}

impl HistoryStore {
    pub fn new(path: &std::path::Path) -> Self {
        Self {
            path: path.to_path_buf(),
        }
    }

    fn read(&self) -> Vec<HistoryEntry> {
        std::fs::read(&self.path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    pub fn load(&self) -> Vec<HistoryEntry> {
        self.read()
    }

    pub fn append(&self, entry: &HistoryEntry) -> Result<(), String> {
        let mut entries = self.read();
        entries.insert(0, entry.clone());
        entries.truncate(HISTORY_MAX);
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_vec(&entries).map_err(|e| e.to_string())?;
        // temp file + rename: a concurrent get_history can never observe a
        // half-written file (which would silently load as empty and then
        // lose every older entry on the next append)
        let tmp = self.path.with_extension("tmp");
        std::fs::write(&tmp, &json).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &self.path).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn temp_path(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir();
        let p = dir.join(format!(
            "winch_history_test_{}_{}.json",
            tag,
            std::process::id()
        ));
        std::fs::remove_file(&p).ok();
        p
    }

    fn entry(title: &str, ok: bool) -> HistoryEntry {
    HistoryEntry {
        url: "https://youtu.be/x".into(),
        title: title.into(),
        mode: "audio".into(),
        ok,
        ts: 1_760_800_000_000,
        file_path: Some("/media/music/song.mp3".into()),
        error_class: None,
        error_message: None,
        engine_output: None,
        preset: None,
        selector: None,
        batch: None,
    }
    }

    #[test]
    fn old_entries_without_failure_fields_load_with_defaults() {
        // a PR-3-era entry carries no error fields; serde defaults fill them
        let path = temp_path("legacy_fields");
        std::fs::write(
            &path,
            r#"[{"url":"https://youtu.be/x","title":"t","mode":"audio","ok":false,"ts":1,"filePath":null}]"#,
        )
        .unwrap();
        let entries = HistoryStore::new(&path).load();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].error_class, None);
        assert_eq!(entries[0].error_message, None);
        assert_eq!(entries[0].engine_output, None);
    }

    #[test]
    fn failure_records_class_sentence_and_capped_output() {
        let path = temp_path("failure_fields");
        let store = HistoryStore::new(&path);
        let mut e = entry("x", false);
        e.failure("auth_required", "YouTube needs you to sign in.", "tail");
        store.append(&e).unwrap();
        let loaded = store.load();
        assert_eq!(loaded[0].error_class.as_deref(), Some("auth_required"));
        assert_eq!(
            loaded[0].error_message.as_deref(),
            Some("YouTube needs you to sign in.")
        );
        assert_eq!(loaded[0].engine_output.as_deref(), Some("tail"));
        // the output cap: 3000 chars in, 2000 out
        let mut e = entry("y", false);
        e.failure("unknown", "Something went wrong.", &"ж".repeat(3000));
        assert_eq!(e.engine_output.as_ref().unwrap().chars().count(), 2000);
    }

    #[test]
    fn missing_file_loads_empty() {
        let store = HistoryStore::new(&temp_path("missing"));
        assert!(store.load().is_empty());
    }

    #[test]
    fn append_then_load_roundtrip() {
        let path = temp_path("roundtrip");
        let store = HistoryStore::new(&path);
        store.append(&entry("one", true)).unwrap();
        store.append(&entry("two", false)).unwrap();

        let entries = store.load();
        assert_eq!(entries.len(), 2);
        // newest first
        assert_eq!(entries[0].title, "two");
        assert_eq!(entries[1].title, "one");
        assert!(!entries[0].ok);
        assert!(entries[1].ok);
    }

    #[test]
    fn corrupt_file_loads_empty() {
        let path = temp_path("corrupt");
        std::fs::write(&path, "not json").unwrap();
        let store = HistoryStore::new(&path);
        assert!(store.load().is_empty());
    }

    #[test]
    fn capped_at_max_entries() {
        let path = temp_path("cap");
        let store = HistoryStore::new(&path);
        for i in 0..(HISTORY_MAX + 10) {
            store.append(&entry(&i.to_string(), true)).unwrap();
        }
        let entries = store.load();
        assert_eq!(entries.len(), HISTORY_MAX);
        assert_eq!(entries[0].title, (HISTORY_MAX + 9).to_string());
    }
}
