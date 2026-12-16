//! yt-dlp engine plumbing: arg building, `--newline` progress parsing, and
//! subprocess running. Pure pieces are unit-tested; the runner is exercised
//! against a fixture script, not a real yt-dlp.

use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::Command;

/// Windows: start a child process without giving it a console window. A GUI
/// app spawns yt-dlp (and its ffmpeg/ffprobe children) from a windowless
/// process; without CREATE_NO_WINDOW every console child flashes an empty
/// black window (issue #44). Applied to every process we spawn.
pub(crate) fn hide_console_window(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    {
        let _ = cmd;
    }
}

pub static STDERR_TAIL_LIMIT: usize = 4000;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DownloadMode {
    Audio,
    Video,
}

#[derive(Debug)]
pub struct EngineResult {
    pub ok: bool,
    pub stderr_tail: String,
}

/// Run the engine process: stream stdout AND stderr line-by-line into
/// `on_line` while it runs (slow retries must be visible, not silent),
/// capture the stderr tail, and report the exit status.
// convenience wrapper without child tracking; the app uses run_engine_tracked,
// tests use this one
#[allow(dead_code)]
pub fn run_engine<F>(cmd: &mut Command, on_line: &mut F) -> std::io::Result<EngineResult>
where
    F: FnMut(&str) + Send,
{
    let slot = std::sync::Mutex::new(None);
    run_engine_tracked(cmd, on_line, &slot)
}

/// Like [`run_engine`], but registers the spawned child in `child_slot` so
/// the app can kill it on exit instead of orphaning it; the slot is cleared
/// once the child has been reaped.
pub fn run_engine_tracked<F>(
    cmd: &mut Command,
    on_line: &mut F,
    child_slot: &std::sync::Mutex<Option<std::process::Child>>,
) -> std::io::Result<EngineResult>
where
    F: FnMut(&str) + Send,
{
    use std::process::Stdio;
    // freshly-written scripts can transiently refuse exec with ETXTBSY
    // (write-exclusion lingers a beat after fs::write returns); retry for a
    // bounded window rather than spinning forever if the file stays busy
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    hide_console_window(cmd);
    let mut child = loop {
        match cmd.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn() {
            Ok(child) => break child,
            Err(e)
                if e.kind() == std::io::ErrorKind::ExecutableFileBusy
                    && std::time::Instant::now() < deadline =>
            {
                std::thread::sleep(std::time::Duration::from_millis(5));
                continue;
            }
            Err(e) => return Err(e),
        }
    };

    let stdout = child.stdout.take().unwrap();
    let stderr = child.stderr.take().unwrap();
    *child_slot.lock().unwrap_or_else(|e| e.into_inner()) = Some(child);

    // stderr reader and stdout reader both call the same parser; the lock is
    // held only for the callback, which is cheap (parse + emit)
    let shared = std::sync::Mutex::new(on_line);

    let (status, stderr_tail) = std::thread::scope(|scope| -> std::io::Result<_> {
        let stderr_handle = scope.spawn(|| {
            let mut tail = String::new();
            let mut reader = BufReader::new(stderr);
            let mut buf = Vec::new();
            loop {
                buf.clear();
                match reader.read_until(b'\n', &mut buf) {
                    Ok(0) => break,
                    Ok(_) => {}
                    Err(_) => break,
                }
                while matches!(buf.last(), Some(b'\n' | b'\r')) {
                    buf.pop();
                }
                // Decode lossily instead of `.lines()`: one malformed byte
                // used to end the iterator and silence every later line.
                let line = String::from_utf8_lossy(&buf);
                if let Ok(mut cb) = shared.lock() {
                    cb(&line);
                }
                tail.push_str(&line);
                tail.push('\n');
                let excess = tail.len().saturating_sub(STDERR_TAIL_LIMIT);
                if excess > 0 {
                    // trim on a char boundary; a byte cut mid-glyph panics
                    let mut excess = excess;
                    while excess < tail.len() && !tail.is_char_boundary(excess) {
                        excess += 1;
                    }
                    tail = tail[excess..].to_string();
                }
            }
            tail
        });

        let mut reader = BufReader::new(stdout);
        let mut buf = Vec::new();
        loop {
            buf.clear();
            match reader.read_until(b'\n', &mut buf) {
                Ok(0) => break,
                Ok(_) => {}
                Err(_) => break,
            }
            while matches!(buf.last(), Some(b'\n' | b'\r')) {
                buf.pop();
            }
            let line = String::from_utf8_lossy(&buf);
            if let Ok(mut cb) = shared.lock() {
                cb(&line);
            }
        }
        let status = {
            let mut guard = child_slot.lock().unwrap_or_else(|e| e.into_inner());
            match guard.as_mut() {
                Some(child) => child.wait()?,
                None => {
                    return Err(std::io::Error::other("child slot emptied during run"));
                }
            }
        };
        *child_slot.lock().unwrap_or_else(|e| e.into_inner()) = None;
        let tail = stderr_handle.join().unwrap_or_default();
        Ok((status, tail))
    })?;

    Ok(EngineResult {
        ok: status.success(),
        stderr_tail,
    })
}

#[derive(Debug, Clone)]
pub struct EngineConfig {
    pub engine_path: PathBuf,
    /// Directory holding the engine's siblings (ffmpeg, ffprobe, deno) when it
    /// came bundled; None when using fallback PATH engines.
    pub engine_dir: Option<String>,
    pub save_path: Option<String>,
    pub cookie_file: Option<String>,
    /// "none" | "browser" | "file"; None behaves as "none" (no cookie flags).
    /// Since PR 4 this carries the A-2-RESOLVED per-platform source.
    pub cookie_mode: Option<String>,
    /// X-1/X-3: the effective proxy address (platform override, else
    /// global); None = direct.
    pub proxy: Option<String>,
    /// P-7: the per-platform `--impersonate` choice from the profile
    /// table (false = omit the flag; verification may turn it off per
    /// platform).
    pub impersonate: bool,
    /// PR 5: the preset-derived argv block (selector/sort/merge/
    /// extract/embed). Non-empty replaces the DownloadMode flags so a
    /// preset fully owns the format selection (F-1…F-6).
    pub format_args: Vec<String>,
    /// The `-o` value for a preset job (folder rides on save_path via
    /// -P); None keeps the engine's default naming.
    pub output_template: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Progress {
    pub pct: f64,
    pub speed: Option<String>,
    pub eta: Option<String>,
}

/// Pull `pct`, `speed`, `eta` out of one yt-dlp `--newline` stdout line.
pub fn parse_progress_line(line: &str) -> Option<Progress> {
    let marker = line.find("[download]")?;
    let rest = &line[marker + "[download]".len()..];

    // e.g. "  45.2% of  10.34MiB at  5.60MiB/s ETA 00:02"
    let pct_pos = rest.find('%')?;
    let before = &rest[..pct_pos];
    let num_start = before
        .rfind(|c: char| c.is_ascii_digit() || c == '.')
        .map(|i| {
            let mut start = i;
            while start > 0
                && (before.as_bytes()[start - 1].is_ascii_digit()
                    || before.as_bytes()[start - 1] == b'.')
            {
                start -= 1;
            }
            start
        })?;
    let pct: f64 = rest[num_start..].split('%').next()?.parse().ok()?;

    let speed = rest
        .split(" at ")
        .nth(1)
        .and_then(|s| s.split_whitespace().next().map(|s| s.to_string()));
    let eta = rest.split("ETA ").nth(1).map(|e| e.trim().to_string());

    Some(Progress {
        pct,
        speed: speed.filter(|s| s.ends_with("/s")),
        eta: eta.filter(|e| e.contains(':')),
    })
}

/// True when a failure classifies as a cookie/auth problem and cookies were
/// in play — the A-4 retry-once-without-cookies trigger. The old
/// YouTube-specific phrase list is superseded by `errors::classify`.
pub fn should_retry_without_cookies(
    used_cookies: bool,
    ok: bool,
    stderr_tail: &str,
    platform: crate::platform::Platform,
) -> bool {
    used_cookies
        && !ok
        && crate::errors::classify(stderr_tail, platform, crate::errors::Phase::Run).class
            == crate::errors::ErrorClass::AuthRequired
}

/// Peel `ERROR: …` down to the human-readable message (bot-check text etc).
pub fn parse_error_line(line: &str) -> Option<String> {
    let mut msg = line.strip_prefix("ERROR: ")?.trim().to_string();
    if msg.starts_with('[')
        && let (Some(close), Some(open)) = (msg.find(']'), msg.find('['))
        && close > open
    {
        msg = msg[close + 1..].trim_start().to_string();
    }
    // Leftover per-video segment, e.g. "xyz: Sign in to confirm ..."
    if let Some(colon) = msg.find(": ") {
        let tail = msg[colon + 2..].to_string();
        if tail.contains(':') {
            // looks like a URL/time, not an identifier prefix — keep msg
        } else if !msg[..colon].contains(' ') {
            msg = tail;
        }
    }
    if msg.is_empty() {
        None
    } else {
        Some(msg)
    }
}

/// A lone path-shaped line with no `[prefix]` and no narrative prefix is what
/// `--print after_move:filepath` emits — the final file on disk. The shape
/// check (absolute path, or a separator + extension) keeps prose like
/// "Deleting file cache directory /home/u/.cache" from stealing the slot.
pub fn parse_final_file(line: &str) -> Option<String> {
    let t = line.trim();
    const NON_PATH: [&str; 3] = ["ERROR:", "WARNING", "Deprecated"];
    if t.is_empty() || t.starts_with('[') || NON_PATH.iter().any(|p| t.starts_with(p)) {
        return None;
    }
    let p = std::path::Path::new(t);
    let path_shaped = p.is_absolute()
        || ((t.contains('/') || t.contains('\\')) && p.extension().is_some());
    path_shaped.then(|| t.to_string())
}

/// Build the full argv for one download, per PLAN.md locked flags.
pub fn build_args(config: &EngineConfig, url: &str, mode: DownloadMode) -> Vec<String> {
    let mut args = vec![
        "--newline".to_string(),
        "--progress".to_string(),
        "--print".to_string(),
        "after_move:filepath".to_string(),
    ];
    // P-7: `--impersonate chrome` is the per-platform profile decision,
    // not a constant
    if config.impersonate {
        args.extend(["--impersonate".to_string(), "chrome".to_string()]);
    }
    if let Some(dir) = &config.engine_dir {
        // bundled ffmpeg/ffprobe/deno live next to the engine; Tauri resource
        // dirs are not on the PATH yt-dlp would search
        args.extend(["--ffmpeg-location".to_string(), dir.clone()]);
    }
    if let Some(file) = &config.cookie_file {
        args.extend(["--cookies".to_string(), file.clone()]);
    } else if matches!(config.cookie_mode.as_deref(), Some("browser") | Some("chrome")) {
        // "browser" is the resolved per-platform choice ("chrome" kept for
        // hand-edited files); unset/"none"/"file" add nothing here — a
        // download never touches a browser cookie store unless configured
        args.extend(["--cookies-from-browser".to_string(), "chrome".to_string()]);
    }
    if let Some(addr) = &config.proxy {
        args.extend(["--proxy".to_string(), addr.clone()]);
    }
    if let Some(dir) = &config.save_path {
        args.extend(["-P".to_string(), dir.clone()]);
    }
    if config.format_args.is_empty() {
        match mode {
            DownloadMode::Audio => args.extend([
                "-x".to_string(),
                "--audio-format".to_string(),
                "mp3".to_string(),
            ]),
            DownloadMode::Video => args.extend(["-S".to_string(), "res:1080".to_string()]),
        }
    } else {
        // F-1…F-6: the preset's own format argv replaces the legacy flags
        args.extend(config.format_args.iter().cloned());
    }
    if let Some(template) = &config.output_template {
        args.extend(["-o".to_string(), template.clone()]);
    }
    args.push("--".to_string());
    args.push(url.to_string());
    args
}

#[cfg(test)]
mod final_file_tests {
    use super::*;

    fn config() -> EngineConfig {
        EngineConfig {
            engine_path: PathBuf::from("/fake/engine"),
            engine_dir: None,
            save_path: None,
            cookie_file: None,
            cookie_mode: None,
            proxy: None,
            impersonate: true,
            format_args: Vec::new(),
            output_template: None,
        }
    }

    #[test]
    fn args_ask_for_final_filepath() {
        let args = build_args(&config(), "u", DownloadMode::Audio);
        let i = args.iter().position(|a| a == "--print").unwrap();
        assert_eq!(args[i + 1], "after_move:filepath");
    }

    #[test]
    fn lone_path_line_is_final_file() {
        assert_eq!(
            parse_final_file("/media/music/song.mp3"),
            Some("/media/music/song.mp3".to_string())
        );
    }

    #[test]
    fn engine_lines_are_not_final_file() {
        assert_eq!(parse_final_file("[download] Destination: /a/b.mp4"), None);
        assert_eq!(parse_final_file(""), None);
        assert_eq!(parse_final_file("[youtube] abc: fetching"), None);
        assert_eq!(parse_final_file("ERROR: Sign in to confirm"), None);
        assert_eq!(
            parse_final_file("WARNING: [youtube] Read timed out, retrying"),
            None
        );
    }

    #[test]
    fn narrative_lines_are_not_final_file() {
        // prose without a path shape must not overwrite the real result
        assert_eq!(parse_final_file("Finishing beta"), None);
        assert_eq!(parse_final_file("song.mp3"), None);
        assert_eq!(
            parse_final_file("Deleting file cache directory /home/u/.cache/yt-dlp"),
            None
        );
    }

    #[test]
    fn relative_path_with_extension_is_final_file() {
        assert_eq!(
            parse_final_file("out/song.mp3"),
            Some("out/song.mp3".to_string())
        );
    }
}

#[cfg(test)]
mod parse_tests {
    use super::*;

    #[test]
    fn parses_percent_speed_and_eta() {
        let p =
            parse_progress_line("[download]  45.2% of  10.34MiB at  5.60MiB/s ETA 00:02").unwrap();
        assert_eq!(p.pct, 45.2);
        assert_eq!(p.speed.as_deref(), Some("5.60MiB/s"));
        assert_eq!(p.eta.as_deref(), Some("00:02"));
    }

    #[test]
    fn parses_final_line_without_speed_or_eta() {
        let p = parse_progress_line("[download] 100% of   10.34MiB in 00:03").unwrap();
        assert_eq!(p.pct, 100.0);
        assert!(p.speed.is_none());
        assert!(p.eta.is_none());
    }

    #[test]
    fn ignores_unrelated_lines() {
        assert!(parse_progress_line("[download] Destination: out.mp4").is_none());
        assert!(parse_progress_line("ERROR: something broke").is_none());
        assert!(parse_progress_line("").is_none());
    }

    #[test]
    fn extracts_error_message() {
        let msg = parse_error_line("ERROR: [youtube] xyz: Sign in to confirm you're not a bot");
        assert_eq!(msg, Some("Sign in to confirm you're not a bot".to_string()));
        assert!(parse_error_line("[download] normal line").is_none());
    }
}

// the runner is exercised through POSIX shell fixture scripts, so these
// tests are Unix-only; Windows and macOS builds verify the real engine in CI
#[cfg(all(test, unix))]
mod runner_tests {
    use super::*;

    fn fixture_script(body: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        static COUNTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let dir = std::env::temp_dir();
        let script = dir.join(format!(
            "winch_engine_fixture_{}_{}_{}",
            COUNTER.fetch_add(1, std::sync::atomic::Ordering::SeqCst),
            body.len(),
            std::process::id()
        ));
        std::fs::write(&script, format!("#!/bin/sh\n{body}\n")).unwrap();
        let mut perms = std::fs::metadata(&script).unwrap().permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(&script, perms).unwrap();
        script
    }

    #[test]
    fn collects_lines_and_success() {
        let script = fixture_script(
            "printf '[download]  1.0%% of 1MB\\n[download] 100%% of 1MB\\n'; echo err >&2",
        );
        let mut lines = Vec::new();
        let result = run_engine(&mut Command::new(&script), &mut |line| {
            lines.push(line.to_string())
        })
        .unwrap();
        assert_eq!(lines.len(), 3); // 2 stdout + stderr fed to callback too
        // stdout/stderr interleave freely now (live streaming); only the
        // relative order within one stream is guaranteed
        let download_lines: Vec<&String> =
            lines.iter().filter(|l| l.starts_with("[download]")).collect();
        assert_eq!(download_lines.len(), 2);
        assert!(download_lines[0].contains("1.0%"));
        assert!(download_lines[1].contains("100%"));
        assert!(lines.iter().any(|l| l == "err"));
        assert!(result.ok);
        assert!(result.stderr_tail.contains("err"));
    }

    #[test]
    fn failure_status_and_stderr_captured() {
        let script = fixture_script("printf 'partial'; echo 'ERROR: bot' >&2; exit 1");
        let mut got = Vec::new();
        let result = run_engine(&mut Command::new(&script), &mut |line| {
            got.push(line.to_string())
        })
        .unwrap();
        assert!(!result.ok);
        assert!(got.contains(&"partial".to_string()));
        assert!(got.iter().any(|l| l.contains("ERROR: bot")));
        assert!(result.stderr_tail.contains("ERROR: bot"));
    }

    #[test]
    fn spawn_failure_is_reported() {
        let result = run_engine(&mut Command::new("/nonexistent/yt-dlp"), &mut |_| {});
        assert!(result.is_err());
    }

    #[test]
    fn stderr_lines_reach_the_line_callback() {
        // yt-dlp puts ERROR: text on stderr; the parser must see it
        let script = fixture_script("echo 'ERROR: Sign in to confirm' >&2");
        let mut lines = Vec::new();
        let result = run_engine(&mut Command::new(&script), &mut |line| {
            lines.push(line.to_string())
        })
        .unwrap();
        assert!(result.ok);
        assert!(
            lines.iter().any(|l| l.contains("Sign in to confirm")),
            "stderr lines must reach the callback, got {:?}",
            lines
        );
    }

    #[test]
    fn stderr_streams_live_before_child_exits() {
        // a warning emitted mid-run must surface before the final stdout line,
        // otherwise the UI sits silent during slow YouTube retries
        let script = fixture_script(
            "echo 'WARNING: Read timed out, retrying' >&2; sleep 0.3; echo 'late-stdout'",
        );
        let mut lines = Vec::new();
        run_engine(&mut Command::new(&script), &mut |line| {
            lines.push(line.to_string())
        })
        .unwrap();
        let warn = lines
            .iter()
            .position(|l| l.contains("Read timed out"))
            .unwrap();
        let late = lines.iter().position(|l| l == "late-stdout").unwrap();
        assert!(warn < late, "stderr must stream live, got {:?}", lines);
    }

    #[test]
    fn multibyte_stderr_tail_does_not_panic() {
        // Cyrillic (2-byte chars) crossing the tail limit must not slice a
        // UTF-8 boundary when trimming
        let script = fixture_script("\ni=0; while [ $i -lt 4000 ]; do printf '\u{e6fc}\u{0935}'; i=$((i+1)); done >&2; echo done >&2; echo handled >&2");
        let result = run_engine(&mut Command::new(&script), &mut |_| {});
        assert!(result.is_ok() && result.unwrap().ok);
    }

    #[test]
    fn non_utf8_lines_are_skipped_without_losing_later_lines() {
        // engine output can carry malformed bytes (broken locale, truncated
        // multi-byte chunk); the stream must keep going and still report ok
        let script = fixture_script(
            "printf 'before\\n\\377\\376bad\\nafter\\n'; printf 'err-before\\n\\377bad\\nerr-after\\n' >&2",
        );
        let mut lines = Vec::new();
        let result = run_engine(&mut Command::new(&script), &mut |line| {
            lines.push(line.to_string())
        })
        .unwrap();
        assert!(result.ok);
        assert!(lines.iter().any(|l| l == "before"), "got {lines:?}");
        assert!(lines.iter().any(|l| l == "after"), "got {lines:?}");
        assert!(result.stderr_tail.contains("err-after"));
    }

    #[test]
    fn child_is_registered_then_cleared_after_reap() {
        // the exit-killer depends on the slot: populated while running,
        // empty again once the child has been waited on
        let script = fixture_script("echo hi");
        let slot = std::sync::Mutex::new(None);
        let slot_ref = &slot;
        let mut saw_child = false;
        let result = run_engine_tracked(&mut Command::new(&script), &mut |_| {
            // the line callback only runs while the child is alive
            saw_child = slot_ref.lock().unwrap().is_some();
        }, &slot)
        .unwrap();
        assert!(result.ok);
        assert!(saw_child, "child must be registered in the slot while running");
        assert!(
            slot.lock().unwrap().is_none(),
            "slot must be cleared after the child is reaped"
        );
    }
}

#[cfg(test)]
mod retry_tests {
    use super::*;

    #[test]
    fn cookie_shaped_failure_with_cookies_retries_once() {
        assert!(should_retry_without_cookies(
            true,
            false,
            "ERROR: could not copy chrome cookie database: database is locked",
            crate::platform::Platform::Youtube,
        ));
        assert!(should_retry_without_cookies(
            true,
            false,
            "ERROR: [youtube] abc: Sign in to confirm you're not a bot",
            crate::platform::Platform::Youtube,
        ));
    }

    #[test]
    fn no_retry_when_already_succeeded() {
        assert!(!should_retry_without_cookies(
            true,
            true,
            "",
            crate::platform::Platform::Youtube,
        ));
    }

    #[test]
    fn no_retry_on_unrelated_failure() {
        assert!(!should_retry_without_cookies(
            true,
            false,
            "ERROR: Video unavailable",
            crate::platform::Platform::Youtube,
        ));
    }

    #[test]
    fn no_retry_when_no_cookies_were_used() {
        assert!(!should_retry_without_cookies(
            false,
            false,
            "ERROR: [instagram] abc: login required",
            crate::platform::Platform::Instagram,
        ));
    }
}

#[cfg(test)]
mod args_tests {
    use super::*;

    fn config(save: Option<&str>, cookie: Option<&str>) -> EngineConfig {
        EngineConfig {
            engine_path: PathBuf::from("/fake/engine"),
            engine_dir: None,
            save_path: save.map(|s| s.to_string()),
            cookie_file: cookie.map(|s| s.to_string()),
            cookie_mode: None,
            proxy: None,
            impersonate: true,
            format_args: Vec::new(),
            output_template: None,
        }
    }

    fn config_with_mode(mode: Option<&str>, cookie: Option<&str>) -> EngineConfig {
        EngineConfig {
            engine_path: PathBuf::from("/fake/engine"),
            engine_dir: None,
            save_path: None,
            cookie_file: cookie.map(|s| s.to_string()),
            cookie_mode: mode.map(|s| s.to_string()),
            proxy: None,
            impersonate: true,
            format_args: Vec::new(),
            output_template: None,
        }
    }

    #[test]
    fn video_download_flags() {
        let args = build_args(
            &config(None, None),
            "https://youtu.be/x",
            DownloadMode::Video,
        );
        assert!(args.contains(&"--newline".to_string()));
        assert!(args.contains(&"--progress".to_string()));
        assert!(args.contains(&"--impersonate".to_string()));
        assert!(args.contains(&"chrome".to_string()));
        assert!(args.contains(&"-S".to_string()));
        assert!(args.contains(&"res:1080".to_string()));
        // URL terminated with `--` so dash-leading input can't be options
        let url_pos = args.iter().position(|a| a.starts_with("https://")).unwrap();
        assert_eq!(args[url_pos - 1], "--");
        assert!(args.last().unwrap().starts_with("https://youtu.be"));
        assert!(!args.contains(&"-x".to_string()));
    }

    #[test]
    fn impersonate_off_omits_the_flag() {
        let cfg = EngineConfig {
            engine_path: PathBuf::from("/fake/engine"),
            engine_dir: None,
            save_path: None,
            cookie_file: None,
            cookie_mode: None,
            proxy: None,
            impersonate: false,
            format_args: Vec::new(),
            output_template: None,
        };
        let args = build_args(&cfg, "u", DownloadMode::Video);
        assert!(!args.contains(&"--impersonate".to_string()));
    }

    #[test]
    fn preset_format_args_replace_mode_flags() {
        let cfg = EngineConfig {
            engine_path: PathBuf::from("/fake/engine"),
            engine_dir: None,
            save_path: None,
            cookie_file: None,
            cookie_mode: None,
            proxy: None,
            impersonate: true,
            format_args: vec![
                "-f".into(),
                "bv*+ba/b".into(),
                "--merge-output-format".into(),
                "mp4".into(),
            ],
            output_template: None,
        };
        let args = build_args(&cfg, "u", DownloadMode::Video);
        assert!(args.contains(&"-f".to_string()));
        assert!(args.contains(&"--merge-output-format".to_string()));
        // the legacy mode flags are gone when a preset owns the format
        assert!(!args.contains(&"-S".to_string()));
        assert!(!args.contains(&"-x".to_string()));
    }

    #[test]
    fn output_template_sets_the_o_flag() {
        let cfg = EngineConfig {
            engine_path: PathBuf::from("/fake/engine"),
            engine_dir: None,
            save_path: Some("/media/music".into()),
            cookie_file: None,
            cookie_mode: None,
            proxy: None,
            impersonate: true,
            format_args: Vec::new(),
            output_template: Some("/media/music/YouTube/song.%(ext)s".into()),
        };
        let args = build_args(&cfg, "u", DownloadMode::Audio);
        let i = args.iter().position(|a| a == "-o").unwrap();
        assert_eq!(args[i + 1], "/media/music/YouTube/song.%(ext)s");
        // -P keeps the base folder for yt-dlp's relative subpaths
        let p = args.iter().position(|a| a == "-P").unwrap();
        assert_eq!(args[p + 1], "/media/music");
    }

    #[test]
    fn engine_dir_wires_ffmpeg_location() {
        let cfg = EngineConfig {
            engine_path: PathBuf::from("/bundle/engine/yt-dlp"),
            engine_dir: Some("/bundle/engine".into()),
            save_path: None,
            cookie_file: None,
            cookie_mode: None,
            proxy: None,
            impersonate: true,
            format_args: Vec::new(),
            output_template: None,
        };
        let args = build_args(&cfg, "u", DownloadMode::Video);
        let i = args.iter().position(|a| a == "--ffmpeg-location").unwrap();
        assert_eq!(args[i + 1], "/bundle/engine");
    }

    #[test]
    fn engine_dir_absent_omits_ffmpeg_location() {
        let cfg = EngineConfig {
            engine_path: PathBuf::from("yt-dlp"),
            engine_dir: None,
            save_path: None,
            cookie_file: None,
            cookie_mode: None,
            proxy: None,
            impersonate: true,
            format_args: Vec::new(),
            output_template: None,
        };
        let args = build_args(&cfg, "u", DownloadMode::Video);
        assert!(!args.contains(&"--ffmpeg-location".to_string()));
    }

    #[test]
    fn cookie_mode_none_adds_no_cookie_flags() {
        let args = build_args(
            &config_with_mode(Some("none"), None),
            "u",
            DownloadMode::Audio,
        );
        assert!(!args.contains(&"--cookies".to_string()));
        assert!(!args.contains(&"--cookies-from-browser".to_string()));
    }

    #[test]
    fn cookie_mode_chrome_uses_browser_flag() {
        let args = build_args(
            &config_with_mode(Some("chrome"), None),
            "u",
            DownloadMode::Audio,
        );
        let i = args
            .iter()
            .position(|a| a == "--cookies-from-browser")
            .unwrap();
        assert_eq!(args[i + 1], "chrome");
    }

    #[test]
    fn cookie_mode_unset_adds_no_cookie_flags() {
        let args = build_args(&config_with_mode(None, None), "u", DownloadMode::Audio);
        assert!(!args.contains(&"--cookies".to_string()));
        assert!(!args.contains(&"--cookies-from-browser".to_string()));
    }

    #[test]
    fn cookie_file_wins_over_mode() {
        let args = build_args(
            &config_with_mode(Some("chrome"), Some("/tmp/cookies.txt")),
            "u",
            DownloadMode::Audio,
        );
        let i = args.iter().position(|a| a == "--cookies").unwrap();
        assert_eq!(args[i + 1], "/tmp/cookies.txt");
        assert!(!args.contains(&"--cookies-from-browser".to_string()));
    }

    #[test]
    fn mp3_extraction_flags() {
        let args = build_args(
            &config(None, None),
            "https://youtu.be/x",
            DownloadMode::Audio,
        );
        assert!(args.contains(&"-x".to_string()));
        assert!(args.contains(&"--audio-format".to_string()));
        let i = args.iter().position(|a| a == "--audio-format").unwrap();
        assert_eq!(args[i + 1], "mp3");
    }

    #[test]
    fn cookies_are_never_used_by_default() {
        // #52: a first download must not touch Chrome's cookie database —
        // no flag at all unless the resolved source explicitly says browser
        let args = build_args(&config(None, None), "u", DownloadMode::Video);
        assert!(!args.contains(&"--cookies".to_string()));
        assert!(!args.contains(&"--cookies-from-browser".to_string()));
    }

    #[test]
    fn cookie_file_overrides_browser_store() {
        let args = build_args(
            &config(None, Some("/c/cookies.txt")),
            "u",
            DownloadMode::Video,
        );
        let i = args.iter().position(|a| a == "--cookies").unwrap();
        assert_eq!(args[i + 1], "/c/cookies.txt");
        assert!(!args.contains(&"--cookies-from-browser".to_string()));
    }

    #[test]
    fn save_path_sets_output_dir() {
        let args = build_args(
            &config(Some("/media/music"), None),
            "u",
            DownloadMode::Audio,
        );
        let i = args.iter().position(|a| a == "-P").unwrap();
        assert_eq!(args[i + 1], "/media/music");
    }

    // --- X-1/X-3: the proxy reaches the argv ---------------------------------

    #[test]
    fn proxy_address_is_passed_through() {
        let mut cfg = config(None, None);
        cfg.proxy = Some("socks5h://127.0.0.1:10808".into());
        let args = build_args(&cfg, "u", DownloadMode::Video);
        let i = args.iter().position(|a| a == "--proxy").unwrap();
        assert_eq!(args[i + 1], "socks5h://127.0.0.1:10808");
    }

    #[test]
    fn no_proxy_when_unset() {
        let args = build_args(&config(None, None), "u", DownloadMode::Video);
        assert!(!args.contains(&"--proxy".to_string()));
    }

    // --- A-8: no username/password login ever reaches the command line -------

    #[test]
    fn no_username_or_password_flags_ever() {
        let variants = [
            config(None, None),
            config(None, Some("/c/cookies.txt")),
            config_with_mode(Some("browser"), None),
            config_with_mode(Some("none"), None),
            config_with_mode(Some("file"), Some("/c/cookies.txt")),
        ];
        for mut cfg in variants {
            cfg.proxy = Some("socks5://user:secret@host:1080".into());
            let args = build_args(&cfg, "u", DownloadMode::Video);
            for arg in &args {
                assert!(!arg.starts_with("--username"), "arg: {arg}");
                assert!(!arg.starts_with("--password"), "arg: {arg}");
                assert!(!arg.starts_with("-u"), "arg: {arg}");
                assert!(!arg.starts_with("-p"), "arg: {arg}");
            }
        }
    }

    // resolved-mode smoke: browser flag for "browser", nothing for "none"
    #[test]
    fn resolved_modes_keep_the_cookie_flags() {
        let args = build_args(&config_with_mode(Some("browser"), None), "u", DownloadMode::Audio);
        assert!(args.contains(&"--cookies-from-browser".to_string()));
        let args = build_args(&config_with_mode(Some("none"), None), "u", DownloadMode::Audio);
        assert!(!args.contains(&"--cookies".to_string()));
        assert!(!args.contains(&"--cookies-from-browser".to_string()));
    }
}
