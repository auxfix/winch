//! Download history persistence (PR 9, H-1…H-3, H-6…H-10): ONE JSON array
//! in app-data, newest first, capped at 1,000 (H-3). Entries written by
//! 0.0.x lack the newer fields and load with derived defaults; their
//! platform is inferred from the link by the offline classifier (H-10).
//! When a completed job carried a thumbnail URL, the image is cached under
//! app-data `thumbnails/<job id>` through the ONE allowlisted door in
//! `thumbnail.rs` (H-2 "works offline") — eviction deletes the cache file
//! with the entry (H-3). Removal and clearing touch records only (H-7,
//! H-9); deleting a FILE goes through the [`TrashBridge`] seam (H-8) —
//! system trash where the platform has one, permanent only with an
//! explicit second confirmation. History stays on this machine: no sync,
//! no statistics (H-12).

use crate::errors::tail_for_storage;
use crate::platform::{self, Platform};
use serde::Serialize;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// H-3: capacity — the oldest entry is evicted first, and its cached
/// thumbnail file goes with it.
pub const HISTORY_MAX: usize = 1000;

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct HistoryEntry {
    /// The queue job id (`None`-equivalent `""` on 0.0.x entries, filled
    /// with a stable `legacy-<index>` at load so commands can address them).
    pub id: String,
    pub url: String,
    pub title: String,
    /// "audio" | "video" — the legacy mode family.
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
    // --- H-2/H-10 (PR 9): missing on 0.0.x entries, which load as None;
    // `load()` derives platform, status and times so the UI never can-old ---
    /// "youtube" | "instagram" | "vk" | "rutube" | "other" — inferred from
    /// the link for entries that lack it.
    pub platform: Option<String>,
    /// The uploader/channel from the metadata pass.
    pub channel: Option<String>,
    /// Media duration in seconds (metadata pass).
    pub duration_secs: Option<u64>,
    /// The remote thumbnail URL (metadata pass).
    pub thumbnail_url: Option<String>,
    /// Path of the locally cached copy under app-data `thumbnails/<id>`;
    /// filled by `load()` when the cache file exists.
    pub thumb_path: Option<String>,
    /// Real quality: "1080p" / "720p" / "best".
    pub quality: Option<String>,
    /// File container: the actual file extension ("mp3", "mp4", …).
    pub container: Option<String>,
    /// Reported total size in bytes (engine progress), when known.
    pub file_size: Option<u64>,
    /// "completed" | "failed" (derived from `ok` for legacy entries).
    pub status: Option<String>,
    /// Job start (queue creation) and finish (history write) times, ms.
    pub started_at_ms: Option<i64>,
    pub finished_at_ms: Option<i64>,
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

/// The lowercase badge slug for a platform ("youtube", "vk", …).
pub(crate) fn platform_slug(p: Platform) -> &'static str {
    match p {
        Platform::Youtube => "youtube",
        Platform::Instagram => "instagram",
        Platform::Vk => "vk",
        Platform::Rutube => "rutube",
        Platform::Other => "other",
    }
}

/// H-10: the platform of an entry, inferred from its link by the existing
/// offline classifier — pure, no engine, no network. Unclassifiable links
/// are `other`, never an error.
pub fn infer_platform(url: &str) -> &'static str {
    platform_slug(platform::classify(url).unwrap_or(Platform::Other))
}

/// H-6's per-entry answer: one batched request checks all visible rows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryFileStatus {
    pub id: String,
    pub exists: bool,
}

/// A cached thumbnail's path: `thumbnails/<id>` under the store's dir. The
/// id comes from the queue, but a hostile history.json must not turn it
/// into a path escape, so anything with a separator or `..` is refused.
pub fn thumb_path(dir: &Path, id: &str) -> Option<PathBuf> {
    if id.is_empty()
        || id == "."
        || id == ".."
        || id.contains(['/', '\\'])
        || id.contains('\0')
    {
        return None;
    }
    Some(dir.join(id))
}

/// H-2: fetch a thumbnail through the allowlisted door and cache it under
/// `dir/<id>` (atomic .part → rename). A failure returns Err and is
/// IGNORED by the caller — caching never blocks or fails a job.
pub async fn cache_thumbnail(
    dir: &Path,
    id: &str,
    url: &str,
    proxy: Option<&str>,
) -> Result<(), String> {
    let (_content_type, bytes) = crate::thumbnail::fetch_bytes(url, proxy).await?;
    let Some(path) = thumb_path(dir, id) else {
        return Err("bad_thumbnail_id".into());
    };
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("part");
    std::fs::write(&tmp, &bytes).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
}

/// PR 9 UI: read the cached thumbnail for one entry and wrap it as a
/// `data:` URL — the CSP lets the webview load neither local files nor
/// remote hosts, so even the cached copy goes through a command. The
/// path is resolved ONLY from the id inside the thumbnails directory
/// (never from a client-supplied path), hostile ids are refused by
/// `thumb_path`, the read is capped at the fetch cap, no network. Sync
/// on purpose — the command wraps it in `spawn_blocking`.
pub fn load_thumb_data_url(dir: &Path, id: &str) -> Result<String, String> {
    let path = thumb_path(dir, id).ok_or_else(|| "bad_thumbnail_id".to_string())?;
    let meta = std::fs::metadata(&path).map_err(|_| "not_cached".to_string())?;
    if !meta.is_file() {
        return Err("not_cached".into());
    }
    if meta.len() as usize > crate::thumbnail::MAX_BYTES {
        return Err("too_large".into());
    }
    let bytes = std::fs::read(&path).map_err(|_| "not_cached".to_string())?;
    Ok(crate::thumbnail::data_url(&bytes))
}

pub struct HistoryStore {
    path: PathBuf,
    /// Where cached thumbnails live (`thumbnails/` in app-data). `None` in
    /// plain tests that do not care about the cache.
    thumbs_dir: Option<PathBuf>,
}

impl HistoryStore {
    pub fn new(path: &Path) -> Self {
        Self {
            path: path.to_path_buf(),
            thumbs_dir: None,
        }
    }

    /// Builder: point the store at the thumbnail cache dir (app-data
    /// `thumbnails/`); enables eviction deletions and `thumbPath` fills.
    pub fn with_thumbs_dir(mut self, dir: PathBuf) -> Self {
        self.thumbs_dir = Some(dir);
        self
    }

    pub fn thumbs_dir(&self) -> Option<&Path> {
        self.thumbs_dir.as_deref()
    }

    fn read(&self) -> Vec<HistoryEntry> {
        std::fs::read(&self.path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    fn write(&self, entries: &[HistoryEntry]) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_vec(entries).map_err(|e| e.to_string())?;
        // temp file + rename: a concurrent get_history can never observe a
        // half-written file (which would silently load as empty and then
        // lose every older entry on the next append)
        let tmp = self.path.with_extension("tmp");
        std::fs::write(&tmp, &json).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &self.path).map_err(|e| e.to_string())
    }

    /// Delete one entry's cached thumbnail (canonical location only). A
    /// missing file is fine; nothing here can fail the append.
    fn delete_thumb(&self, id: &str) {
        let Some(dir) = &self.thumbs_dir else {
            return;
        };
        if let Some(p) = thumb_path(dir, id) {
            std::fs::remove_file(p).ok();
        }
    }

    /// The ids with a cached thumbnail file, in one `read_dir`.
    fn cached_thumb_ids(&self) -> HashSet<String> {
        let Some(dir) = &self.thumbs_dir else {
            return HashSet::new();
        };
        std::fs::read_dir(dir)
            .map(|rd| {
                rd.filter_map(|e| e.ok())
                    .filter(|e| e.file_type().map(|t| t.is_file()).unwrap_or(false))
                    .filter_map(|e| e.file_name().into_string().ok())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Load with derived defaults (H-10): 0.0.x-shaped entries get a
    /// stable `legacy-<index>` id, an inferred platform, a status derived
    /// from `ok`, the legacy `ts` for both times, and their `thumbPath`
    /// when the cache file for their id exists. The file stays ONE JSON
    /// array; nothing is rewritten.
    pub fn load(&self) -> Vec<HistoryEntry> {
        let cached = self.cached_thumb_ids();
        let mut out = self.read();
        for (i, e) in out.iter_mut().enumerate() {
            if e.id.is_empty() {
                e.id = format!("legacy-{i}");
            }
            if e.platform.is_none() {
                e.platform = Some(infer_platform(&e.url).to_string());
            }
            if e.status.is_none() {
                e.status = Some(if e.ok { "completed" } else { "failed" }.to_string());
            }
            if e.started_at_ms.is_none() {
                e.started_at_ms = Some(e.ts);
            }
            if e.finished_at_ms.is_none() {
                e.finished_at_ms = Some(e.ts);
            }
            if e.thumb_path.is_none()
                && cached.contains(&e.id)
                && let Some(dir) = &self.thumbs_dir
                && let Some(p) = thumb_path(dir, &e.id)
            {
                e.thumb_path = Some(p.to_string_lossy().to_string());
            }
        }
        out
    }

    /// Append newest-first, evict beyond [`HISTORY_MAX`] and delete the
    /// evicted entries' cached thumbnails with them (H-3).
    pub fn append(&self, entry: &HistoryEntry) -> Result<(), String> {
        let mut entries = self.read();
        entries.insert(0, entry.clone());
        if entries.len() > HISTORY_MAX {
            let evicted = entries.split_off(HISTORY_MAX);
            for e in &evicted {
                self.delete_thumb(&e.id);
            }
        }
        self.write(&entries)
    }

    /// One entry by id (the id the frontend saw at load).
    pub fn entry(&self, id: &str) -> Option<HistoryEntry> {
        self.read().into_iter().find(|e| e.id == id)
    }

    /// H-7/H-9: remove RECORDS only — cached thumbnails and downloaded
    /// files are never touched. Answers with the number removed.
    pub fn remove(&self, ids: &[String]) -> usize {
        let mut entries = self.read();
        let before = entries.len();
        entries.retain(|e| !ids.contains(&e.id));
        let removed = before - entries.len();
        if removed > 0
            && self.write(&entries).is_err()
        {
            return 0;
        }
        removed
    }

    /// H-9: "Clear history" clears RECORDS only — files and cached
    /// thumbnails are never deleted by it. Answers with the count removed.
    pub fn clear(&self) -> usize {
        let entries = self.read();
        let n = entries.len();
        if n > 0 && self.write(&[]).is_err() {
            return 0;
        }
        n
    }

    /// H-6: one batched existence answer for all visible entries.
    pub fn check_files(&self, ids: &[String]) -> Vec<HistoryFileStatus> {
        let entries = self.read();
        ids.iter()
            .map(|id| {
                let exists = entries
                    .iter()
                    .find(|e| &e.id == id)
                    .and_then(|e| e.file_path.as_deref())
                    .map(|p| Path::new(p).is_file())
                    .unwrap_or(false);
                HistoryFileStatus {
                    id: id.clone(),
                    exists,
                }
            })
            .collect()
    }
}

/// H-8's typed errors (the UI renders the `error` tag; `path`/name is
/// what the second confirmation dialog shows).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", tag = "error")]
pub enum DeleteFileError {
    EntryNotFound { id: String },
    /// The entry records no file (failed download, legacy entry).
    NoFile { id: String },
    /// The file is gone since it was listed.
    FileMissing { path: String },
    /// This platform has no trash to move the file to.
    NoTrash { path: String },
    /// Permanent deletion refused without the explicit second
    /// confirmation (`confirmed: true`).
    ConfirmationRequired { path: String },
    DeleteFailed { detail: String },
}

impl std::fmt::Display for DeleteFileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DeleteFileError::EntryNotFound { id } => write!(f, "no history entry: {id}"),
            DeleteFileError::NoFile { id } => write!(f, "entry has no file: {id}"),
            DeleteFileError::FileMissing { path } => write!(f, "file not found: {path}"),
            DeleteFileError::NoTrash { path } => {
                write!(f, "this platform has no trash: {path}")
            }
            DeleteFileError::ConfirmationRequired { path } => {
                write!(f, "permanent deletion needs confirmation: {path}")
            }
            DeleteFileError::DeleteFailed { detail } => write!(f, "delete failed: {detail}"),
        }
    }
}

impl std::error::Error for DeleteFileError {}

/// The system seam behind H-8's file deletion; the fake in the tests and
/// [`RealTrash`] in production are the only implementations.
pub trait TrashBridge: Send + Sync {
    /// Whether this platform has a system trash at all.
    fn has_trash(&self) -> bool;
    /// Move the file to the system trash.
    fn trash(&self, path: &Path) -> Result<(), String>;
    /// Delete the file for real (only reachable with `confirmed: true`).
    fn delete_permanently(&self, path: &Path) -> Result<(), String>;
}

/// The real bridge: the `trash` crate implements the Windows Recycle Bin,
/// the macOS Trash and the freedesktop trash spec — all three first-class
/// platforms have a system trash, so `has_trash` is true here.
pub struct RealTrash;

impl TrashBridge for RealTrash {
    fn has_trash(&self) -> bool {
        true
    }
    fn trash(&self, path: &Path) -> Result<(), String> {
        trash::delete(path).map_err(|e| e.to_string())
    }
    fn delete_permanently(&self, path: &Path) -> Result<(), String> {
        std::fs::remove_file(path).map_err(|e| e.to_string())
    }
}

/// H-8: delete an entry's FILE (trash or, after the second confirmation,
/// permanent) and then remove the entry. Pure over the store and the
/// bridge so tests drive the fake; the command wires [`RealTrash`].
pub fn delete_file_with(
    store: &HistoryStore,
    bridge: &dyn TrashBridge,
    id: &str,
    mode: &str,
    confirmed: bool,
) -> Result<(), DeleteFileError> {
    let entry = store
        .entry(id)
        .ok_or_else(|| DeleteFileError::EntryNotFound { id: id.to_string() })?;
    let Some(path) = entry.file_path.clone() else {
        return Err(DeleteFileError::NoFile { id: id.to_string() });
    };
    let p = PathBuf::from(&path);
    // L-5's rule applies here too: only absolute, system-built paths.
    if !p.is_absolute() {
        return Err(DeleteFileError::DeleteFailed {
            detail: format!("not an absolute path: {path}"),
        });
    }
    if !p.exists() {
        return Err(DeleteFileError::FileMissing { path });
    }
    match mode {
        "trash" => {
            if !bridge.has_trash() {
                return Err(DeleteFileError::NoTrash { path });
            }
            bridge
                .trash(&p)
                .map_err(|detail| DeleteFileError::DeleteFailed { detail })?;
        }
        "permanent" => {
            if !confirmed {
                return Err(DeleteFileError::ConfirmationRequired { path });
            }
            bridge
                .delete_permanently(&p)
                .map_err(|detail| DeleteFileError::DeleteFailed { detail })?;
        }
        other => {
            return Err(DeleteFileError::DeleteFailed {
                detail: format!("unknown mode: {other}"),
            });
        }
    }
    store.remove(&[id.to_string()]);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "winch_history_test_{}_{}",
            tag,
            std::process::id()
        ));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn store_in(dir: &Path) -> HistoryStore {
        HistoryStore::new(&dir.join("history.json")).with_thumbs_dir(dir.join("thumbnails"))
    }

    fn entry(id: &str, title: &str, ok: bool, url: &str) -> HistoryEntry {
        HistoryEntry {
            id: id.into(),
            url: url.into(),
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
            platform: None,
            channel: None,
            duration_secs: None,
            thumbnail_url: None,
            thumb_path: None,
            quality: None,
            container: None,
            file_size: None,
            status: None,
            started_at_ms: None,
            finished_at_ms: None,
        }
    }

    fn entry_at(dir: &Path, id: &str, ok: bool) -> HistoryEntry {
        let mut e = entry(id, id, ok, "https://youtu.be/x");
        e.file_path = Some(dir.join(format!("{id}.mp3")).to_string_lossy().to_string());
        e
    }

    fn put_file(dir: &Path, name: &str, body: &[u8]) -> PathBuf {
        let p = dir.join(name);
        std::fs::write(&p, body).unwrap();
        p
    }

    // --- H-10: 0.0.x-shaped entries load with derived defaults ---

    #[test]
    fn legacy_00x_entries_load_with_defaults_and_inferred_platform() {
        let dir = temp_dir("legacy");
        let path = dir.join("history.json");
        // exactly the 0.0.x shape: no id, no platform, no status/times
        std::fs::write(
            &path,
            r#"[
            {"url":"https://youtu.be/dQw4w9WgXcQ","title":"t","mode":"audio","ok":true,"ts":42,"filePath":null},
            {"url":"https://vk.com/video-1_2","title":"v","mode":"video","ok":false,"ts":43,"filePath":null},
            {"url":"https://example.com/whatever","title":"o","mode":"audio","ok":true,"ts":44,"filePath":null}
        ]"#,
        )
        .unwrap();
        let entries = HistoryStore::new(&path).load();
        assert_eq!(entries.len(), 3);
        let cases = [
            (0, "youtube", "completed", true),
            (1, "vk", "failed", false),
            (2, "other", "completed", true),
        ];
        for (i, want_platform, want_status, want_ok) in cases {
            let e = &entries[i];
            assert_eq!(e.id, format!("legacy-{i}"), "stable fallback id");
            assert_eq!(e.platform.as_deref(), Some(want_platform), "row {i}");
            assert_eq!(e.status.as_deref(), Some(want_status), "row {i}");
            assert_eq!(e.ok, want_ok);
            assert_eq!(e.started_at_ms, Some(42 + i as i64), "ts fills both times");
            assert_eq!(e.finished_at_ms, Some(42 + i as i64));
            assert_eq!(e.error_class, None);
            assert_eq!(e.thumb_path, None);
        }
        // and the pure classifier itself, positive + negative per link shape
        assert_eq!(infer_platform("https://www.youtube.com/watch?v=x"), "youtube");
        assert_eq!(infer_platform("https://vk.com/video-1_2"), "vk");
        assert_eq!(infer_platform("https://example.com/video"), "other");
        assert_eq!(infer_platform("not a link"), "other");
    }

    // --- H-3: capacity + eviction deletes the cached thumbnail ---

    #[test]
    fn eviction_at_capacity_removes_oldest_and_its_thumbnail() {
        let dir = temp_dir("evict");
        let store = store_in(&dir);
        let thumbs = dir.join("thumbnails");
        std::fs::create_dir_all(&thumbs).unwrap();

        // seed the file with HISTORY_MAX entries: entry 0 is the newest
        // survivor ("keep"), the LAST is the oldest ("oldest"), each with
        // a cached thumbnail on disk
        let mut seeded = Vec::new();
        for i in 0..HISTORY_MAX {
            let id = if i == 0 {
                "keep".to_string()
            } else if i == HISTORY_MAX - 1 {
                "oldest".to_string()
            } else {
                format!("m{i}")
            };
            let mut e = entry(&id, &id, true, "https://youtu.be/x");
            e.thumbnail_url = Some("https://i.ytimg.com/vi/x/hq.jpg".into());
            seeded.push(e);
        }
        put_file(&thumbs, "keep", b"img");
        put_file(&thumbs, "oldest", b"img");
        std::fs::write(
            dir.join("history.json"),
            serde_json::to_vec(&seeded).unwrap(),
        )
        .unwrap();

        let mut fresh = entry("fresh", "fresh", true, "https://youtu.be/y");
        fresh.thumbnail_url = Some("https://i.ytimg.com/vi/y/hq.jpg".into());
        store.append(&fresh).unwrap();

        let entries = store.load();
        assert_eq!(entries.len(), HISTORY_MAX, "capacity holds");
        assert_eq!(entries[0].id, "fresh", "newest first");
        assert!(entries.iter().all(|e| e.id != "oldest"), "oldest evicted");
        assert!(
            !thumbs.join("oldest").exists(),
            "evicted entry's cached thumbnail deleted with it"
        );
        assert!(thumbs.join("keep").exists(), "survivor's thumbnail stays");
    }

    // --- H-6: one batched existence answer ---

    #[test]
    fn check_files_answers_one_batched_result() {
        let dir = temp_dir("check");
        let store = store_in(&dir);
        let here = put_file(&dir, "real.mp3", b"x");
        for (id, path) in [
            ("have", Some(here.to_string_lossy().to_string())),
            ("gone", Some(dir.join("nope.mp3").to_string_lossy().to_string())),
            ("nofile", None),
        ] {
            let mut e = entry(id, id, true, "https://youtu.be/x");
            e.file_path = path;
            store.append(&e).unwrap();
        }
        let statuses = store.check_files(&["have".into(), "gone".into(), "nofile".into(), "ghost".into()]);
        let want = [
            ("have", true),
            ("gone", false),
            ("nofile", false),
            ("ghost", false),
        ];
        assert_eq!(statuses.len(), want.len(), "one answer per id, same order");
        for (st, (id, exists)) in statuses.iter().zip(want) {
            assert_eq!(st.id, id);
            assert_eq!(st.exists, exists, "id {id}");
        }
    }

    // --- H-7/H-9: removal and clear keep every file ---

    #[test]
    fn remove_keeps_records_only_files_stay() {
        let dir = temp_dir("remove");
        let store = store_in(&dir);
        let thumbs = dir.join("thumbnails");
        std::fs::create_dir_all(&thumbs).unwrap();
        for id in ["a", "b"] {
            store.append(&entry_at(&dir, id, true)).unwrap();
            put_file(&thumbs, id, b"img");
        }
        put_file(&dir, "a.mp3", b"media");
        put_file(&dir, "b.mp3", b"media");

        let removed = store.remove(&["a".into()]);
        assert_eq!(removed, 1);
        let ids: Vec<String> = store.load().iter().map(|e| e.id.clone()).collect();
        assert_eq!(ids, vec!["b".to_string()], "record a is gone");
        assert!(thumbs.join("a").exists(), "cached thumbnail never touched");
        assert!(dir.join("a.mp3").exists(), "downloaded file never touched");
        // unknown id: no-op
        assert_eq!(store.remove(&["ghost".into()]), 0);
    }

    #[test]
    fn clear_keeps_records_only_files_stay() {
        let dir = temp_dir("clear");
        let store = store_in(&dir);
        let thumbs = dir.join("thumbnails");
        std::fs::create_dir_all(&thumbs).unwrap();
        for id in ["a", "b"] {
            store.append(&entry_at(&dir, id, true)).unwrap();
            put_file(&thumbs, id, b"img");
        }
        put_file(&dir, "a.mp3", b"media");

        let cleared = store.clear();
        assert_eq!(cleared, 2);
        assert!(store.load().is_empty(), "no records left");
        assert!(thumbs.join("a").exists(), "cached thumbnails stay");
        assert!(dir.join("a.mp3").exists(), "downloaded files stay");
    }

    // --- H-2: load fills thumbPath only when the cache file exists ---

    #[test]
    fn load_fills_thumb_path_from_the_cache_dir() {
        let dir = temp_dir("thumbs");
        let store = store_in(&dir);
        let thumbs = dir.join("thumbnails");
        std::fs::create_dir_all(&thumbs).unwrap();
        store.append(&entry("cached", "cached", true, "https://youtu.be/x"))
            .unwrap();
        store.append(&entry("bare", "bare", true, "https://youtu.be/x"))
            .unwrap();
        put_file(&thumbs, "cached", b"img");

        let entries = store.load();
        let cached = entries.iter().find(|e| e.id == "cached").unwrap();
        assert_eq!(
            cached.thumb_path.as_deref(),
            Some(thumbs.join("cached").to_str().unwrap()),
            "thumbPath points at the cache file"
        );
        let bare = entries.iter().find(|e| e.id == "bare").unwrap();
        assert_eq!(bare.thumb_path, None, "no cache file, no path");
        assert_eq!(thumb_path(&thumbs, "../evil"), None);
        assert_eq!(thumb_path(&thumbs, ""), None);
        assert_eq!(thumb_path(&thumbs, "a/b"), None);
    }

    // --- H-8: trash vs permanent behind the fake bridge ---

    struct FakeTrash {
        has_trash: bool,
        trashed: std::sync::Mutex<Vec<PathBuf>>,
        deleted: std::sync::Mutex<Vec<PathBuf>>,
    }

    impl FakeTrash {
        fn with_trash() -> Self {
            Self {
                has_trash: true,
                trashed: std::sync::Mutex::new(Vec::new()),
                deleted: std::sync::Mutex::new(Vec::new()),
            }
        }
        fn without_trash() -> Self {
            Self {
                has_trash: false,
                trashed: std::sync::Mutex::new(Vec::new()),
                deleted: std::sync::Mutex::new(Vec::new()),
            }
        }
    }

    impl TrashBridge for FakeTrash {
        fn has_trash(&self) -> bool {
            self.has_trash
        }
        fn trash(&self, path: &Path) -> Result<(), String> {
            // the real thing moves the file out of its old place
            std::fs::remove_file(path).ok();
            self.trashed.lock().unwrap().push(path.to_path_buf());
            Ok(())
        }
        fn delete_permanently(&self, path: &Path) -> Result<(), String> {
            std::fs::remove_file(path).ok();
            self.deleted.lock().unwrap().push(path.to_path_buf());
            Ok(())
        }
    }

    fn file_entry(dir: &Path, id: &str) -> HistoryEntry {
        let mut e = entry(id, id, true, "https://youtu.be/x");
        e.file_path = Some(dir.join(format!("{id}.mp3")).to_string_lossy().to_string());
        e
    }

    #[test]
    fn trash_mode_moves_file_then_removes_entry() {
        let dir = temp_dir("trash");
        let store = store_in(&dir);
        store.append(&file_entry(&dir, "a")).unwrap();
        let f = put_file(&dir, "a.mp3", b"media");
        let fake = FakeTrash::with_trash();

        delete_file_with(&store, &fake, "a", "trash", false).unwrap();
        assert_eq!(fake.trashed.lock().unwrap().len(), 1, "went to the trash");
        assert!(fake.deleted.lock().unwrap().is_empty(), "permanent never ran");
        assert!(!f.exists(), "file left its old place");
        assert!(store.entry("a").is_none(), "entry removed after deletion");
    }

    #[test]
    fn permanent_mode_needs_nothing_but_the_confirmation_flag() {
        let dir = temp_dir("perm");
        let store = store_in(&dir);
        store.append(&file_entry(&dir, "a")).unwrap();
        let f = put_file(&dir, "a.mp3", b"media");
        let fake = FakeTrash::with_trash();

        // the second confirmation names the file and sets confirmed
        delete_file_with(&store, &fake, "a", "permanent", true).unwrap();
        assert_eq!(*fake.deleted.lock().unwrap(), vec![f.clone()], "deleted for real");
        assert!(fake.trashed.lock().unwrap().is_empty(), "trash never ran");
        assert!(!f.exists());
        assert!(store.entry("a").is_none(), "entry removed after deletion");
    }

    #[test]
    fn permanent_is_refused_without_the_confirmation_flag() {
        let dir = temp_dir("perm_refused");
        let store = store_in(&dir);
        store.append(&file_entry(&dir, "a")).unwrap();
        let f = put_file(&dir, "a.mp3", b"media");
        let fake = FakeTrash::with_trash();

        let err = delete_file_with(&store, &fake, "a", "permanent", false).unwrap_err();
        assert_eq!(
            err,
            DeleteFileError::ConfirmationRequired {
                path: f.to_string_lossy().to_string()
            },
            "typed error carries the file name for the dialog"
        );
        assert!(f.exists(), "nothing was deleted");
        assert!(store.entry("a").is_some(), "entry stays");
        assert!(fake.deleted.lock().unwrap().is_empty() && fake.trashed.lock().unwrap().is_empty());
    }

    #[test]
    fn platform_without_trash_returns_the_typed_error() {
        let dir = temp_dir("notrash");
        let store = store_in(&dir);
        store.append(&file_entry(&dir, "a")).unwrap();
        let f = put_file(&dir, "a.mp3", b"media");
        let fake = FakeTrash::without_trash();

        let err = delete_file_with(&store, &fake, "a", "trash", false).unwrap_err();
        assert_eq!(
            err,
            DeleteFileError::NoTrash { path: f.to_string_lossy().to_string() },
            "trash says so when the platform has none"
        );
        assert!(f.exists(), "file untouched");
        assert!(store.entry("a").is_some(), "entry stays");
    }

    #[test]
    fn deletion_rejects_missing_entries_files_and_bad_modes() {
        let dir = temp_dir("del_neg");
        let store = store_in(&dir);
        let fake = FakeTrash::with_trash();
        // unknown id
        assert_eq!(
            delete_file_with(&store, &fake, "ghost", "trash", false),
            Err(DeleteFileError::EntryNotFound { id: "ghost".into() })
        );
        // entry without a file
        let mut e = entry("nofile", "nofile", false, "https://youtu.be/x");
        e.file_path = None;
        store.append(&e).unwrap();
        assert_eq!(
            delete_file_with(&store, &fake, "nofile", "trash", false),
            Err(DeleteFileError::NoFile { id: "nofile".into() })
        );
        // file gone since it was listed
        store.append(&file_entry(&dir, "gone")).unwrap();
        assert_eq!(
            delete_file_with(&store, &fake, "gone", "trash", false),
            Err(DeleteFileError::FileMissing {
                path: dir.join("gone.mp3").to_string_lossy().to_string()
            })
        );
        // unknown mode
        store.append(&file_entry(&dir, "m")).unwrap();
        put_file(&dir, "m.mp3", b"media");
        assert!(matches!(
            delete_file_with(&store, &fake, "m", " shred ", false),
            Err(DeleteFileError::DeleteFailed { .. })
        ));
        assert!(dir.join("m.mp3").exists(), "bad mode deletes nothing");
    }

    // --- the rest of the store behaviours, kept green from PR 3 ---

    #[test]
    fn failure_records_class_sentence_and_capped_output() {
        let dir = temp_dir("failure_fields");
        let store = store_in(&dir);
        let mut e = entry("x", "x", false, "https://youtu.be/x");
        e.failure("auth_required", "YouTube needs you to sign in.", "tail");
        store.append(&e).unwrap();
        let loaded = store.load();
        assert_eq!(loaded[0].error_class.as_deref(), Some("auth_required"));
        assert_eq!(
            loaded[0].error_message.as_deref(),
            Some("YouTube needs you to sign in.")
        );
        assert_eq!(loaded[0].engine_output.as_deref(), Some("tail"));
        assert_eq!(loaded[0].status.as_deref(), Some("failed"));
        // the output cap: 3000 chars in, 2000 out
        let mut e = entry("y", "y", false, "https://youtu.be/x");
        e.failure("unknown", "Something went wrong.", &"ж".repeat(3000));
        assert_eq!(e.engine_output.as_ref().unwrap().chars().count(), 2000);
    }

    #[test]
    fn missing_or_corrupt_file_loads_empty() {
        let dir = temp_dir("missing");
        assert!(HistoryStore::new(&dir.join("h.json")).load().is_empty());
        let path = dir.join("corrupt.json");
        std::fs::write(&path, "not json").unwrap();
        assert!(HistoryStore::new(&path).load().is_empty());
    }

    #[test]
    fn append_then_load_roundtrip_newest_first() {
        let dir = temp_dir("roundtrip");
        let store = store_in(&dir);
        store.append(&entry("one", "one", true, "https://youtu.be/x")).unwrap();
        store.append(&entry("two", "two", false, "https://youtu.be/x")).unwrap();
        let entries = store.load();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].id, "two");
        assert_eq!(entries[1].id, "one");
        assert_eq!(entries[0].status.as_deref(), Some("failed"));
        assert_eq!(entries[1].status.as_deref(), Some("completed"));
    }

    #[test]
    fn thumb_path_never_escapes_the_cache_dir() {
        let thumbs = temp_dir("thumbpath");
        assert_eq!(thumb_path(&thumbs, "job1"), Some(thumbs.join("job1")));
        for hostile in ["", "..", ".", "a/b", "a\\b", "a\0b", "/abs"] {
            assert_eq!(thumb_path(&thumbs, hostile), None, "id {hostile:?}");
        }
    }

    /// A real 1x1 transparent PNG (the smallest well-formed one).
    const TINY_PNG: &[u8] = &[
        0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D,
        0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01,
        0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4, 0x89, 0x00, 0x00, 0x00,
        0x0D, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x00, 0x01, 0x00, 0x00,
        0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49,
        0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
    ];

    #[test]
    fn cached_thumbnail_loads_as_a_data_url() {
        let thumbs = temp_dir("thumbok");
        std::fs::write(thumbs.join("job1"), TINY_PNG).unwrap();
        let url = load_thumb_data_url(&thumbs, "job1").unwrap();
        assert!(url.starts_with("data:image/png;base64,"), "{url}");
        // the payload is the file, base64-encoded (no padding surprises)
        assert!(url.len() > "data:image/png;base64,".len());
    }

    #[test]
    fn cached_thumbnail_unknown_id_is_an_error() {
        let thumbs = temp_dir("thumbmiss");
        std::fs::write(thumbs.join("job1"), TINY_PNG).unwrap();
        assert_eq!(load_thumb_data_url(&thumbs, "nope"), Err("not_cached".into()));
    }

    #[test]
    fn cached_thumbnail_refuses_hostile_ids() {
        let thumbs = temp_dir("thumbesc");
        assert_eq!(load_thumb_data_url(&thumbs, "../x"), Err("bad_thumbnail_id".into()));
        assert_eq!(load_thumb_data_url(&thumbs, "a/b"), Err("bad_thumbnail_id".into()));
        assert_eq!(load_thumb_data_url(&thumbs, "a\\b"), Err("bad_thumbnail_id".into()));
    }

    #[test]
    fn cached_thumbnail_refuses_oversized_files() {
        let thumbs = temp_dir("thumbbig");
        let big = vec![0u8; crate::thumbnail::MAX_BYTES + 1];
        std::fs::write(thumbs.join("big"), big).unwrap();
        assert_eq!(load_thumb_data_url(&thumbs, "big"), Err("too_large".into()));
    }
}
