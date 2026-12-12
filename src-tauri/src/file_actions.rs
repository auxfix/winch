//! PR 8 / L-1…L-5: the local file actions behind the queue's finished rows
//! — open a file with its default handler, show it in the system file
//! manager, copy its full path.
//!
//! The three `#[tauri::command(async)]` wrappers live in `lib.rs` (the
//! async-command gate reads the registration list there); everything they
//! need is dispatched through the [`SystemBridge`] seam below, so tests
//! drive a fake and never launch anything. Paths stay absolute `PathBuf`s
//! built with the platform's own separators (L-5 — `Path::parent`, never
//! hand-made joins); a relative path or a missing file is a typed
//! [`FileActionError`].

use std::path::Path;

use serde::Serialize;
use tauri::AppHandle;
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_opener::{Error as OpenerError, OpenerExt};

/// L-1's typed outcome: `Opened` starts the file with its default handler;
/// `NoHandler` means the system has none registered for this file type —
/// the UI reads it as the cue to offer Show in folder instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum OpenOutcome {
    Opened,
    NoHandler,
}

/// L-2's typed outcome: the file was selected in the file manager, or the
/// parent folder was opened because selection is unavailable or failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RevealOutcome {
    Revealed,
    FolderOpened,
}

/// The typed errors for all three actions (the UI renders the `error` tag).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", tag = "error")]
pub enum FileActionError {
    /// L-5: the platform builds these paths; a relative one is a bug upstream.
    RelativePath { path: String },
    /// The file is gone since it was listed.
    NotFound { path: String },
    OpenFailed { detail: String },
    RevealFailed { detail: String },
    ClipboardFailed { detail: String },
}

impl std::fmt::Display for FileActionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FileActionError::RelativePath { path } => write!(f, "not an absolute path: {path}"),
            FileActionError::NotFound { path } => write!(f, "file not found: {path}"),
            FileActionError::OpenFailed { detail } => write!(f, "open failed: {detail}"),
            FileActionError::RevealFailed { detail } => write!(f, "show in folder failed: {detail}"),
            FileActionError::ClipboardFailed { detail } => write!(f, "clipboard failed: {detail}"),
        }
    }
}

impl std::error::Error for FileActionError {}

/// The system seam behind the three actions; the fake in the tests below
/// and [`RealBridge`] in production are the only implementations.
pub trait SystemBridge: Send + Sync {
    /// L-1: start `path` with the system's default handler.
    fn open(&self, path: &Path) -> Result<OpenOutcome, String>;
    /// L-2: open the file manager with `path` selected.
    fn reveal(&self, path: &Path) -> Result<(), String>;
    /// L-3: put `text` on the system clipboard.
    fn copy_text(&self, text: &str) -> Result<(), String>;
}

/// Shared validation for all three actions: absolute (L-5) and still there.
fn validate(path: &Path) -> Result<(), FileActionError> {
    if !path.is_absolute() {
        return Err(FileActionError::RelativePath { path: path.display().to_string() });
    }
    if !path.exists() {
        return Err(FileActionError::NotFound { path: path.display().to_string() });
    }
    Ok(())
}

/// L-1 dispatcher: validate, then let the bridge start the file.
pub fn open_with(bridge: &dyn SystemBridge, path: &Path) -> Result<OpenOutcome, FileActionError> {
    validate(path)?;
    bridge.open(path).map_err(|detail| FileActionError::OpenFailed { detail })
}

/// L-2 dispatcher: reveal with selection where the system supports it
/// (Explorer, Finder, the D-Bus file-manager interface on Linux); on
/// failure fall back to opening the parent folder.
pub fn show_in_folder_with(
    bridge: &dyn SystemBridge,
    path: &Path,
) -> Result<RevealOutcome, FileActionError> {
    validate(path)?;
    if bridge.reveal(path).is_ok() {
        return Ok(RevealOutcome::Revealed);
    }
    // no selection support here: open the parent folder instead —
    // `Path::parent`, no hand-made join (L-5)
    let folder = path
        .parent()
        .ok_or_else(|| FileActionError::RevealFailed {
            detail: format!("{} has no parent folder", path.display()),
        })?;
    bridge
        .open(folder)
        .map(|_| RevealOutcome::FolderOpened)
        .map_err(|detail| FileActionError::RevealFailed { detail })
}

/// L-3 dispatcher: the full path on the clipboard.
pub fn copy_path_with(bridge: &dyn SystemBridge, path: &Path) -> Result<(), FileActionError> {
    validate(path)?;
    bridge
        .copy_text(&path.display().to_string())
        .map_err(|detail| FileActionError::ClipboardFailed { detail })
}

/// The production bridge: the opener plugin (already a dependency — it
/// drives the cookies guide too) handles open + reveal, with Explorer,
/// Finder and the D-Bus `org.freedesktop.FileManager1` interface as its
/// per-platform reveal backends; the clipboard-manager plugin copies.
pub struct RealBridge {
    pub app: AppHandle,
}

impl SystemBridge for RealBridge {
    fn open(&self, path: &Path) -> Result<OpenOutcome, String> {
        // the plugin's Rust API takes the path as a string (it forwards it
        // to the `open` crate); display() keeps the platform's separators
        match self.app.opener().open_path(path.display().to_string(), None::<&str>) {
            Ok(()) => Ok(OpenOutcome::Opened),
            Err(err) if no_default_handler(&err) => Ok(OpenOutcome::NoHandler),
            Err(err) => Err(err.to_string()),
        }
    }

    fn reveal(&self, path: &Path) -> Result<(), String> {
        self.app.opener().reveal_item_in_dir(path).map_err(|err| err.to_string())
    }

    fn copy_text(&self, text: &str) -> Result<(), String> {
        self.app.clipboard().write_text(text).map_err(|err| err.to_string())
    }
}

/// L-1: is this failure "no default handler registered"? The opener plugin
/// has no dedicated variant for it, so the portable signal is the error:
/// on Windows ShellExecuteExW reports SE_ERR_NOASSOC (31) as the OS error
/// code; on Linux the `open` crate tries every launcher and reports the
/// last one failing — `xdg-open` exits nonzero exactly when nothing is
/// registered; macOS fails inside NSWorkspace with the same shape.
/// `ForbiddenPath` and friends stay real errors.
fn no_default_handler(err: &OpenerError) -> bool {
    if let OpenerError::Io(io) = err
        && io.raw_os_error() == Some(31)
    {
        return true; // SE_ERR_NOASSOC on Windows
    }
    let text = err.to_string().to_ascii_lowercase();
    (text.contains("launcher") && text.contains("failed"))
        || text.contains("no application")
        || text.contains("not associated")
        || text.contains("noassoc")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::Mutex;

    /// The fake bridge: configurable results, every call recorded — no
    /// process is started, no window is opened.
    struct Fake {
        open_result: Result<OpenOutcome, String>,
        reveal_result: Result<(), String>,
        opened: Mutex<Vec<String>>,
        revealed: Mutex<Vec<String>>,
        copied: Mutex<Vec<String>>,
    }

    impl Fake {
        fn new() -> Self {
            Fake {
                open_result: Ok(OpenOutcome::Opened),
                reveal_result: Ok(()),
                opened: Mutex::new(Vec::new()),
                revealed: Mutex::new(Vec::new()),
                copied: Mutex::new(Vec::new()),
            }
        }

        fn calls(&self) -> Vec<String> {
            self.opened
                .lock()
                .unwrap()
                .iter()
                .chain(self.revealed.lock().unwrap().iter())
                .cloned()
                .collect()
        }
    }

    impl SystemBridge for Fake {
        fn open(&self, path: &Path) -> Result<OpenOutcome, String> {
            self.opened.lock().unwrap().push(path.display().to_string());
            self.open_result.clone()
        }

        fn reveal(&self, path: &Path) -> Result<(), String> {
            self.revealed.lock().unwrap().push(path.display().to_string());
            self.reveal_result.clone()
        }

        fn copy_text(&self, text: &str) -> Result<(), String> {
            self.copied.lock().unwrap().push(text.to_string());
            Ok(())
        }
    }

    /// A real file so `validate` passes without touching the system.
    fn real_file(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("winch-file-actions-{}-{name}", std::process::id()));
        fs::write(&path, b"x").expect("write temp file");
        path
    }

    #[test]
    fn relative_paths_are_rejected_for_all_three_actions() {
        let rel = Path::new("downloads/song.mp3");
        let f = Fake::new();
        let expected = FileActionError::RelativePath { path: rel.display().to_string() };
        assert_eq!(open_with(&f, rel), Err(expected.clone()));
        assert_eq!(show_in_folder_with(&f, rel), Err(expected.clone()));
        assert_eq!(copy_path_with(&f, rel), Err(expected));
        assert!(f.calls().is_empty(), "no system call for a relative path");
    }

    #[test]
    fn missing_files_are_a_typed_error_for_all_three_actions() {
        let missing = std::env::temp_dir().join(format!("winch-missing-{}.mp3", std::process::id()));
        let f = Fake::new();
        let expected = FileActionError::NotFound { path: missing.display().to_string() };
        assert_eq!(open_with(&f, &missing), Err(expected.clone()));
        assert_eq!(show_in_folder_with(&f, &missing), Err(expected.clone()));
        assert_eq!(copy_path_with(&f, &missing), Err(expected));
        assert!(f.calls().is_empty(), "no system call for a missing file");
    }

    #[test]
    fn open_reports_no_handler_as_a_typed_outcome() {
        let path = real_file("no-handler.mp3");
        let mut f = Fake::new();
        f.open_result = Ok(OpenOutcome::NoHandler);
        assert_eq!(open_with(&f, &path), Ok(OpenOutcome::NoHandler), "the UI's cue to offer Show in folder");
        f.open_result = Ok(OpenOutcome::Opened);
        assert_eq!(open_with(&f, &path), Ok(OpenOutcome::Opened), "a normal open stays Opened");
        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn show_in_folder_falls_back_to_the_parent_folder() {
        let path = real_file("reveal.mp3");
        let folder = path.parent().unwrap().display().to_string();
        let mut f = Fake::new();
        assert_eq!(show_in_folder_with(&f, &path), Ok(RevealOutcome::Revealed), "selection supported");
        f.reveal_result = Err("no file manager".into());
        assert_eq!(show_in_folder_with(&f, &path), Ok(RevealOutcome::FolderOpened), "parent folder opened");
        assert_eq!(f.opened.lock().unwrap().last().unwrap(), &folder, "the PARENT folder, not the file");
        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn copy_puts_the_full_path_on_the_clipboard() {
        let path = real_file("copy.mp3");
        let f = Fake::new();
        assert_eq!(copy_path_with(&f, &path), Ok(()));
        assert_eq!(f.copied.lock().unwrap().last().unwrap(), &path.display().to_string());
        fs::remove_file(&path).unwrap();
    }
}
