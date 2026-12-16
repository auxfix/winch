//! Per-platform authorization (A-1…A-11): which cookie source a platform
//! uses, resolved through the pure A-2 chain, plus cookies.txt validation
//! (A-5), the non-blocking warnings (A-6), the storage rule (A-7) and the
//! login-expected warning hook (A-11) that PR 6's preview and PR 7's queue
//! will call.
//!
//! Pure pieces are unit-tested; the only I/O is reading the picked cookie
//! file (validation) — no network probing anywhere.

use crate::platform::{self, Platform};
use crate::settings::{AuthSettings, CookieSource};

/// Stored `mode` values of a [`CookieSource`]: `default` (first-class
/// platforms: fall back to the Other-sites profile), `browser` (Chrome —
/// the browser the existing argv builder handles reliably on every OS),
/// `file` (a cookies.txt path), `none`.
pub const MODES: [&str; 4] = ["default", "browser", "file", "none"];

/// The outcome of the A-2 resolution chain for one download.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolvedAuth {
    Browser,
    File(String),
    None,
}

/// A-2: the platform's own source; if that says `default`, the Other-sites
/// profile; otherwise none. On the Other profile itself `default` has
/// nothing to fall back to and behaves as `none`.
pub fn resolve(platform: Platform, auth: &AuthSettings) -> ResolvedAuth {
    let mut source = source_of(platform, auth);
    if platform != Platform::Other && source.mode == "default" {
        source = &auth.other;
    }
    match source.mode.as_str() {
        "browser" => ResolvedAuth::Browser,
        "file" => match source.path.as_deref() {
            Some(p) if !p.trim().is_empty() => ResolvedAuth::File(p.to_string()),
            _ => ResolvedAuth::None,
        },
        _ => ResolvedAuth::None,
    }
}

fn source_of(platform: Platform, auth: &AuthSettings) -> &CookieSource {
    match platform {
        Platform::Youtube => &auth.youtube,
        Platform::Instagram => &auth.instagram,
        Platform::Vk => &auth.vk,
        Platform::Rutube => &auth.rutube,
        Platform::Other => &auth.other,
    }
}

// --- A-5: cookies.txt validation -------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileProblem {
    Missing,
    NotReadable,
    Empty,
    NotNetscape,
}

impl FileProblem {
    /// Stable wire form; the prose lives in `src/strings.ts`.
    pub fn as_str(self) -> &'static str {
        match self {
            FileProblem::Missing => "file_missing",
            FileProblem::NotReadable => "file_not_readable",
            FileProblem::Empty => "file_empty",
            FileProblem::NotNetscape => "file_not_netscape",
        }
    }
}

/// Validate a cookies.txt when it is picked and again when a job starts
/// (A-5): exists, readable, non-empty, Netscape format.
pub fn validate_file(path: &str) -> Result<(), FileProblem> {
    let bytes = std::fs::read(path).map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => FileProblem::Missing,
        _ => FileProblem::NotReadable,
    })?;
    validate_bytes(&bytes)
}

/// The pure core of [`validate_file`]: the first non-comment,
/// non-blank line must have at least seven tab-separated fields.
pub fn validate_bytes(bytes: &[u8]) -> Result<(), FileProblem> {
    if bytes.is_empty() {
        return Err(FileProblem::Empty);
    }
    let text = String::from_utf8_lossy(bytes);
    let first = text
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with('#'));
    match first {
        None => Err(FileProblem::Empty), // only comments inside
        Some(line) => {
            if line.split('\t').count() >= 7 {
                Ok(())
            } else {
                Err(FileProblem::NotNetscape)
            }
        }
    }
}

/// A well-formed Netscape line (used by the warning scan in tests too).
pub fn is_netscape_line(line: &str) -> bool {
    !line.trim().is_empty()
        && !line.trim_start().starts_with('#')
        && line.split('\t').count() >= 7
}

// --- A-6: non-blocking warnings ---------------------------------------------

/// Warning keys; the sentences live in `src/strings.ts`.
pub const WARN_WRONG_FILE: &str = "wrong_file";
pub const WARN_EXPIRED: &str = "expired";

/// "This looks like the wrong file": the file carries no cookie for any of
/// the platform's cookie domains. Netscape line: domain is field 1. The
/// generic profile has no domains, so it never warns.
pub fn wrong_file_warning(bytes: &[u8], platform: Platform) -> bool {
    let domains = platform::profile(platform).cookie_domains;
    if domains.is_empty() {
        return false;
    }
    let text = String::from_utf8_lossy(bytes);
    let has_domain = text.lines().any(|line| {
        is_netscape_line(line)
            && domains.iter().any(|d| {
                let field = line.split('\t').next().unwrap_or("").trim();
                let field = field.strip_prefix('.').unwrap_or(field);
                field == *d || field.ends_with(&format!(".{d}"))
            })
    });
    !has_domain
}

/// "Cookies may have expired — export again": file older than 30 days.
pub fn age_warning(age_days: u64) -> Option<&'static str> {
    (age_days > 30).then_some(WARN_EXPIRED)
}

/// File age in whole days from its mtime; `None` when stat fails (a missing
/// file is an A-5 refusal, not a warning).
pub fn file_age_days(path: &str) -> Option<u64> {
    let meta = std::fs::metadata(path).ok()?;
    let age = meta
        .modified()
        .ok()?
        .elapsed()
        .ok()?
        .as_secs();
    Some(age / 86_400)
}

// --- A-11: the proactive login-expected warning ------------------------------

/// `login_expected && no source configured → warning`. The preview (PR 6)
/// and the queue (PR 7) call this before starting work on a platform; the
/// sentence is composed in the frontend from the returned key. Wired by
/// those PRs — unit-tested now (A-11).
#[allow(dead_code)]
pub fn login_warning(platform: Platform, auth: &AuthSettings) -> Option<&'static str> {
    (platform::profile(platform).login_expected && resolve(platform, auth) == ResolvedAuth::None)
        .then_some("login_expected")
}

// --- A-9: the locally-computed status chip ------------------------------------

/// Chip keys the frontend maps to its four chip texts (plus the
/// login-expected warning chip); `reason`/`warnings` carry the reason/warning
/// keys. Computed from settings + file reads only — never a network probe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlatformStatus {
    pub chip: &'static str,
    pub resolved: &'static str,
    pub reason: Option<&'static str>,
    pub warnings: Vec<&'static str>,
}

pub fn status(platform: Platform, auth: &AuthSettings) -> PlatformStatus {
    match resolve(platform, auth) {
        ResolvedAuth::Browser => PlatformStatus {
            chip: "browser",
            resolved: "browser",
            reason: None,
            warnings: Vec::new(),
        },
        ResolvedAuth::File(path) => match validate_file(&path) {
            Ok(()) => {
                let mut warnings = Vec::new();
                if let Ok(bytes) = std::fs::read(&path)
                    && wrong_file_warning(&bytes, platform)
                {
                    warnings.push(WARN_WRONG_FILE);
                }
                if let Some(age) = file_age_days(&path)
                    && let Some(w) = age_warning(age)
                {
                    warnings.push(w);
                }
                PlatformStatus { chip: "file_ok", resolved: "file", reason: None, warnings }
            }
            Err(problem) => PlatformStatus {
                chip: "file_bad",
                resolved: "file",
                reason: Some(problem.as_str()),
                warnings: Vec::new(),
            },
        },
        ResolvedAuth::None => {
            if platform::profile(platform).login_expected {
                PlatformStatus {
                    chip: "login_expected",
                    resolved: "none",
                    reason: None,
                    warnings: Vec::new(),
                }
            } else {
                PlatformStatus {
                    chip: "no_login",
                    resolved: "none",
                    reason: None,
                    warnings: Vec::new(),
                }
            }
        }
    }
}

// --- A-7: storage rule --------------------------------------------------------
// the cookie-header scanner lives in `errors::looks_like_cookie_header`;
// the storage test below scans serialized settings and history with it.

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    fn auth() -> AuthSettings {
        Settings::default().auth
    }

    // --- A-1/A-2: resolution ------------------------------------------------

    #[test]
    fn defaults_resolve_to_none_everywhere() {
        // #52: first-class rows default → other profile; the other profile
        // defaults to none — no Chrome cookie store is touched unless the
        // user configures a browser source
        for p in [Platform::Youtube, Platform::Instagram, Platform::Vk, Platform::Rutube] {
            assert_eq!(resolve(p, &auth()), ResolvedAuth::None, "{p:?}");
        }
        assert_eq!(resolve(Platform::Other, &auth()), ResolvedAuth::None);
    }

    #[test]
    fn platform_source_wins_over_the_other_profile() {
        let mut a = auth();
        a.other.mode = "none".into();
        a.youtube = CookieSource { mode: "file".into(), path: Some("/yt.txt".into()) };
        assert_eq!(resolve(Platform::Youtube, &a), ResolvedAuth::File("/yt.txt".into()));
        assert_eq!(resolve(Platform::Rutube, &a), ResolvedAuth::None, "default → other → none");
    }

    #[test]
    fn default_on_the_other_profile_itself_means_none() {
        let mut a = auth();
        a.other.mode = "default".into();
        assert_eq!(resolve(Platform::Other, &a), ResolvedAuth::None);
        assert_eq!(resolve(Platform::Youtube, &a), ResolvedAuth::None);
    }

    #[test]
    fn file_without_a_path_resolves_to_none() {
        let mut a = auth();
        a.youtube = CookieSource { mode: "file".into(), path: Some("  ".into()) };
        a.other.mode = "none".into();
        assert_eq!(resolve(Platform::Youtube, &a), ResolvedAuth::None);
        a.youtube.path = None;
        assert_eq!(resolve(Platform::Youtube, &a), ResolvedAuth::None);
    }

    // --- A-3: the 0.0.x migration (wired in settings::legacy_to_v3) ---------

    #[test]
    fn legacy_global_source_becomes_youtube_and_other_default() {
        let loaded = crate::settings::migrate(
            serde_json::from_str(r#"{"cookie_mode": "file", "cookie_file": "/c.txt"}"#).unwrap(),
        );
        let a = &loaded.settings.auth;
        assert_eq!(a.youtube.mode, "file");
        assert_eq!(a.youtube.path.as_deref(), Some("/c.txt"));
        assert_eq!(a.other.mode, "file", "0.0.x applied the global source to every link");
        assert_eq!(a.instagram.mode, "default", "Instagram starts as default");
        assert_eq!(a.vk.mode, "default");
        assert_eq!(a.rutube.mode, "default");
    }

    #[test]
    fn legacy_cookie_none_migrates_to_none_everywhere_visible() {
        let loaded = crate::settings::migrate(
            serde_json::from_str(r#"{"cookie_mode": "none"}"#).unwrap(),
        );
        assert_eq!(loaded.settings.auth.youtube.mode, "none");
        assert_eq!(loaded.settings.auth.other.mode, "none");
        assert_eq!(resolve(Platform::Instagram, &loaded.settings.auth), ResolvedAuth::None);
    }

    #[test]
    fn absent_legacy_cookie_mode_is_cookie_free() {
        // #52: the old default was Chrome, so an untouched 0.0.x file
        // migrates to no cookies instead of touching Chrome's store
        let loaded = crate::settings::migrate(serde_json::from_str("{}").unwrap());
        assert_eq!(loaded.settings.auth.youtube.mode, "none");
        assert_eq!(loaded.settings.auth.other.mode, "none");
        assert_eq!(resolve(Platform::Youtube, &loaded.settings.auth), ResolvedAuth::None);
    }

    // --- A-5: validation ------------------------------------------------------

    const NETSCAPE: &str = "# Netscape HTTP Cookie File\n.youtube.com\tTRUE\t/\tTRUE\t0\tSID\ts\tv\n";

    #[test]
    fn valid_netscape_file_passes() {
        assert_eq!(validate_bytes(NETSCAPE.as_bytes()), Ok(()));
        // comment-only file is empty for our purposes
        assert_eq!(
            validate_bytes(b"# only a comment\n"),
            Err(FileProblem::Empty)
        );
        assert_eq!(validate_bytes(b""), Err(FileProblem::Empty));
    }

    #[test]
    fn not_netscape_shapes_are_refused() {
        // a exported JSON blob: no tabs
        assert_eq!(
            validate_bytes(b"{\"cookies\": [{\"name\": \"SID\"}]}"),
            Err(FileProblem::NotNetscape)
        );
        // too few tab-separated fields
        assert_eq!(
            validate_bytes(b".youtube.com\tTRUE\t/\tvalue"),
            Err(FileProblem::NotNetscape)
        );
    }

    #[test]
    fn missing_file_is_reported_as_missing() {
        let dir = std::env::temp_dir().join(format!("winch_auth_missing_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(
            validate_file(&dir.join("nope.txt").to_string_lossy()),
            Err(FileProblem::Missing)
        );
    }

    // --- A-6: warnings ---------------------------------------------------------

    #[test]
    fn wrong_file_warning_when_platform_domain_is_absent() {
        let vk_only =
            ".vk.com\tTRUE\t/\tTRUE\t0\tremixsid\ts\tv\n".repeat(3);
        assert!(wrong_file_warning(vk_only.as_bytes(), Platform::Youtube));
        assert!(!wrong_file_warning(vk_only.as_bytes(), Platform::Vk));
        // leading-dot and subdomain forms still match
        let with_sub = ".www.youtube.com\tTRUE\t/\tTRUE\t0\tSID\ts\tv\n";
        assert!(!wrong_file_warning(with_sub.as_bytes(), Platform::Youtube));
        // the generic profile has no cookie domains and never warns
        assert!(!wrong_file_warning(vk_only.as_bytes(), Platform::Other));
    }

    #[test]
    fn expired_warning_only_past_thirty_days() {
        assert_eq!(age_warning(0), None);
        assert_eq!(age_warning(30), None);
        assert_eq!(age_warning(31), Some(WARN_EXPIRED));
    }

    // --- A-9: status chips -------------------------------------------------------

    #[test]
    fn chips_cover_all_states() {
        // defaults: cookie-free → no_login chips (#52)
        for p in [Platform::Youtube, Platform::Other] {
            assert_eq!(status(p, &auth()).chip, "no_login");
            assert_eq!(status(p, &auth()).resolved, "none");
        }
        // an explicit browser source → browser chips everywhere
        let mut browser = auth();
        browser.other.mode = "browser".into();
        for p in [Platform::Youtube, Platform::Instagram, Platform::Other] {
            assert_eq!(status(p, &browser).chip, "browser", "{p:?}");
        }
        // instagram with everything off → login expected
        let mut a = auth();
        a.other.mode = "none".into();
        assert_eq!(status(Platform::Instagram, &a).chip, "login_expected");
        // youtube with everything off → no login needed
        assert_eq!(status(Platform::Youtube, &a).chip, "no_login");
        // a valid file → file_ok with no wrong-file warning
        let dir = std::env::temp_dir().join(format!("winch_auth_chips_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("cookies.txt");
        std::fs::write(&path, NETSCAPE).unwrap();
        a.youtube = CookieSource { mode: "file".into(), path: Some(path.to_string_lossy().into()) };
        let st = status(Platform::Youtube, &a);
        assert_eq!(st.chip, "file_ok");
        assert!(!st.warnings.contains(&WARN_WRONG_FILE), "the file carries a youtube.com cookie");
        // the same file used for Instagram looks like the wrong file
        a.instagram = a.youtube.clone();
        let st = status(Platform::Instagram, &a);
        assert_eq!(st.chip, "file_ok");
        assert!(st.warnings.contains(&WARN_WRONG_FILE));
        // an invalid file → file_bad with a reason key
        std::fs::write(&path, "not a netscape file at all").unwrap();
        let st = status(Platform::Youtube, &a);
        assert_eq!(st.chip, "file_bad");
        assert_eq!(st.reason, Some("file_not_netscape"));
    }

    // --- A-11 ---------------------------------------------------------------------

    #[test]
    fn login_expected_without_source_warns() {
        let mut a = auth();
        assert_eq!(
            login_warning(Platform::Instagram, &a),
            Some("login_expected"),
            "cookie-free by default (#52)"
        );
        a.other.mode = "browser".into();
        assert_eq!(login_warning(Platform::Instagram, &a), None, "chrome is configured");
        a.other.mode = "none".into();
        assert_eq!(login_warning(Platform::Instagram, &a), Some("login_expected"));
        assert_eq!(login_warning(Platform::Vk, &a), Some("login_expected"));
        assert_eq!(login_warning(Platform::Youtube, &a), None, "not login_expected");
        // a configured file source clears the warning
        a.instagram = CookieSource { mode: "file".into(), path: Some("/i.txt".into()) };
        assert_eq!(login_warning(Platform::Instagram, &a), None);
    }

    // --- A-7 ------------------------------------------------------------------------

    #[test]
    fn stored_settings_and_history_never_match_a_cookie_header() {
        // settings carrying a cookie file path, history carrying engine
        // output — serialized, neither may contain a `Cookie: name=value`
        let mut settings = Settings::default();
        settings.auth.youtube =
            CookieSource { mode: "file".into(), path: Some("/home/me/cookies.txt".into()) };
        let settings_json = serde_json::to_string(&settings).unwrap();
        let entry = crate::history::HistoryEntry {
            url: "https://youtube.com/watch?v=1".into(),
            title: "x".into(),
            mode: "audio".into(),
            ok: false,
            ts: 1,
            file_path: None,
            error_class: Some("auth_required".into()),
            error_message: Some("YouTube needs you to sign in. Add a cookies.txt file.".into()),
            engine_output: Some("ERROR: Sign in to confirm you're not a bot\nWARNING: retrying".into()),
            preset: None,
            selector: None,
            batch: None,
            id: String::new(),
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
        };
        let history_json = serde_json::to_string(&entry).unwrap();
        for text in [settings_json, history_json] {
            assert!(
                !crate::errors::looks_like_cookie_header(&text),
                "stored text matches a cookie-header pattern: {text}"
            );
        }
    }
}
