//! File names, folders and space (N-1…N-7). Everything here is pure or
//! filesystem-local and unit-tested on every OS: the token template
//! engine (N-1), platform subfolders (N-2), the triple-OS sanitizer
//! (N-3), collision-free targets (N-4), partial-file discovery (N-5),
//! the folder probe (N-6) and the space math (N-7).

use crate::platform::{self, Platform};

/// N-1: the valid tokens, in display order (the error lists them).
pub const TOKENS: [&str; 8] = [
    "title",
    "channel",
    "platform",
    "quality",
    "year",
    "date",
    "index",
    "id",
];

/// N-3: at most 200 characters before the extension.
pub const MAX_STEM_CHARS: usize = 200;

/// The one-line error for an unknown token (N-1) — the message lists
/// every valid token.
fn token_error(bad: &str) -> String {
    format!("unknown token {{{bad}}} — valid tokens: {}", TOKENS.join(", "))
}

/// Scan a template for `{token}` occurrences. A token that is not one
/// of [`TOKENS`] (or an unterminated `{`) is an error listing the valid
/// tokens (N-1). A stray `}` without an opening `{` is literal text.
pub fn validate_template(template: &str) -> Result<(), String> {
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        let after = &rest[open + 1..];
        match after.find('}') {
            Some(close) => {
                let name = &after[..close];
                if !TOKENS.contains(&name) {
                    return Err(token_error(name));
                }
                rest = &after[close + 1..];
            }
            None => return Err(token_error(after)),
        }
    }
    Ok(())
}

/// N-1: the values one render fills the tokens with. Empty fields
/// render as empty strings (the sanitizer and the fallback below keep
/// the result a valid, non-empty file name).
pub struct TemplateVars<'a> {
    pub title: &'a str,
    pub channel: &'a str,
    pub platform: &'a str,
    pub quality: &'a str,
    pub year: &'a str,
    pub date: &'a str,
    pub index: &'a str,
    pub id: &'a str,
}

/// Render a validated template. Tokens are replaced with the given
/// values; an empty value leaves the joiner text as-is (cleaned up by
/// the sanitizer).
pub fn render(template: &str, vars: &TemplateVars) -> String {
    let mut out = template.to_string();
    for (token, value) in [
        ("{title}", vars.title),
        ("{channel}", vars.channel),
        ("{platform}", vars.platform),
        ("{quality}", vars.quality),
        ("{year}", vars.year),
        ("{date}", vars.date),
        ("{index}", vars.index),
        ("{id}", vars.id),
    ] {
        out = out.replace(token, value);
    }
    out
}

/// N-3: a name valid on Windows, macOS and Linux at once, whatever
/// system the app runs on:
/// - forbidden characters (`< > : " / \ | ? *`) and control characters
///   replaced with `_`;
/// - reserved device names (CON, PRN, AUX, NUL, COM1–9, LPT1–9 — also
///   when they carry an extension, case-insensitive) suffixed with `_`;
/// - no trailing dot or space;
/// - at most 200 characters before the extension, cut on a character
///   boundary;
/// - Unicode and emoji kept.
///
/// An empty result falls back to "download" so a template of only
/// empty tokens still yields a usable name.
pub fn sanitize(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    // split on the LAST dot: extension = after it, stem = before it
    let (stem, ext) = match cleaned.rfind('.') {
        Some(pos) if pos > 0 && pos < cleaned.len() - 1 => {
            (&cleaned[..pos], &cleaned[pos..])
        }
        _ => (cleaned.as_str(), ""),
    };
    let stem: String = stem.chars().take(MAX_STEM_CHARS).collect();
    // reserved device names are case-insensitive and apply to the stem
    // even with an extension ("CON.mp3" is reserved on Windows)
    let upper = stem.to_ascii_uppercase();
    let reserved = matches!(upper.as_str(),
        "CON" | "PRN" | "AUX" | "NUL"
        | "COM1" | "COM2" | "COM3" | "COM4" | "COM5" | "COM6" | "COM7" | "COM8" | "COM9"
        | "LPT1" | "LPT2" | "LPT3" | "LPT4" | "LPT5" | "LPT6" | "LPT7" | "LPT8" | "LPT9"
    );
    let stem = if reserved { format!("{stem}_") } else { stem };
    // no trailing dot or space (Windows refuses; harmless elsewhere)
    let mut out = format!("{stem}{ext}");
    while out.ends_with('.') || out.ends_with(' ') {
        out.pop();
    }
    if out.is_empty() {
        "download".to_string()
    } else {
        out
    }
}

/// N-2: the subfolder for a platform — the display name for
/// first-class platforms, `Other` for generic links.
pub fn subfolder(p: Platform) -> &'static str {
    match p {
        Platform::Other => "Other",
        _ => platform::profile(p).display_name,
    }
}

/// N-4: the first free target in `directory` for the wanted base name
/// and extension — `base.ext`, then `base (1).ext`, `base (2).ext`, …
/// (Chrome-style numbering, #64). An existing file is never silently
/// overwritten and never silently skipped (N-4); history records the real
/// path. Symlinks count as occupied (`symlink_metadata` does not follow
/// links).
pub fn free_target(directory: &std::path::Path, base: &str, ext: &str) -> std::path::PathBuf {
    let candidate = |n: u32| {
        let name = if n == 0 {
            format!("{base}.{ext}")
        } else {
            format!("{base} ({n}).{ext}")
        };
        directory.join(name)
    };
    let occupied = |p: &std::path::Path| std::fs::symlink_metadata(p).is_ok();
    let mut n = 0u32;
    loop {
        let path = candidate(n);
        if !occupied(&path) {
            return path;
        }
        // 4 billion + 1 is not reachable in practice; the counter never
        // skips a number (N-4)
        n = n.saturating_add(1);
    }
}

/// N-5: the partial-file siblings a cancelled/interrupted download of
/// `target` may have left next to it (`.part`, yt-dlp fragment files
/// `*.part-FragNNN`, `.ytdl`, `.temp`) — for the later cleanup and the
/// resume check. Missing directory → empty list; never errors.
/// `#[allow(dead_code)]`: the consumer is Q-6's cancel cleanup (PR 7);
/// the function is complete and tested now.
#[allow(dead_code)]
pub fn partial_siblings(target: &std::path::Path) -> Vec<std::path::PathBuf> {
    let dir = match target.parent() {
        Some(d) => d,
        None => return Vec::new(),
    };
    let name = match target.file_name() {
        Some(n) => n.to_string_lossy().to_string(),
        None => return Vec::new(),
    };
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let file = entry.file_name().to_string_lossy().to_string();
            let is_partial = file.starts_with(&name)
                && (file.ends_with(".part")
                    || file.ends_with(".ytdl")
                    || file.ends_with(".temp")
                    || file.contains(".part-Frag"));
            if is_partial {
                out.push(entry.path());
            }
        }
    }
    out.sort();
    out
}

/// N-6: why a folder check failed — surfaced as the typed "Choose a
/// download folder" outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FolderProblem {
    Missing,
    NotADirectory,
    NotWritable,
}

impl FolderProblem {
    pub fn as_str(self) -> &'static str {
        match self {
            FolderProblem::Missing => "folder_missing",
            FolderProblem::NotADirectory => "folder_not_a_directory",
            FolderProblem::NotWritable => "folder_not_writable",
        }
    }
}

/// N-6: the save folder must exist and be writable (a probe file is
/// created and deleted). The probe name is process-unique so parallel
/// checks do not collide.
pub fn ensure_folder_writable(path: &std::path::Path) -> Result<(), FolderProblem> {
    let meta = std::fs::symlink_metadata(path).map_err(|_| FolderProblem::Missing)?;
    if !meta.is_dir() {
        return Err(FolderProblem::NotADirectory);
    }
    let probe = path.join(format!(
        ".winch-probe-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0)
    ));
    std::fs::File::create_new(&probe).map_err(|_| FolderProblem::NotWritable)?;
    std::fs::remove_file(&probe).map_err(|_| FolderProblem::NotWritable)?;
    Ok(())
}

/// N-7: the required free space for an estimated download size — 1.5×
/// with a possible conversion (transcode needs room for input + output),
/// 1.1× for a pure stream-copy/remux job. Unknown size → no requirement.
pub fn space_requirement(estimated_bytes: Option<u64>, converts: bool) -> Option<u64> {
    estimated_bytes.map(|b| {
        let (num, den) = if converts { (3u128, 2u128) } else { (11u128, 10u128) };
        ((b as u128 * num).div_ceil(den)).min(u64::MAX as u128) as u64
    })
}

/// N-7: free space at `path` in bytes; None when the platform query
/// fails (a failing space check is ignored, never blocks a job).
#[cfg(unix)]
pub fn free_bytes(path: &std::path::Path) -> Option<u64> {
    use std::os::unix::ffi::OsStrExt;
    let c = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut fs: libc::statvfs = unsafe { std::mem::zeroed() };
    // SAFETY: fs is a valid, zeroed statvfs owned here; the path
    // outlives the call
    let rc = unsafe { libc::statvfs(c.as_ptr(), &mut fs) };
    if rc != 0 {
        return None;
    }
    Some(fs.f_bavail as u64 * fs.f_frsize as u64)
}

/// N-7 on Windows: GetDiskFreeSpaceExW.
#[cfg(windows)]
pub fn free_bytes(path: &std::path::Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    let mut free: u64 = 0;
    // SAFETY: wide is NUL-terminated for the duration of the call
    let ok = unsafe {
        windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(
            wide.as_ptr(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut free,
        )
    };
    (ok != 0).then_some(free)
}

/// One decimal of GB (1024³ bytes — the downloader convention).
fn gb(bytes: u64) -> String {
    let g = bytes as f64 / (1024.0 * 1024.0 * 1024.0);
    format!("{g:.1} GB")
}

/// N-7: the human sentence for a shortfall — "Needs about 2.1 GB,
/// 1.4 GB free".
pub fn format_space(required_bytes: u64, free_bytes: u64) -> String {
    format!("Needs about {}, {} free", gb(required_bytes), gb(free_bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars<'a>(title: &'a str) -> TemplateVars<'a> {
        TemplateVars {
            title,
            channel: "C sharper",
            platform: "YouTube",
            quality: "1080p",
            year: "2024",
            date: "2024-06-01",
            index: "3",
            id: "abc123",
        }
    }

    // --- N-1: template validation and rendering ---------------------------

    #[test]
    fn validate_accepts_known_tokens_and_prose() {
        for t in [
            "{title}",
            "{title} [{quality}]",
            "{channel} - {title}",
            "{platform}/{year}/{date} {index} {id}",
            "no tokens at all",
            "stray } brace",
        ] {
            assert_eq!(validate_template(t), Ok(()), "template: {t}");
        }
    }

    #[test]
    fn unknown_token_errors_with_the_valid_list() {
        let err = validate_template("{artist} - {title}").unwrap_err();
        assert!(err.contains("{artist}"), "names the bad token: {err}");
        for token in TOKENS {
            assert!(err.contains(token), "lists {token}: {err}");
        }
        // unterminated `{` is the same error class
        assert!(validate_template("{title").is_err());
    }

    #[test]
    fn render_fills_every_token() {
        assert_eq!(render("{title}", &vars("Song")), "Song");
        assert_eq!(
            render("{channel} - {title} [{quality}]", &vars("Song")),
            "C sharper - Song [1080p]"
        );
        assert_eq!(
            render("{platform}/{year}/{date}/{index} {id}", &vars("S")),
            "YouTube/2024/2024-06-01/3 abc123"
        );
    }

    #[test]
    fn render_of_unvalidated_template_leaves_unknown_tokens() {
        // validate_template is the gate; render itself is forgiving
        assert_eq!(render("{artist}", &vars("S")), "{artist}");
    }

    // --- N-3: the sanitizer -------------------------------------------------

    #[test]
    fn forbidden_and_control_characters_are_replaced() {
        assert_eq!(sanitize("a<b>c:d\"e/f\\g|h?i*j"), "a_b_c_d_e_f_g_h_i_j");
        assert_eq!(sanitize("new\u{7}line\ttab"), "new_line_tab");
    }

    #[test]
    fn reserved_device_names_are_suffixed() {
        for reserved in ["CON", "prn", "aux", "nul", "COM1", "lpt9"] {
            let out = sanitize(reserved);
            assert_ne!(out, reserved.to_uppercase(), "{reserved} must be suffixed");
            assert!(out.ends_with('_'), "{reserved} → {out}");
            // reserved even with an extension
            assert!(sanitize("CON.mp3").starts_with("CON_"));
        }
    }

    #[test]
    fn no_trailing_dot_or_space_and_emoji_survive() {
        assert_eq!(sanitize("name."), "name");
        assert_eq!(sanitize("name "), "name");
        assert_eq!(sanitize("name. ."), "name");
        // N-3 positive: Unicode and emoji are kept
        assert_eq!(sanitize("Музыка 🎵 трек"), "Музыка 🎵 трек");
    }

    #[test]
    fn stem_is_capped_at_200_chars_on_a_char_boundary() {
        let long = "Ж".repeat(250);
        let out = sanitize(&format!("{long}.mp3"));
        let stem = out.trim_end_matches(".mp3");
        assert_eq!(stem.chars().count(), 200);
        assert_eq!(out, format!("{}.mp3", "Ж".repeat(200)));
        // a 4-byte emoji cut at the boundary keeps the file valid UTF-8
        let emoji = "🎵".repeat(120);
        let out = sanitize(&emoji);
        assert!(std::str::from_utf8(out.as_bytes()).is_ok());
        assert!(out.chars().count() <= 200);
    }

    #[test]
    fn empty_sanitize_falls_back() {
        assert_eq!(sanitize(""), "download");
        assert_eq!(sanitize("///"), "___");
        assert_eq!(sanitize("."), "download");
    }

    // --- N-2: subfolders ----------------------------------------------------

    #[test]
    fn platform_subfolders_use_display_names_and_other() {
        assert_eq!(subfolder(Platform::Youtube), "YouTube");
        assert_eq!(subfolder(Platform::Instagram), "Instagram");
        assert_eq!(subfolder(Platform::Vk), "VK");
        assert_eq!(subfolder(Platform::Rutube), "Rutube");
        assert_eq!(subfolder(Platform::Other), "Other");
    }

    // --- N-4: collisions ----------------------------------------------------

    #[test]
    fn collision_gets_the_next_free_number() {
        let dir = std::env::temp_dir().join(format!("winch_names_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let base = format!("coll_{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().subsec_nanos());
        let first = free_target(&dir, &base, "mp3");
        std::fs::write(&first, b"x").unwrap();
        let second = free_target(&dir, &base, "mp3");
        assert_eq!(second, dir.join(format!("{base} (1).mp3")));
        std::fs::write(&second, b"x").unwrap();
        let third = free_target(&dir, &base, "mp3");
        assert_eq!(third, dir.join(format!("{base} (2).mp3")));
        // never overwrite, never skip: the first target is untouched
        assert_eq!(std::fs::read(&first).unwrap(), b"x");
        // fresh name → no suffix
        assert_eq!(free_target(&dir, "totally_fresh", "mp3"), dir.join("totally_fresh.mp3"));
        std::fs::remove_dir_all(&dir).ok();
    }

    // --- N-5: partial siblings ----------------------------------------------

    #[test]
    fn partial_siblings_lists_part_fragments_ytdl_temp() {
        let dir = std::env::temp_dir().join(format!("winch_part_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let target = dir.join("song.mp3");
        for name in [
            "song.mp3.part",
            "song.mp3.part-Frag3",
            "song.mp3.ytdl",
            "song.mp3.temp",
            "other.mp3.part",
            "song.mp3",
        ] {
            std::fs::write(dir.join(name), b"x").unwrap();
        }
        let found = partial_siblings(&target);
        let names: Vec<String> = found
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().to_string())
            .collect();
        assert_eq!(names, vec![
            "song.mp3.part",
            "song.mp3.part-Frag3",
            "song.mp3.temp",
            "song.mp3.ytdl",
        ]);
        // missing dir → empty, no error
        assert!(partial_siblings(&std::env::temp_dir().join("nope/no-file.mp3")).is_empty());
        std::fs::remove_dir_all(&dir).ok();
    }

    // --- N-6: folder probe ----------------------------------------------------

    #[test]
    fn folder_probe_passes_on_a_writable_dir() {
        let dir = std::env::temp_dir();
        assert_eq!(ensure_folder_writable(&dir), Ok(()));
        assert_eq!(ensure_folder_writable(&std::env::temp_dir().join("surely-missing-xyz")), Err(FolderProblem::Missing));
        // a file is not a directory
        let f = dir.join(format!("winch_file_probe_{}", std::process::id()));
        std::fs::write(&f, b"x").unwrap();
        assert_eq!(ensure_folder_writable(&f), Err(FolderProblem::NotADirectory));
        std::fs::remove_file(&f).ok();
    }

    // --- N-7: space -----------------------------------------------------------

    #[test]
    fn space_requirement_multiplies_by_the_conversion_factor() {
        // 1.5× with conversion, rounded up
        assert_eq!(space_requirement(Some(2_000_000_000), true), Some(3_000_000_000));
        assert_eq!(space_requirement(Some(1_000_000_001), true), Some(1_500_000_002));
        // 1.1× without
        assert_eq!(space_requirement(Some(2_000_000_000), false), Some(2_200_000_000));
        // unknown size → no requirement
        assert_eq!(space_requirement(None, true), None);
    }

    #[test]
    fn space_message_names_both_numbers() {
        let msg = format_space(2_252_548_096, 1_503_198_730);
        assert_eq!(msg, "Needs about 2.1 GB, 1.4 GB free");
    }

    #[test]
    fn free_bytes_works_or_yields_none() {
        // the temp dir always exists; the result may be None on an
        // exotic filesystem, but must not panic
        let _ = free_bytes(&std::env::temp_dir());
        // a missing path is not an error either
        let _ = free_bytes(&std::env::temp_dir().join("surely-missing-xyz"));
    }
}
