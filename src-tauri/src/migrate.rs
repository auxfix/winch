//! One-time data import from a 0.0.x installation (different app identifier,
//! therefore different OS config/data directories): settings, history and the
//! app-data engine override are **copied** into the new directories, never
//! moved and never overwritten. Runs once at startup, before anything reads
//! settings or history; a marker file keeps it from ever running twice.
//!
//! The paths are injected so tests can use temp dirs (same pattern as the
//! stores). Windows and macOS keep config and data in one directory, Linux
//! splits them — so the caller passes four roots, on Windows/macOS the same
//! directory twice.

/// The 0.0.x app identifier: the legacy directories are its siblings named
/// with this constant.
pub const LEGACY_IDENTIFIER: &str = "com.auxfix.ytui";

/// Written into the new data dir after a successful import.
pub const MARKER_FILE: &str = "imported-from-0.0.x";

pub struct MigrationDirs<'a> {
    /// 0.0.x config dir (settings.json lives here).
    pub legacy_config: &'a std::path::Path,
    /// 0.0.x data dir (history.json and the downloaded engine live here).
    pub legacy_data: &'a std::path::Path,
    /// This version's config dir.
    pub new_config: &'a std::path::Path,
    /// This version's data dir.
    pub new_data: &'a std::path::Path,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MigrationReport {
    pub imported: bool,
    pub downloads: usize,
}

const NOT_IMPORTED: MigrationReport = MigrationReport { imported: false, downloads: 0 };

fn engine_file_name() -> String {
    crate::health::binary_name("yt-dlp")
}

/// Whether the new installation already has data of its own: then nothing is
/// copied (the user of the new version must never see old data sneak in).
fn new_dir_has_data(dirs: &MigrationDirs) -> bool {
    dirs.new_config.join("settings.json").exists()
        || dirs.new_data.join("history.json").exists()
        || dirs.new_data.join(engine_file_name()).exists()
}

/// Copy `src` onto `dest` only if `src` is a real file and `dest` is absent.
fn copy_never_overwriting(src: &std::path::Path, dest: &std::path::Path) -> bool {
    if !src.is_file() || dest.exists() {
        return false;
    }
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).ok();
    }
    std::fs::copy(src, dest).is_ok()
}

/// Number of entries in a history JSON file (an array); 0 when unreadable.
fn count_entries(path: &std::path::Path) -> usize {
    std::fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Vec<serde_json::Value>>(&bytes).ok())
        .map(|entries| entries.len())
        .unwrap_or(0)
}

/// The import itself. Idempotent by marker, all-or-nothing per rule: when the
/// new directory already holds data, nothing happens at all; otherwise every
/// present legacy file is copied (a missing one is simply skipped). The
/// legacy directory is only ever read.
pub fn run(dirs: &MigrationDirs, marker: &std::path::Path) -> MigrationReport {
    if marker.exists() || new_dir_has_data(dirs) {
        return NOT_IMPORTED;
    }
    if !dirs.legacy_config.exists() && !dirs.legacy_data.exists() {
        return NOT_IMPORTED;
    }

    let settings_copied = copy_never_overwriting(
        &dirs.legacy_config.join("settings.json"),
        &dirs.new_config.join("settings.json"),
    );
    let history_copied = copy_never_overwriting(
        &dirs.legacy_data.join("history.json"),
        &dirs.new_data.join("history.json"),
    );
    let engine_copied = copy_never_overwriting(
        &dirs.legacy_data.join(engine_file_name()),
        &dirs.new_data.join(engine_file_name()),
    );

    let imported = settings_copied || history_copied || engine_copied;
    if !imported {
        // legacy dirs exist but hold none of the files: nothing to migrate,
        // and no marker either (a later install of the old version could
        // still legitimately produce data worth importing)
        return NOT_IMPORTED;
    }

    let downloads = if history_copied {
        count_entries(&dirs.new_data.join("history.json"))
    } else {
        0
    };
    std::fs::write(marker, b"migrated").ok();
    MigrationReport { imported, downloads }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    struct TempDirs {
        legacy_config: PathBuf,
        legacy_data: PathBuf,
        new_config: PathBuf,
        new_data: PathBuf,
    }

    impl TempDirs {
        fn new(tag: &str) -> Self {
            let base = std::env::temp_dir().join(format!(
                "winch_migrate_{tag}_{}",
                std::process::id()
            ));
            let _ = std::fs::remove_dir_all(&base);
            let d = Self {
                legacy_config: base.join("legacy/config"),
                legacy_data: base.join("legacy/data"),
                new_config: base.join("new/config"),
                new_data: base.join("new/data"),
            };
            for dir in [&d.legacy_config, &d.legacy_data, &d.new_config, &d.new_data] {
                std::fs::create_dir_all(dir).unwrap();
            }
            d
        }

        fn as_dirs(&self) -> MigrationDirs<'_> {
            MigrationDirs {
                legacy_config: &self.legacy_config,
                legacy_data: &self.legacy_data,
                new_config: &self.new_config,
                new_data: &self.new_data,
            }
        }

        fn marker(&self) -> PathBuf {
            self.new_data.join(MARKER_FILE)
        }
    }

    impl Drop for TempDirs {
        fn drop(&mut self) {
            let base = self.legacy_config.parent().unwrap().parent().unwrap();
            let _ = std::fs::remove_dir_all(base);
        }
    }

    fn write_file(path: &Path, contents: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, contents).unwrap();
    }

    const SETTINGS_JSON: &str = r#"{ "save_path": "/home/me/Music" }"#;
    const HISTORY_JSON: &str = r#"[{"url":"u1"},{"url":"u2"},{"url":"u3"}]"#;

    fn seed_legacy(dirs: &TempDirs, settings: bool, history: Option<&str>, engine: bool) {
        if settings {
            write_file(&dirs.legacy_config.join("settings.json"), SETTINGS_JSON);
        }
        if let Some(json) = history {
            write_file(&dirs.legacy_data.join("history.json"), json);
        }
        if engine {
            write_file(
                &dirs.legacy_data.join(engine_file_name()),
                "#!/bin/sh\nfake engine binary\n",
            );
        }
    }

    // --- import happens ---------------------------------------------------

    #[test]
    fn import_copies_settings_history_and_engine() {
        let dirs = TempDirs::new("all_three");
        seed_legacy(&dirs, true, Some(HISTORY_JSON), true);

        let report = run(&dirs.as_dirs(), &dirs.marker());

        assert_eq!(
            report,
            MigrationReport { imported: true, downloads: 3 }
        );
        assert_eq!(
            std::fs::read_to_string(dirs.new_config.join("settings.json")).unwrap(),
            SETTINGS_JSON
        );
        assert_eq!(
            std::fs::read_to_string(dirs.new_data.join("history.json")).unwrap(),
            HISTORY_JSON
        );
        assert!(dirs.new_data.join(engine_file_name()).is_file());
        assert!(dirs.marker().exists(), "marker must be written");
    }

    #[test]
    fn import_counts_history_entries() {
        let dirs = TempDirs::new("count");
        let history = format!("[{}]", (0..7).map(|i| format!(r#"{{"url":"u{i}"}}"#)).collect::<Vec<_>>().join(","));
        seed_legacy(&dirs, false, Some(&history), false);

        let report = run(&dirs.as_dirs(), &dirs.marker());

        assert!(report.imported);
        assert_eq!(report.downloads, 7);
    }

    #[test]
    fn import_tolerates_missing_pieces_and_leaves_legacy_untouched() {
        let dirs = TempDirs::new("partial");
        seed_legacy(&dirs, true, None, false); // settings only

        let report = run(&dirs.as_dirs(), &dirs.marker());

        assert!(report.imported);
        assert_eq!(report.downloads, 0);
        assert!(dirs.new_config.join("settings.json").is_file());
        assert!(!dirs.new_data.join("history.json").exists());
        // the legacy side is only ever read
        assert!(dirs.legacy_config.join("settings.json").is_file());
        assert_eq!(
            std::fs::read_to_string(dirs.legacy_config.join("settings.json")).unwrap(),
            SETTINGS_JSON
        );
    }

    #[test]
    fn import_works_with_history_only() {
        let dirs = TempDirs::new("history_only");
        seed_legacy(&dirs, false, Some(HISTORY_JSON), false);

        let report = run(&dirs.as_dirs(), &dirs.marker());

        assert!(report.imported);
        assert_eq!(report.downloads, 3);
        assert!(!dirs.new_config.join("settings.json").exists());
        assert!(dirs.marker().exists());
    }

    // --- marker blocks a second run ---------------------------------------

    #[test]
    fn marker_blocks_a_second_run() {
        let dirs = TempDirs::new("twice");
        seed_legacy(&dirs, true, Some(HISTORY_JSON), true);
        assert!(run(&dirs.as_dirs(), &dirs.marker()).imported);

        // the legacy side changed since: a second run must not look at it
        write_file(&dirs.legacy_config.join("settings.json"), r#"{ "save_path": "/OTHER" }"#);
        let second = run(&dirs.as_dirs(), &dirs.marker());

        assert_eq!(second, NOT_IMPORTED);
        assert_eq!(
            std::fs::read_to_string(dirs.new_config.join("settings.json")).unwrap(),
            SETTINGS_JSON,
            "the second run must not have copied anything"
        );
    }

    #[test]
    fn preexisting_marker_blocks_even_a_fresh_legacy() {
        let dirs = TempDirs::new("marker_first");
        seed_legacy(&dirs, true, Some(HISTORY_JSON), true);
        write_file(&dirs.marker(), "migrated");

        assert_eq!(run(&dirs.as_dirs(), &dirs.marker()), NOT_IMPORTED);
        assert!(!dirs.new_config.join("settings.json").exists());
    }

    // --- new dir already has data → nothing -------------------------------

    #[test]
    fn existing_new_history_blocks_the_whole_import() {
        let dirs = TempDirs::new("has_history");
        seed_legacy(&dirs, true, Some(HISTORY_JSON), true);
        write_file(&dirs.new_data.join("history.json"), r#"[{"url":"mine"}]"#);

        assert_eq!(run(&dirs.as_dirs(), &dirs.marker()), NOT_IMPORTED);
        assert!(!dirs.new_config.join("settings.json").exists());
        assert_eq!(
            std::fs::read_to_string(dirs.new_data.join("history.json")).unwrap(),
            r#"[{"url":"mine"}]"#,
            "existing new data must never be overwritten"
        );
        assert!(!dirs.marker().exists());
    }

    #[test]
    fn existing_new_settings_and_engine_block_too() {
        let dirs = TempDirs::new("has_settings_engine");
        seed_legacy(&dirs, true, Some(HISTORY_JSON), true);
        write_file(&dirs.new_config.join("settings.json"), r#"{ "save_path": "/mine" }"#);
        write_file(&dirs.new_data.join(engine_file_name()), "mine");

        assert_eq!(run(&dirs.as_dirs(), &dirs.marker()), NOT_IMPORTED);
        assert!(!dirs.new_data.join("history.json").exists());
    }

    // --- legacy absent → nothing ------------------------------------------

    #[test]
    fn absent_legacy_dirs_do_nothing() {
        let dirs = TempDirs::new("absent");
        std::fs::remove_dir_all(&dirs.legacy_config).unwrap();
        std::fs::remove_dir_all(&dirs.legacy_data).unwrap();

        assert_eq!(run(&dirs.as_dirs(), &dirs.marker()), NOT_IMPORTED);
        assert!(!dirs.marker().exists());
    }

    #[test]
    fn legacy_dirs_without_the_expected_files_do_nothing() {
        let dirs = TempDirs::new("empty_legacy");
        // dirs exist but hold none of the three files
        write_file(&dirs.legacy_data.join("unrelated.txt"), "nothing to see");

        assert_eq!(run(&dirs.as_dirs(), &dirs.marker()), NOT_IMPORTED);
        assert!(!dirs.marker().exists());
    }
}
