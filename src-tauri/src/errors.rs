//! The one error classifier (§6.8, E-1…E-5): a pure function from engine
//! output (+ platform + phase) to an error class. The most specific match
//! wins — the buckets are checked in a fixed order, most specific first.
//!
//! Every class carries its plain sentence, at most one primary action and
//! its auto-retry flag exactly as the assignment's error table says. The
//! sentences live HERE (not in the frontend) because the class → sentence
//! mapping is business logic and history stores the sentence verbatim
//! (E-4); all other user-visible prose stays in `src/strings.ts`.
//!
//! **E-2 — a job stopped by the app is never an error.** The runner (PR 7's
//! queue) checks its pause/cancel/quit state *before* calling
//! [`classify`] and maps such a job to [`ErrorClass::StoppedByApp`]
//! directly — the variant exists so the result type can represent the
//! outcome without inventing a second enum, but [`classify`] itself never
//! returns it: engine output cannot distinguish "stopped by us" from a
//! failure, so that decision belongs to the caller that pressed the button.

use crate::platform::{self, Platform};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorClass {
    DiskFull,
    PermissionDenied,
    PathTooLong,
    ProxyError,
    AuthRequired,
    GeoBlocked,
    DrmProtected,
    NotFound,
    NotMedia,
    RateLimited,
    UnsupportedUrl,
    EngineBroken,
    Network,
    PostprocessFailed,
    Unknown,
    /// Never produced by [`classify`]; see the module docs (E-2). PR 7's
    /// queue maps a paused/cancelled/quit job here before any classification.
    #[allow(dead_code)]
    StoppedByApp,
}

impl ErrorClass {
    /// Stable wire/storage form (history `errorClass`, `Finished` events).
    pub fn as_str(self) -> &'static str {
        match self {
            ErrorClass::DiskFull => "disk_full",
            ErrorClass::PermissionDenied => "permission_denied",
            ErrorClass::PathTooLong => "path_too_long",
            ErrorClass::ProxyError => "proxy_error",
            ErrorClass::AuthRequired => "auth_required",
            ErrorClass::GeoBlocked => "geo_blocked",
            ErrorClass::DrmProtected => "drm_protected",
            ErrorClass::NotFound => "not_found",
            ErrorClass::NotMedia => "not_media",
            ErrorClass::RateLimited => "rate_limited",
            ErrorClass::UnsupportedUrl => "unsupported_url",
            ErrorClass::EngineBroken => "engine_broken",
            ErrorClass::Network => "network",
            ErrorClass::PostprocessFailed => "postprocess_failed",
            ErrorClass::Unknown => "unknown",
            ErrorClass::StoppedByApp => "stopped_by_app",
        }
    }
}

/// Where in the job's life the output came from. `Launch` = the engine
/// process could not be started (spawn/preflight): there, file- and
/// permission-shaped io errors mean the ENGINE is broken, not the download
/// folder. `Run` = the engine ran and reported a failure itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Launch,
    Run,
}

/// The at-most-one primary action the failure UI may offer (E-1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    None,
    ChooseAnotherFolder,
    ShortenNameTemplate,
    CheckProxySettings,
    AddCookies,
    SetupProxy,
    UpdateEngine,
    OpenSettings,
    Retry,
}

/// Whether the queue may retry this class automatically, and how often
/// (`Once` = a single retry, per the post-processing row of the table).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Retry {
    Never,
    Once,
    Always,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassifiedError {
    pub class: ErrorClass,
    pub sentence: String,
    pub action: Action,
    pub retry: Retry,
}

// --- phrase tables (lowercased; extended from real engine output, see
// docs/platforms.md for what was captured on which engine version) --------

/// In the `Launch` phase these io-shaped errors mean the engine binary
/// itself is missing, not executable, or blocked — not a folder problem.
const LAUNCH_BROKEN: &[&str] = &[
    "no such file or directory",
    "permission denied",
    "access is denied",
    "os error",
    "not executable",
    "is not recognized",
    "cannot find the file",
    "not a valid win32 application",
];

const ENGINE_BROKEN: &[&str] = &["could not start engine", "engine did not start"];

const DISK_FULL: &[&str] = &["no space left on device", "os error 28"];
const PATH_TOO_LONG: &[&str] = &["file name too long", "os error 36"];
const PERMISSION: &[&str] = &["permission denied", "os error 13", "access is denied"];

const PROXY: &[&str] = &[
    "cannot connect to proxy",
    "tunnel connection failed",
    "unable to connect to proxy",
    "proxy connection failed",
    "socks proxy connection failed",
    "general socks server failure",
    "proxy loop detected",
    "no authentication method was acceptable",
    // real output of a dead socks5h proxy (yt-dlp 2026.12.10, 2026-12-12):
    // "…SocksHTTPSConnection(…): Failed to establish a new connection:
    // [Errno 111] Connection refused (caused by TransportError(…))"
    "sockshttpsconnection",
    "sockshttpconnection",
];

/// Cookie-shaped failures that are unambiguous regardless of platform:
/// the browser cookie store could not be read/decrypted at all, and
/// Instagram's "requested content is not available, rate-limit reached or
/// login required" wall (captured 2026-12-12) — that one mentions a
/// rate limit but means a login (it sits in the auth row of the table),
/// so it must be checked before the generic rate-limit bucket.
const SPECIFIC_AUTH: &[&str] = &[
    "could not copy chrome cookie database",
    "failed to decrypt",
    "unable to decrypt",
    "cookie database is locked",
    "rate-limit reached or login required",
];

/// A-2/A-4: the CONFIGURED browser's cookie store does not exist (or
/// cannot be opened) on this machine. Live run 2026-12-12: a fresh
/// profile without Chrome failed every Rutube preview with
/// "ERROR: could not find chrome cookies database in …" — the engine
/// names the browser, so the family is two fragments per row, matched
/// with [`has_all`]. A copy failure ("failed to copy … cookies
/// database") is the same user situation: no usable store, and no
/// amount of signing in fixes it.
const COOKIE_STORE_MISSING: &[&[&str]] = &[
    &["could not find ", " cookies database"],
    &["failed to copy", " cookies database"],
    &["could not copy", "cookie"],
];

/// Every needle of one row present (order-free) — for families that
/// span two fragments of one engine sentence.
fn has_all(lower: &str, rows: &[&[&str]]) -> bool {
    rows.iter().any(|row| row.iter().all(|needle| lower.contains(needle)))
}

/// True when the output is the cookie-store-missing family; the queue
/// logs its A-4 fallback differently for this case.
pub fn is_cookie_store_missing(output: &str) -> bool {
    let lower = output.to_ascii_lowercase();
    has_all(&lower, COOKIE_STORE_MISSING)
}

/// The missing-store result. It KEEPS class `AuthRequired` — that class
/// is exactly what arms A-4's retry-once-without-cookies chain in the
/// queue (and history's E-3 update-engine offer), and a dedicated class
/// would leak into the frontend's class map for no user-visible gain —
/// but it carries its own sentence and action: the store simply is not
/// on this computer, so "sign in / add a cookies.txt" would mislead;
/// the fix is picking another cookie source (or None) in Settings.
fn cookie_store_missing_error() -> ClassifiedError {
    ClassifiedError {
        class: ErrorClass::AuthRequired,
        sentence: "The configured browser's cookie store was not found on this computer.".into(),
        action: Action::OpenSettings,
        retry: Retry::Never,
    }
}

const RATE_LIMITED: &[&str] = &["http error 429", "too many requests"];

const GEO_BLOCKED: &[&str] = &[
    "not available in your country",
    "not made this video available",
    "blocked in your country",
    "not available in your region",
    "http error 451",
];

const DRM: &[&str] = &["drm protected", "this video is drm", "protected by drm"];

const NOT_FOUND: &[&str] = &[
    "video unavailable",
    "has been removed",
    "has been deleted and is no longer available", // VK, real output
    "does not exist",
    "http error 404",
    "404 not found",
];

/// A post or page that answered but carries no downloadable video
/// (image-only carousel). Checked before the generic unsupported bucket —
/// the table lists "no video formats found" in both rows and the more
/// specific class wins.
const NOT_MEDIA: &[&str] = &[
    "no video formats",
    "no media found",
    "there are no videos in this post",
    "contains no video",
];

/// Generic auth walls. The YouTube bot-check phrase is captured verbatim
/// from engine output (2026-12-12, see docs/platforms.md).
const AUTH: &[&str] = &[
    "sign in to confirm",
    "login required",
    "log in to continue",
    "please log in",
    "use --cookies",
    "cookies are required",
    "private video",
    "requires authentication",
    "members-only",
    "age-gated",
    "you must log in",
    "requested content is not available",
    "access restricted",
    // Instagram's anonymous wall (real output, yt-dlp 2026.12.10):
    // "Instagram sent an empty media response. Check if this post is
    // accessible in your browser without being logged-in. If it is not,
    // then use --cookies-from-browser or --cookies for the authentication."
    "empty media response",
    "without being logged-in",
];

const UNSUPPORTED: &[&str] = &["unsupported url", "unable to extract"];

const NETWORK: &[&str] = &[
    "unable to download webpage",
    "connection refused",
    "timed out",
    "timedout",
    "timeout",
    "name or service not known",
    "temporary failure in name resolution",
    "network is unreachable",
    "connection reset by peer",
    "failed to resolve",
    "http error 500",
    "http error 502",
    "http error 503",
    "http error 504",
    "internal server error",
    "bad gateway",
    "service unavailable",
];

const POSTPROCESS: &[&str] = &[
    "conversion failed",
    "invalid data found",
    "does not contain any stream",
];

fn has(lower: &str, needles: &[&str]) -> bool {
    needles.iter().any(|n| lower.contains(n))
}

/// E-5: an ambiguous HTTP 403 is `auth_required` exactly for platforms with
/// `login_expected` (Instagram, VK) and `unknown` everywhere else.
fn ambiguous_403(platform: Platform) -> ClassifiedError {
    if platform::profile(platform).login_expected {
        classified(ErrorClass::AuthRequired, platform)
    } else {
        classified(ErrorClass::Unknown, platform)
    }
}

fn classified(class: ErrorClass, platform: Platform) -> ClassifiedError {
    let retry = match class {
        ErrorClass::RateLimited | ErrorClass::Network => Retry::Always,
        ErrorClass::PostprocessFailed => Retry::Once,
        _ => Retry::Never,
    };
    let action = match class {
        ErrorClass::DiskFull | ErrorClass::PermissionDenied => Action::ChooseAnotherFolder,
        ErrorClass::PathTooLong => Action::ShortenNameTemplate,
        ErrorClass::ProxyError => Action::CheckProxySettings,
        ErrorClass::AuthRequired => Action::AddCookies,
        ErrorClass::GeoBlocked => Action::SetupProxy,
        ErrorClass::UnsupportedUrl => Action::UpdateEngine,
        ErrorClass::EngineBroken => Action::OpenSettings,
        ErrorClass::Network | ErrorClass::PostprocessFailed | ErrorClass::Unknown => Action::Retry,
        _ => Action::None,
    };
    ClassifiedError {
        class,
        sentence: sentence_for(class, platform),
        action,
        retry,
    }
}

/// The plain sentence of a class, exactly as the error table says. The
/// `{Platform}` placeholder is substituted with the profile's display name;
/// for the generic profile it degrades to "This site"/"The site".
fn sentence_for(class: ErrorClass, platform: Platform) -> String {
    let display = platform::profile(platform).display_name;
    let generic_display = || if platform == Platform::Other { "This site" } else { display };
    let generic_site = || if platform == Platform::Other { "The site" } else { display };
    match class {
        ErrorClass::DiskFull => "The disk is full.".into(),
        ErrorClass::PermissionDenied => "No write permission for the download folder.".into(),
        ErrorClass::PathTooLong => "The file name is too long for this folder.".into(),
        ErrorClass::ProxyError => "The proxy isn't reachable.".into(),
        ErrorClass::AuthRequired => format!(
            "{} needs you to sign in. Add a cookies.txt file.",
            generic_display()
        ),
        ErrorClass::GeoBlocked => "This video is blocked in your region.".into(),
        ErrorClass::DrmProtected => {
            "This video is protected by DRM and can't be downloaded.".into()
        }
        ErrorClass::NotFound => {
            "This video is unavailable. It may have been deleted or made private.".into()
        }
        ErrorClass::NotMedia => "This post has no downloadable video.".into(),
        ErrorClass::RateLimited => {
            format!("{} is limiting requests. Waiting, then retrying.", generic_site())
        }
        // P-6: a first-class host reads "not supported for {Platform} yet";
        // the generic profile keeps the table's sentence.
        ErrorClass::UnsupportedUrl => platform::unsupported_message(platform).unwrap_or_else(
            || "This link isn't supported yet. Sites change often — update the engine.".into(),
        ),
        ErrorClass::EngineBroken => "The download engine is missing or broken.".into(),
        ErrorClass::Network => "Network problem. Check your connection, proxy or VPN.".into(),
        ErrorClass::PostprocessFailed => "Merging or converting failed.".into(),
        ErrorClass::Unknown => "Something went wrong.".into(),
        ErrorClass::StoppedByApp => "The download was stopped.".into(),
    }
}

/// Classify one failure. `output` should be the engine's stderr tail and/or
/// its parsed error line; matching is a lowercase substring scan over the
/// whole text, buckets ordered most-specific first.
pub fn classify(output: &str, platform: Platform, phase: Phase) -> ClassifiedError {
    let lower = output.to_ascii_lowercase();

    // spawn-phase io errors point at the engine binary, not the folder
    if phase == Phase::Launch && has(&lower, LAUNCH_BROKEN) {
        return classified(ErrorClass::EngineBroken, platform);
    }
    if has(&lower, ENGINE_BROKEN) {
        return classified(ErrorClass::EngineBroken, platform);
    }
    if has(&lower, DISK_FULL) {
        return classified(ErrorClass::DiskFull, platform);
    }
    if has(&lower, PATH_TOO_LONG) {
        return classified(ErrorClass::PathTooLong, platform);
    }
    // the configured browser's cookie store is missing or cannot be
    // opened — before every io-shaped bucket: the copy failures carry
    // "permission denied"/"os error" fragments that belong to the
    // store, not to the download folder (A-2/A-4)
    if has_all(&lower, COOKIE_STORE_MISSING) {
        return cookie_store_missing_error();
    }
    if phase == Phase::Run && has(&lower, PERMISSION) {
        return classified(ErrorClass::PermissionDenied, platform);
    }
    // proxy failures look like connection failures — before the network
    // bucket (X-6)
    if has(&lower, PROXY) {
        return classified(ErrorClass::ProxyError, platform);
    }
    if has(&lower, SPECIFIC_AUTH) {
        return classified(ErrorClass::AuthRequired, platform);
    }
    if has(&lower, RATE_LIMITED) {
        return classified(ErrorClass::RateLimited, platform);
    }
    if has(&lower, GEO_BLOCKED) {
        return classified(ErrorClass::GeoBlocked, platform);
    }
    if has(&lower, DRM) {
        return classified(ErrorClass::DrmProtected, platform);
    }
    if has(&lower, NOT_FOUND) {
        return classified(ErrorClass::NotFound, platform);
    }
    if has(&lower, NOT_MEDIA) {
        return classified(ErrorClass::NotMedia, platform);
    }
    if lower.contains("http error 403") {
        return ambiguous_403(platform); // E-5
    }
    if has(&lower, AUTH) {
        return classified(ErrorClass::AuthRequired, platform);
    }
    if has(&lower, UNSUPPORTED) {
        return classified(ErrorClass::UnsupportedUrl, platform);
    }
    if has(&lower, NETWORK) {
        return classified(ErrorClass::Network, platform);
    }
    if has(&lower, POSTPROCESS) {
        return classified(ErrorClass::PostprocessFailed, platform);
    }
    classified(ErrorClass::Unknown, platform)
}

/// E-3: `auth_required`, `unsupported_url` and `not_found` failures ALSO
/// offer "Update engine" once the engine build is older than 14 days.
/// `engine_age_days` comes from the engine's own nightly version stamp
/// (see [`engine_age_days_now`]).
pub fn offers_update_engine(class: ErrorClass, engine_age_days: u64) -> bool {
    engine_age_days > 14
        && matches!(
            class,
            ErrorClass::AuthRequired | ErrorClass::UnsupportedUrl | ErrorClass::NotFound
        )
}

/// Days since 1970-01-01 for a proleptic Gregorian date (Howard Hinnant's
/// days_from_civil); no calendar dependency needed for one comparison.
fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m_shift = if m > 2 { m - 3 } else { m + 9 } as i64;
    let doy = (153 * m_shift + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Pure core of the engine-age parse: the nightly stamp starts
/// `YYYY.MM.DD`; anything else is None.
pub fn engine_age_days(version: &str, today_days: i64) -> Option<u64> {
    let mut parts = version.trim().split('.');
    let years: Option<Vec<u32>> = [0, 1, 2]
        .map(|_| parts.next()?.parse().ok())
        .into_iter()
        .collect();
    let [y, m, d] = years?.try_into().ok()?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let build_days = days_from_civil(y as i64, m, d);
    u64::try_from(today_days - build_days).ok()
}

/// Today's engine-build age from the nightly version stamp.
pub fn engine_age_days_now(version: &str) -> Option<u64> {
    let today = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs() as i64
        / 86_400;
    engine_age_days(version, today)
}

/// E-4: history keeps at most the LAST 2000 characters of engine output
/// (the reason sits at the end of a yt-dlp tail). Char-boundary safe.
pub fn tail_for_storage(output: &str) -> String {
    const LIMIT: usize = 2000;
    let count = output.chars().count();
    if count <= LIMIT {
        return output.to_string();
    }
    output.chars().skip(count - LIMIT).collect()
}

/// A-7: the cookie-header shape `Cookie: name=value` — stored text must
/// never match it. Used by the storage tests; PR 8's history rendering
/// reuses it as a belt-and-braces scan.
#[allow(dead_code)]
pub fn looks_like_cookie_header(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    match lower.find("cookie:") {
        None => false,
        Some(i) => {
            let line_end = lower[i..]
                .find('\n')
                .map(|p| i + p)
                .unwrap_or(lower.len());
            lower[i..line_end].contains('=')
        }
    }
}

// --- "Update engine" failures (#80, #81) ------------------------------------

/// Why "Update engine" failed (#80, #81). The updater is our own HTTP and
/// checksum code rather than engine output, so these outcomes are typed
/// instead of parsed from text. The wire form carries an `error` tag — the
/// key the UI maps to its localized sentence (`ENGINE_UPDATE_ERRORS` in
/// `src/strings.ts`, mirrored in `src/i18n.tsx`); [`UpdateError::sentence`]
/// is the English sentence and the fallback for a key the UI does not know.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "error", rename_all = "camelCase")]
pub enum UpdateError {
    /// The update server did not answer within the configured timeout.
    Timeout,
    /// The update server could not be reached (refused, reset, DNS, TLS).
    Connection,
    /// The downloaded bytes do not match the row in `SHA2-256SUMS`.
    ChecksumMismatch { expected: String, actual: String },
    /// `SHA2-256SUMS` has no row for the release asset.
    ChecksumMissing { asset: String },
    /// `SHA2-256SUMS` could not be parsed.
    ChecksumMalformed,
    /// The release publishes no `SHA2-256SUMS` asset at all.
    ChecksumUnavailable,
    /// The release has no asset for this operating system.
    NoAsset { os: String },
    /// The server answered with a non-success HTTP status.
    HttpStatus { status: u16 },
    /// The downloaded file is not a working yt-dlp.
    VerificationFailed { message: String },
    /// Writing the download or replacing the engine failed.
    Io { message: String },
    /// Anything else (response too large, invalid UTF-8, client build error).
    Other { message: String },
}

impl UpdateError {
    /// Stable wire key — the `ENGINE_UPDATE_ERRORS` key in `src/strings.ts`
    /// and its Russian mirror in `src/i18n.tsx` (the serde tag; the tests
    /// pin the key and the tag together so they cannot drift).
    #[allow(dead_code)]
    pub fn key(&self) -> &'static str {
        match self {
            UpdateError::Timeout => "timeout",
            UpdateError::Connection => "connection",
            UpdateError::ChecksumMismatch { .. } => "checksumMismatch",
            UpdateError::ChecksumMissing { .. } => "checksumMissing",
            UpdateError::ChecksumMalformed => "checksumMalformed",
            UpdateError::ChecksumUnavailable => "checksumUnavailable",
            UpdateError::NoAsset { .. } => "noAsset",
            UpdateError::HttpStatus { .. } => "httpStatus",
            UpdateError::VerificationFailed { .. } => "verificationFailed",
            UpdateError::Io { .. } => "io",
            UpdateError::Other { .. } => "other",
        }
    }

    /// Timeout and connection failures are transient (#81): the user can
    /// retry the same update without changing anything. The retry hint is
    /// part of their sentences; the tests pin the flag per class.
    #[allow(dead_code)]
    pub fn is_transient(&self) -> bool {
        matches!(self, UpdateError::Timeout | UpdateError::Connection)
    }

    /// The English sentence; the UI shows the localized table entry for
    /// `key()` and falls back to this text.
    pub fn sentence(&self) -> &'static str {
        match self {
            UpdateError::Timeout => {
                "The update server did not respond in time. Check your connection and try again."
            }
            UpdateError::Connection => {
                "Could not reach the update server. Check your connection and try again."
            }
            UpdateError::ChecksumMismatch { .. } => {
                "The downloaded engine did not match the published checksum. The previous engine was kept."
            }
            UpdateError::ChecksumMissing { .. } => {
                "The published checksum file has no entry for this engine build. The previous engine was kept."
            }
            UpdateError::ChecksumMalformed => {
                "The published checksum file could not be read. The previous engine was kept."
            }
            UpdateError::ChecksumUnavailable => {
                "This engine release publishes no checksum file, so the update was refused."
            }
            UpdateError::NoAsset { .. } => "No engine update is available for this system.",
            UpdateError::HttpStatus { .. } => {
                "The update server refused the request. Try again later."
            }
            UpdateError::VerificationFailed { .. } => {
                "The downloaded engine failed verification. The previous engine was kept."
            }
            UpdateError::Io { .. } => "The engine update could not be saved to disk.",
            UpdateError::Other { .. } => "The engine update failed.",
        }
    }
}

impl std::fmt::Display for UpdateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UpdateError::ChecksumMismatch { expected, actual } => {
                write!(f, "{} (expected {expected}, got {actual})", self.sentence())
            }
            UpdateError::ChecksumMissing { asset } => write!(f, "{} ({asset})", self.sentence()),
            UpdateError::NoAsset { os } => write!(f, "{} ({os})", self.sentence()),
            UpdateError::HttpStatus { status } => write!(f, "{} (HTTP {status})", self.sentence()),
            UpdateError::VerificationFailed { message }
            | UpdateError::Io { message }
            | UpdateError::Other { message } => write!(f, "{} ({message})", self.sentence()),
            other => f.write_str(other.sentence()),
        }
    }
}

impl std::error::Error for UpdateError {}

/// #81: classify a reqwest failure from the updater's HTTP calls. Timeouts
/// and connection failures are the transient kinds; an HTTP error status
/// keeps its status code.
pub fn classify_update_request(err: &reqwest::Error) -> UpdateError {
    if err.is_timeout() {
        return UpdateError::Timeout;
    }
    if err.is_connect() || source_has_transient_io(err) {
        return UpdateError::Connection;
    }
    if err.is_status() {
        return UpdateError::HttpStatus {
            status: err.status().map(|s| s.as_u16()).unwrap_or(0),
        };
    }
    UpdateError::Other { message: err.to_string() }
}

/// #81: classify an io error from reading the response body. reqwest wraps
/// its own error inside `Response::read` errors; a raw timeout, dropped
/// connection or truncated body is transient too.
pub fn classify_update_io(err: &std::io::Error) -> UpdateError {
    if let Some(inner) = err.get_ref().and_then(|e| e.downcast_ref::<reqwest::Error>()) {
        return classify_update_request(inner);
    }
    if err.kind() == std::io::ErrorKind::TimedOut {
        return UpdateError::Timeout;
    }
    if is_transient_io_kind(err.kind()) {
        return UpdateError::Connection;
    }
    UpdateError::Io { message: err.to_string() }
}

fn is_transient_io_kind(kind: std::io::ErrorKind) -> bool {
    use std::io::ErrorKind;
    matches!(
        kind,
        ErrorKind::ConnectionRefused
            | ErrorKind::ConnectionReset
            | ErrorKind::ConnectionAborted
            | ErrorKind::NotConnected
            | ErrorKind::TimedOut
            | ErrorKind::UnexpectedEof
    )
}

fn source_has_transient_io(err: &(dyn std::error::Error + 'static)) -> bool {
    let mut source = err.source();
    while let Some(e) = source {
        if let Some(io) = e.downcast_ref::<std::io::Error>()
            && is_transient_io_kind(io.kind())
        {
            return true;
        }
        source = e.source();
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- every row of the error table -------------------------------------

    fn class_of(output: &str) -> ErrorClass {
        classify(output, Platform::Other, Phase::Run).class
    }

    #[test]
    fn table_rows_map_to_their_class() {
        let rows = [
            ("No space left on device (os error 28)", ErrorClass::DiskFull),
            ("ERROR: Permission denied (os error 13)", ErrorClass::PermissionDenied),
            ("[Errno 36] File name too long", ErrorClass::PathTooLong),
            ("Cannot connect to proxy.", ErrorClass::ProxyError),
            ("Tunnel connection failed", ErrorClass::ProxyError),
            ("Sign in to confirm you're not a bot", ErrorClass::AuthRequired),
            ("Private video. Sign in if you've been granted access", ErrorClass::AuthRequired),
            ("This video is DRM protected", ErrorClass::DrmProtected),
            ("Video unavailable", ErrorClass::NotFound),
            ("HTTP Error 404: Not Found", ErrorClass::NotFound),
            ("no video formats found!", ErrorClass::NotMedia),
            ("HTTP Error 429: Too Many Requests", ErrorClass::RateLimited),
            ("Unsupported URL: https://x", ErrorClass::UnsupportedUrl),
            ("unable to download webpage: timeout", ErrorClass::Network),
            ("Name or service not known", ErrorClass::Network),
            ("Conversion failed!", ErrorClass::PostprocessFailed),
            ("Invalid data found when processing input", ErrorClass::PostprocessFailed),
            ("some completely novel failure", ErrorClass::Unknown),
        ];
        for (output, want) in rows {
            assert_eq!(class_of(output), want, "output: {output}");
        }
        // error-case independence: the empty output is unknown, not a crash
        assert_eq!(class_of(""), ErrorClass::Unknown);
    }

    #[test]
    fn most_specific_match_wins() {
        // the Instagram wall mentions a rate limit but means a login
        assert_eq!(
            class_of(
                "Requested content is not available, rate-limit reached or login required"
            ),
            ErrorClass::AuthRequired
        );
        // a proxy failure worded like a plain connection refusal still
        // classifies as proxy_error via its own markers
        assert_eq!(
            class_of("general socks server failure"),
            ErrorClass::ProxyError
        );
    }

    #[test]
    fn real_captured_output_maps_to_its_class() {
        // captured from the bundled engine, 2026-12-12 (docs/platforms.md);
        // engine 2026.12.10.232943, read-only --simulate runs
        let dead_socks = "ERROR: [vk] -22822305_456239851: Unable to download JSON metadata: \
            SocksHTTPSConnection(host='vk.com', port=443): Failed to establish a new connection: \
            [Errno 111] Connection refused (caused by TransportError(\"SocksHTTPSConnection\"))";
        let got = classify(dead_socks, Platform::Vk, Phase::Run);
        assert_eq!(got.class, ErrorClass::ProxyError, "X-6: not a generic network error");
        assert_eq!(got.action, Action::CheckProxySettings);
        assert_eq!(got.sentence, "The proxy isn't reachable.");
        assert_eq!(
            classify(
                "ERROR: [Instagram] CgxzX0ys6_5: Instagram sent an empty media response. \
                 Check if this post is accessible in your browser without being logged-in.",
                Platform::Instagram,
                Phase::Run,
            )
            .class,
            ErrorClass::AuthRequired
        );
        assert_eq!(
            classify(
                "ERROR: [vk] This video has been deleted and is no longer available.",
                Platform::Vk,
                Phase::Run,
            )
            .class,
            ErrorClass::NotFound
        );
        assert_eq!(
            classify(
                "ERROR: [rutube] c585502c7bb34a8fcdd976b221fca292: Unable to download video JSON: \
                 HTTP Error 404: Not Found",
                Platform::Rutube,
                Phase::Run,
            )
            .class,
            ErrorClass::NotFound
        );
    }

    // --- phase: launch vs run ----------------------------------------------

    #[test]
    fn launch_phase_io_errors_mean_the_engine_is_broken() {
        for output in [
            "could not start engine: No such file or directory (os error 2)",
            "could not start engine: Permission denied (os error 13)",
            "could not start engine: program is not executable",
        ] {
            let got = classify(output, Platform::Youtube, Phase::Launch);
            assert_eq!(got.class, ErrorClass::EngineBroken, "output: {output}");
            assert_eq!(got.sentence, "The download engine is missing or broken.");
        }
    }

    #[test]
    fn run_phase_permission_error_is_the_folder() {
        let got = classify(
            "ERROR: unable to open output file: Permission denied",
            Platform::Youtube,
            Phase::Run,
        );
        assert_eq!(got.class, ErrorClass::PermissionDenied);
        assert_eq!(got.sentence, "No write permission for the download folder.");
        assert_eq!(got.action, Action::ChooseAnotherFolder);
    }

    // --- sentences and actions exactly as the table says --------------------

    #[test]
    fn every_class_carries_its_sentence_action_and_retry_flag() {
        let rows: [(ErrorClass, &str, Action, Retry); 15] = [
            (ErrorClass::DiskFull, "The disk is full.", Action::ChooseAnotherFolder, Retry::Never),
            (ErrorClass::PermissionDenied, "No write permission for the download folder.", Action::ChooseAnotherFolder, Retry::Never),
            (ErrorClass::PathTooLong, "The file name is too long for this folder.", Action::ShortenNameTemplate, Retry::Never),
            (ErrorClass::ProxyError, "The proxy isn't reachable.", Action::CheckProxySettings, Retry::Never),
            (ErrorClass::AuthRequired, "YouTube needs you to sign in. Add a cookies.txt file.", Action::AddCookies, Retry::Never),
            (ErrorClass::GeoBlocked, "This video is blocked in your region.", Action::SetupProxy, Retry::Never),
            (ErrorClass::DrmProtected, "This video is protected by DRM and can't be downloaded.", Action::None, Retry::Never),
            (ErrorClass::NotFound, "This video is unavailable. It may have been deleted or made private.", Action::None, Retry::Never),
            (ErrorClass::NotMedia, "This post has no downloadable video.", Action::None, Retry::Never),
            (ErrorClass::RateLimited, "YouTube is limiting requests. Waiting, then retrying.", Action::None, Retry::Always),
            (ErrorClass::UnsupportedUrl, "not supported for YouTube yet", Action::UpdateEngine, Retry::Never),
            (ErrorClass::EngineBroken, "The download engine is missing or broken.", Action::OpenSettings, Retry::Never),
            (ErrorClass::Network, "Network problem. Check your connection, proxy or VPN.", Action::Retry, Retry::Always),
            (ErrorClass::PostprocessFailed, "Merging or converting failed.", Action::Retry, Retry::Once),
            (ErrorClass::Unknown, "Something went wrong.", Action::Retry, Retry::Never),
        ];
        for (class, sentence, action, retry) in rows {
            let got = classified(class, Platform::Youtube);
            assert_eq!(got.sentence, sentence, "class {class:?}");
            assert_eq!(got.action, action, "class {class:?}");
            assert_eq!(got.retry, retry, "class {class:?}");
        }
    }

    // --- P-6 -----------------------------------------------------------------

    #[test]
    fn unsupported_url_names_the_first_class_platform() {
        for (platform, name) in [
            (Platform::Youtube, "YouTube"),
            (Platform::Instagram, "Instagram"),
            (Platform::Vk, "VK"),
            (Platform::Rutube, "Rutube"),
        ] {
            let got = classify("unable to extract", platform, Phase::Run);
            assert_eq!(got.sentence, format!("not supported for {name} yet"));
            assert_eq!(got.action, Action::UpdateEngine);
        }
        let generic = classify("unable to extract", Platform::Other, Phase::Run);
        assert_eq!(
            generic.sentence,
            "This link isn't supported yet. Sites change often — update the engine."
        );
    }

    // --- the browser cookie-store-missing family (A-2/A-4; live run
    // 2026-12-12: a fresh profile without Chrome made every Rutube
    // preview fail with "could not find chrome cookies database",
    // which used to fall through to Unknown and its generic card) ---

    #[test]
    fn missing_cookie_store_is_auth_required_with_its_own_sentence() {
        for browser in ["chrome", "firefox", "edge", "chromium", "opera", "brave", "vivaldi", "safari"] {
            let line = format!("ERROR: could not find {browser} cookies database in \"/home/u/.config\"");
            let c = classify(&line, Platform::Youtube, Phase::Run);
            assert_eq!(c.class, ErrorClass::AuthRequired, "{browser}");
            assert_eq!(
                c.sentence,
                "The configured browser's cookie store was not found on this computer.",
                "{browser}"
            );
            assert_eq!(c.action, Action::OpenSettings, "{browser}");
            assert_eq!(c.retry, Retry::Never, "{browser}");
        }
    }

    #[test]
    fn cookie_store_copy_failures_are_in_the_missing_family() {
        for line in [
            "ERROR: failed to copy firefox cookies database: [Errno 13] Permission denied",
            "ERROR: could not copy chrome cookie database: database is locked",
        ] {
            let c = classify(line, Platform::Youtube, Phase::Run);
            assert_eq!(c.class, ErrorClass::AuthRequired, "{line}");
            assert_eq!(
                c.sentence,
                "The configured browser's cookie store was not found on this computer.",
                "{line}"
            );
        }
    }

    #[test]
    fn a_store_that_exists_but_is_locked_keeps_the_generic_auth_sentence() {
        let c = classify("ERROR: cookie database is locked", Platform::Youtube, Phase::Run);
        assert_eq!(c.class, ErrorClass::AuthRequired);
        assert_eq!(
            c.sentence,
            "YouTube needs you to sign in. Add a cookies.txt file.",
            "a present-but-busy store is a sign-in problem, not a missing one"
        );
    }

    #[test]
    fn is_cookie_store_missing_matches_the_family_only() {
        assert!(super::is_cookie_store_missing(
            "ERROR: could not find chrome cookies database in \"/home/u/.config/google-chrome\""
        ));
        assert!(super::is_cookie_store_missing("ERROR: failed to copy vivaldi cookies database: busy"));
        assert!(!super::is_cookie_store_missing("ERROR: Sign in to confirm you're not a bot"));
    }

    // --- E-5 -----------------------------------------------------------------

    #[test]
    fn ambiguous_403_depends_on_login_expected() {
        assert_eq!(
            classify("HTTP Error 403: Forbidden", Platform::Instagram, Phase::Run).class,
            ErrorClass::AuthRequired,
            "Instagram has login_expected"
        );
        assert_eq!(
            classify("HTTP Error 403: Forbidden", Platform::Vk, Phase::Run).class,
            ErrorClass::AuthRequired
        );
        assert_eq!(
            classify("HTTP Error 403: Forbidden", Platform::Youtube, Phase::Run).class,
            ErrorClass::Unknown
        );
        assert_eq!(
            classify("HTTP Error 403: Forbidden", Platform::Rutube, Phase::Run).class,
            ErrorClass::Unknown
        );
    }

    // --- E-2 / E-3 / E-4 ------------------------------------------------------

    #[test]
    fn classify_never_returns_stopped_by_app() {
        // the design can represent a stopped job, but engine output alone
        // never maps to it (the runner decides, before calling classify)
        for output in ["stopped by user", "cancelled", "pause", "quit"] {
            assert_ne!(classify(output, Platform::Other, Phase::Run).class, ErrorClass::StoppedByApp);
        }
        assert_eq!(ErrorClass::StoppedByApp.as_str(), "stopped_by_app");
    }

    #[test]
    fn update_engine_is_offered_only_when_the_engine_is_old_enough() {
        let fresh = 3;
        let stale = 20;
        for class in [ErrorClass::AuthRequired, ErrorClass::UnsupportedUrl, ErrorClass::NotFound] {
            assert!(!offers_update_engine(class, fresh), "{class:?} fresh engine");
            assert!(offers_update_engine(class, stale), "{class:?} stale engine");
        }
        for class in [ErrorClass::DiskFull, ErrorClass::Network, ErrorClass::Unknown] {
            assert!(!offers_update_engine(class, stale), "{class:?} never offers it");
        }
    }

    #[test]
    fn storage_tail_keeps_the_last_2000_characters() {
        let long: String = "x".repeat(3000);
        let tail = tail_for_storage(&long);
        assert_eq!(tail.chars().count(), 2000);
        // multibyte text never splits a glyph
        let glyphs: String = "ж".repeat(2500);
        assert_eq!(tail_for_storage(&glyphs).chars().count(), 2000);
        assert_eq!(tail_for_storage("short"), "short");
    }

    // --- A-7 ------------------------------------------------------------------

    #[test]
    fn cookie_header_pattern_is_detected() {
        assert!(looks_like_cookie_header(
            "POST /x HTTP/1.1\r\nCookie: YSC=abCdEF; SID=gH1\n"
        ));
        assert!(looks_like_cookie_header("cookie: SESSIONID=x"));
        assert!(!looks_like_cookie_header("cookies.txt file was picked"));
        assert!(!looks_like_cookie_header("plain log line"));
    }

    // --- E-3 engine-age parse -------------------------------------------------

    #[test]
    fn engine_age_days_parses_the_nightly_stamp() {
        // 2026-12-12 is 20799 days after 1970-01-01 (56 years + 14 leap days
        // + 345 into the year)
        let today = 20_799;
        assert_eq!(engine_age_days("2026.12.12.093000", today), Some(0));
        assert_eq!(engine_age_days("2026.12.11.093000", today), Some(1));
        // month and year boundaries are real calendar arithmetic
        assert_eq!(engine_age_days("2026.11.26.093000", today), Some(16));
        assert_eq!(engine_age_days("2026.01.01.000000", today), Some(345));
        assert_eq!(engine_age_days("2027.01.01.000000", today), None, "future build");
        for bad in ["", "abc", "2026.13.01", "2026.0.9", "2026"] {
            assert_eq!(engine_age_days(bad, today), None, "stamp: {bad}");
        }
    }

    // --- #80/#81: "Update engine" failures -----------------------------------

    #[test]
    fn update_errors_carry_a_unique_key_and_an_english_sentence() {
        let all = [
            UpdateError::Timeout,
            UpdateError::Connection,
            UpdateError::ChecksumMismatch { expected: "a".into(), actual: "b".into() },
            UpdateError::ChecksumMissing { asset: "yt-dlp_linux".into() },
            UpdateError::ChecksumMalformed,
            UpdateError::ChecksumUnavailable,
            UpdateError::NoAsset { os: "linux".into() },
            UpdateError::HttpStatus { status: 404 },
            UpdateError::VerificationFailed { message: "not yt-dlp".into() },
            UpdateError::Io { message: "disk".into() },
            UpdateError::Other { message: "other".into() },
        ];
        let mut keys = std::collections::HashSet::new();
        for err in &all {
            assert!(keys.insert(err.key()), "duplicate key {}", err.key());
            assert!(!err.sentence().is_empty(), "no sentence for {}", err.key());
            assert!(!err.to_string().is_empty(), "no display for {}", err.key());
        }
    }

    #[test]
    fn update_error_wire_tag_matches_its_key() {
        let cases = [
            (UpdateError::Timeout, "timeout"),
            (UpdateError::Connection, "connection"),
            (UpdateError::ChecksumMalformed, "checksumMalformed"),
            (UpdateError::ChecksumUnavailable, "checksumUnavailable"),
        ];
        for (err, key) in cases {
            let value = serde_json::to_value(&err).unwrap();
            assert_eq!(value["error"], key, "{err:?}");
        }
        let value = serde_json::to_value(UpdateError::ChecksumMissing {
            asset: "yt-dlp_linux".into(),
        })
        .unwrap();
        assert_eq!(value["error"], "checksumMissing");
        assert_eq!(value["asset"], "yt-dlp_linux");
    }

    #[test]
    fn only_timeout_and_connection_are_transient() {
        assert!(UpdateError::Timeout.is_transient());
        assert!(UpdateError::Connection.is_transient());
        assert!(!UpdateError::ChecksumMismatch { expected: "a".into(), actual: "b".into() }.is_transient());
        assert!(!UpdateError::ChecksumMissing { asset: "yt-dlp_linux".into() }.is_transient());
        assert!(!UpdateError::ChecksumMalformed.is_transient());
        assert!(!UpdateError::ChecksumUnavailable.is_transient());
        assert!(!UpdateError::HttpStatus { status: 503 }.is_transient());
        assert!(!UpdateError::Other { message: "x".into() }.is_transient());
        // the transient sentences carry a retry hint
        assert!(UpdateError::Timeout.sentence().contains("try again"));
        assert!(UpdateError::Connection.sentence().contains("try again"));
    }

    #[test]
    fn transient_io_kinds_classify_as_connection_and_timeout() {
        let timed_out = std::io::Error::new(std::io::ErrorKind::TimedOut, "slow");
        assert_eq!(classify_update_io(&timed_out), UpdateError::Timeout);
        for kind in [
            std::io::ErrorKind::ConnectionRefused,
            std::io::ErrorKind::ConnectionReset,
            std::io::ErrorKind::ConnectionAborted,
            std::io::ErrorKind::UnexpectedEof,
        ] {
            let err = std::io::Error::new(kind, "dropped");
            assert_eq!(classify_update_io(&err), UpdateError::Connection, "{kind:?}");
        }
        let disk = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "denied");
        assert!(matches!(classify_update_io(&disk), UpdateError::Io { .. }));
    }
}
