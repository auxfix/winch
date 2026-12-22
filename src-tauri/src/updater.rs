//! "Update engine": fetch the latest **nightly** yt-dlp release for the
//! running OS into app-data, which `engine::resolve_engine` then prefers.
//! X-3: with a global proxy configured the fetch goes through it; without
//! one it connects directly, as before.
//!
//! #80: a downloaded engine is activated only when its SHA-256 matches the
//! row for the asset in the same release's `SHA2-256SUMS`. That proves
//! **integrity** against the publisher's list — the bytes are exactly what
//! yt-dlp published next to the asset — not **publisher authenticity**:
//! whoever controls the GitHub release controls both files. Signed releases
//! and key pinning are out of scope (the `.sig` assets are not checked).
//!
//! #81: every request has a connect timeout, an overall timeout and a byte
//! cap, so a stalled or trickling server ends in a localised failure within
//! a bounded time instead of leaving the button busy.

use std::io::{Read, Write};
use std::time::{Duration, Instant};

use serde::Deserialize;

use crate::errors::{classify_update_io, classify_update_request, UpdateError};

pub const NIGHTLY_LATEST_URL: &str =
    "https://api.github.com/repos/yt-dlp/yt-dlp-nightly-builds/releases/latest";

/// The asset name of the checksum list in every nightly release.
pub const SUMS_ASSET: &str = "SHA2-256SUMS";

/// #81: the network bounds. The connect phase is capped separately; every
/// request has an overall timeout (small text requests vs the engine
/// binary) and the body read has a byte cap.
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
pub const METADATA_TIMEOUT: Duration = Duration::from_secs(30);
pub const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(300);
pub const MAX_METADATA_BYTES: u64 = 8 * 1024 * 1024;
pub const MAX_SUMS_BYTES: u64 = 1024 * 1024;
pub const MAX_ENGINE_BYTES: u64 = 512 * 1024 * 1024;

pub fn latest_url() -> &'static str {
    NIGHTLY_LATEST_URL
}

/// A blocking reqwest client, optionally bound to a proxy address (already
/// validated by `proxy::validate` at save time). The build keeps
/// `default-features = false` with the `default-tls` TLS backend; the
/// `socks` feature covers socks5/socks5h addresses.
///
/// #81: the client carries the connect timeout and a default overall
/// timeout; the engine download overrides the latter per request with
/// [`DOWNLOAD_TIMEOUT`].
pub fn blocking_client(proxy: Option<&str>) -> Result<reqwest::blocking::Client, String> {
    client_with(proxy, CONNECT_TIMEOUT, METADATA_TIMEOUT)
}

fn client_with(
    proxy: Option<&str>,
    connect_timeout: Duration,
    request_timeout: Duration,
) -> Result<reqwest::blocking::Client, String> {
    let mut builder = reqwest::blocking::Client::builder()
        .user_agent("winch")
        .connect_timeout(connect_timeout)
        .timeout(request_timeout);
    if let Some(addr) = proxy {
        builder = builder.proxy(reqwest::Proxy::all(addr).map_err(|e| e.to_string())?);
    }
    builder.build().map_err(|e| e.to_string())
}

/// The release asset for a given target OS.
pub fn asset_name(os: &str) -> Option<&'static str> {
    match os {
        "linux" => Some("yt-dlp_linux"),
        "windows" => Some("yt-dlp.exe"),
        _ => None,
    }
}

#[derive(Debug, PartialEq, Deserialize)]
pub struct Asset {
    pub name: String,
    #[serde(rename = "browser_download_url")]
    pub url: String,
}

#[derive(Debug, PartialEq)]
pub struct PickedAsset {
    pub tag: String,
    /// Release asset name — the row key in `SHA2-256SUMS`.
    pub asset: String,
    pub url: String,
    /// `SHA2-256SUMS` from the same release; `None` means the release
    /// publishes none and the update must be refused.
    pub sums_url: Option<String>,
}

/// Pick the download URL for `os` out of a GitHub latest-release JSON, plus
/// the checksum list from the same release.
pub fn pick_asset(json: &str, os: &str) -> Option<PickedAsset> {
    let value: serde_json::Value = serde_json::from_str(json).ok()?;
    let tag = value.get("tag_name")?.as_str()?.to_string();
    let name = asset_name(os)?;
    let assets: Vec<Asset> = serde_json::from_value(value.get("assets")?.clone()).ok()?;
    let url = assets.iter().find(|a| a.name == name)?.url.clone();
    let sums_url = assets
        .iter()
        .find(|a| a.name == SUMS_ASSET)
        .map(|a| a.url.clone());
    Some(PickedAsset { tag, asset: name.to_string(), url, sums_url })
}

// --- #80: SHA2-256SUMS verification -----------------------------------------

/// Select the published SHA-256 digest for `asset` from a `SHA2-256SUMS`
/// text. The format is `sha256sum`'s: `<64 hex digits><whitespace>[*]<file
/// name>` per line. Every non-empty line must parse — a garbage line makes
/// the whole file malformed instead of being skipped — and conflicting
/// duplicate rows for the same asset are refused.
pub fn checksum_for(sums_text: &str, asset: &str) -> Result<String, UpdateError> {
    let mut found: Option<String> = None;
    let mut rows = 0usize;
    for line in sums_text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut split = line.splitn(2, char::is_whitespace);
        let digest = split.next().unwrap_or("");
        let rest = split.next().unwrap_or("").trim_start();
        let name = rest.strip_prefix('*').unwrap_or(rest).trim_end();
        if digest.len() != 64 || !digest.bytes().all(|b| b.is_ascii_hexdigit()) || name.is_empty() {
            return Err(UpdateError::ChecksumMalformed);
        }
        rows += 1;
        if name == asset {
            let digest = digest.to_ascii_lowercase();
            match &found {
                Some(prev) if prev != &digest => return Err(UpdateError::ChecksumMalformed),
                Some(_) => {}
                None => found = Some(digest),
            }
        }
    }
    if rows == 0 {
        return Err(UpdateError::ChecksumMalformed);
    }
    found.ok_or_else(|| UpdateError::ChecksumMissing { asset: asset.to_string() })
}

/// #80: pure comparison of two SHA-256 digests (hex, case-insensitive).
/// Anything that is not a 64-digit hex string is a mismatch, never a panic.
pub fn checksums_match(expected: &str, actual: &str) -> bool {
    let hex64 = |s: &str| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit());
    hex64(expected) && hex64(actual) && expected.eq_ignore_ascii_case(actual)
}

/// SHA-256 of a file as lowercase hex.
pub fn sha256_file(path: &std::path::Path) -> Result<String, UpdateError> {
    use sha2::{Digest, Sha256};
    let io_err = |e: std::io::Error| UpdateError::Io { message: e.to_string() };
    let mut file = std::fs::File::open(path).map_err(io_err)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf).map_err(io_err)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    Ok(out)
}

/// #80: verify the downloaded `.part` file against the published sums, run
/// the caller's check (the engine probe), then atomically rename it onto
/// `dest`. Every refusal removes `.part` and leaves `dest` — the previous
/// engine — untouched.
pub fn verify_and_install(
    part: &std::path::Path,
    dest: &std::path::Path,
    asset: &str,
    sums_text: &str,
    verify: impl FnOnce(&std::path::Path) -> Result<(), UpdateError>,
) -> Result<(), UpdateError> {
    let result = (|| -> Result<(), UpdateError> {
        let expected = checksum_for(sums_text, asset)?;
        let actual = sha256_file(part)?;
        if !checksums_match(&expected, &actual) {
            return Err(UpdateError::ChecksumMismatch { expected, actual });
        }
        verify(part)?;
        std::fs::rename(part, dest).map_err(|e| UpdateError::Io { message: e.to_string() })
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(part);
    }
    result
}

// --- #81: bounded network operations -----------------------------------------

/// GET a small text body with an overall timeout and a byte cap.
fn fetch_text(
    client: &reqwest::blocking::Client,
    url: &str,
    timeout: Duration,
    max_bytes: u64,
) -> Result<String, UpdateError> {
    let mut resp = client
        .get(url)
        .timeout(timeout)
        .send()
        .map_err(|e| classify_update_request(&e))?;
    if !resp.status().is_success() {
        return Err(UpdateError::HttpStatus { status: resp.status().as_u16() });
    }
    if let Some(len) = resp.content_length()
        && len > max_bytes
    {
        return Err(UpdateError::Other {
            message: format!("response too large ({len} bytes)"),
        });
    }
    let started = Instant::now();
    let mut body: Vec<u8> = Vec::new();
    let mut chunk = [0u8; 16 * 1024];
    loop {
        if started.elapsed() >= timeout {
            return Err(UpdateError::Timeout);
        }
        let n = resp.read(&mut chunk).map_err(|e| classify_update_io(&e))?;
        if n == 0 {
            break;
        }
        if (body.len() as u64) + (n as u64) > max_bytes {
            return Err(UpdateError::Other {
                message: format!("response exceeded {max_bytes} bytes"),
            });
        }
        body.extend_from_slice(&chunk[..n]);
    }
    String::from_utf8(body)
        .map_err(|_| UpdateError::Other { message: "response was not valid UTF-8".to_string() })
}

/// The nightly latest-release JSON (metadata timeout, bounded body).
pub fn fetch_release_json(client: &reqwest::blocking::Client) -> Result<String, UpdateError> {
    fetch_text(client, latest_url(), METADATA_TIMEOUT, MAX_METADATA_BYTES)
}

/// Fetch `SHA2-256SUMS` from the release the chosen asset belongs to.
pub fn fetch_sums(client: &reqwest::blocking::Client, url: &str) -> Result<String, UpdateError> {
    fetch_text(client, url, METADATA_TIMEOUT, MAX_SUMS_BYTES)
}

/// Download `url` into `dest.part` under the download timeout and byte cap,
/// then verify it against `sums_text` and `verify` before the atomic rename
/// onto `dest`. A partial, corrupt, tampered or wrong download never
/// replaces a working engine — and since `resolve_engine` prefers app-data
/// over the bundled copy, a bad write there would poison every subsequent
/// download. Every failure path removes `.part`.
pub fn download_engine(
    client: &reqwest::blocking::Client,
    url: &str,
    dest: &std::path::Path,
    asset: &str,
    sums_text: &str,
    verify: impl FnOnce(&std::path::Path) -> Result<(), UpdateError>,
) -> Result<(), UpdateError> {
    download_engine_with(
        client,
        url,
        dest,
        asset,
        sums_text,
        DOWNLOAD_TIMEOUT,
        MAX_ENGINE_BYTES,
        verify,
    )
}

#[allow(clippy::too_many_arguments)]
fn download_engine_with(
    client: &reqwest::blocking::Client,
    url: &str,
    dest: &std::path::Path,
    asset: &str,
    sums_text: &str,
    timeout: Duration,
    max_bytes: u64,
    verify: impl FnOnce(&std::path::Path) -> Result<(), UpdateError>,
) -> Result<(), UpdateError> {
    // refuse a missing row or a malformed checksum list before spending a
    // download on it
    checksum_for(sums_text, asset)?;
    let part = part_path(dest);
    let result = (|| -> Result<(), UpdateError> {
        let started = Instant::now();
        let mut resp = client
            .get(url)
            .timeout(timeout)
            .send()
            .map_err(|e| classify_update_request(&e))?;
        if !resp.status().is_success() {
            return Err(UpdateError::HttpStatus { status: resp.status().as_u16() });
        }
        if let Some(parent) = part.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| UpdateError::Io { message: e.to_string() })?;
        }
        let mut file =
            std::fs::File::create(&part).map_err(|e| UpdateError::Io { message: e.to_string() })?;
        let mut buf = [0u8; 64 * 1024];
        let mut total: u64 = 0;
        loop {
            if started.elapsed() >= timeout {
                return Err(UpdateError::Timeout);
            }
            let n = resp.read(&mut buf).map_err(|e| classify_update_io(&e))?;
            if n == 0 {
                break;
            }
            total += n as u64;
            if total > max_bytes {
                return Err(UpdateError::Other {
                    message: format!("engine download exceeded {max_bytes} bytes"),
                });
            }
            file.write_all(&buf[..n])
                .map_err(|e| UpdateError::Io { message: e.to_string() })?;
        }
        drop(file);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = std::fs::metadata(&part)
                .map_err(|e| UpdateError::Io { message: e.to_string() })?
                .permissions();
            perms.set_mode(0o755);
            std::fs::set_permissions(&part, perms)
                .map_err(|e| UpdateError::Io { message: e.to_string() })?;
        }
        // checksum, probe, rename; removes `.part` on any refusal
        verify_and_install(&part, dest, asset, sums_text, verify)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    result
}

/// `yt-dlp` → `yt-dlp.part`, `yt-dlp.exe` → `yt-dlp.exe.part`
fn part_path(dest: &std::path::Path) -> std::path::PathBuf {
    let mut name = dest
        .file_name()
        .map(|n| n.to_owned())
        .unwrap_or_else(|| std::ffi::OsString::from("engine"));
    name.push(".part");
    dest.with_file_name(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    #[test]
    fn linux_asset_url() {
        assert_eq!(asset_name("linux"), Some("yt-dlp_linux"));
    }

    #[test]
    fn windows_asset_url() {
        assert_eq!(asset_name("windows"), Some("yt-dlp.exe"));
    }

    #[test]
    fn unknown_os_has_no_asset() {
        assert!(asset_name("templeos").is_none());
    }

    #[test]
    fn nightly_api_url() {
        assert_eq!(
            latest_url(),
            "https://api.github.com/repos/yt-dlp/yt-dlp-nightly-builds/releases/latest"
        );
    }

    const JSON_FIXTURE: &str = r#"{
      "tag_name": "2025.06.15.232803",
      "assets": [
        { "name": "SHA2-256SUMS", "browser_download_url": "https://example/SHA2-256SUMS" },
        { "name": "yt-dlp", "browser_download_url": "https://example/yt-dlp" },
        { "name": "yt-dlp_linux", "browser_download_url": "https://example/yt-dlp_linux" },
        { "name": "yt-dlp.exe", "browser_download_url": "https://example/yt-dlp.exe" }
      ]
    }"#;

    #[test]
    fn parses_linux_download_url() {
        let pick = pick_asset(JSON_FIXTURE, "linux").unwrap();
        assert_eq!(pick.tag, "2025.06.15.232803");
        assert_eq!(pick.asset, "yt-dlp_linux");
        assert_eq!(pick.url, "https://example/yt-dlp_linux");
        assert_eq!(pick.sums_url.as_deref(), Some("https://example/SHA2-256SUMS"));
    }

    #[test]
    fn parses_windows_download_url() {
        let pick = pick_asset(JSON_FIXTURE, "windows").unwrap();
        assert_eq!(pick.asset, "yt-dlp.exe");
        assert_eq!(pick.url, "https://example/yt-dlp.exe");
        assert_eq!(pick.sums_url.as_deref(), Some("https://example/SHA2-256SUMS"));
    }

    #[test]
    fn release_without_sums_has_no_sums_url() {
        let json = r#"{
          "tag_name": "2025.06.15.232803",
          "assets": [
            { "name": "yt-dlp_linux", "browser_download_url": "https://example/yt-dlp_linux" }
          ]
        }"#;
        let pick = pick_asset(json, "linux").unwrap();
        assert_eq!(pick.sums_url, None);
    }

    #[test]
    fn missing_asset_is_none() {
        assert!(pick_asset(JSON_FIXTURE, "templeos").is_none());
        assert!(pick_asset("not json", "linux").is_none());
    }

    #[test]
    fn part_path_keeps_extension_and_appends_part() {
        assert_eq!(
            part_path(std::path::Path::new("/data/yt-dlp")),
            std::path::PathBuf::from("/data/yt-dlp.part")
        );
        assert_eq!(
            part_path(std::path::Path::new("/data/yt-dlp.exe")),
            std::path::PathBuf::from("/data/yt-dlp.exe.part")
        );
    }

    // --- X-3: the proxy reaches the updater's client --------------------------

    #[test]
    fn client_builds_direct_and_with_a_proxy() {
        assert!(blocking_client(None).is_ok());
        assert!(blocking_client(Some("socks5h://127.0.0.1:10808")).is_ok());
        assert!(blocking_client(Some("http://proxy.example:3128")).is_ok());
        // an unparseable address is rejected at build time
        assert!(blocking_client(Some("not a url at all")).is_err());
    }

    // --- #80: SHA2-256SUMS parsing and comparison (fixture sums, no network) --

    // real rows from the yt-dlp nightly SHA2-256SUMS (2026-12-18 build)
    const SUMS_FIXTURE: &str = "\
b43bcfe4fd430f7439fb9ad2bc01d5d0ea70846683166c22a9ccf5603f880d3b  yt-dlp
a43298ed80e0b3217a8a67a8e2d71a9672075d6c23b48435f8a62a14d1253134  yt-dlp.exe
518a0e9b76f047eb12c4a08446e56a9c9e8ab8e1d277ec1e0fba635e54eb651f  yt-dlp_linux
a0ef3577f302b383eb9f05843118c04cd62adf8720d671d1b5bb5c7b4f2b4b72  yt-dlp_macos
";

    // sha256 of "hello\n"
    const HELLO_DIGEST: &str = "5891b5b522d5df086d0ff0b110fbd9d21bb4fc7163af34d08286a2e846f6be03";

    #[test]
    fn selects_the_row_for_the_asset() {
        assert_eq!(
            checksum_for(SUMS_FIXTURE, "yt-dlp_linux").unwrap(),
            "518a0e9b76f047eb12c4a08446e56a9c9e8ab8e1d277ec1e0fba635e54eb651f"
        );
        assert_eq!(
            checksum_for(SUMS_FIXTURE, "yt-dlp.exe").unwrap(),
            "a43298ed80e0b3217a8a67a8e2d71a9672075d6c23b48435f8a62a14d1253134"
        );
    }

    #[test]
    fn sums_parsing_accepts_uppercase_crlf_and_binary_marker() {
        let sums = format!(
            "\r\n{} *yt-dlp.exe\r\n\r\n{}  yt-dlp_linux\r\n",
            HELLO_DIGEST.to_uppercase(),
            HELLO_DIGEST
        );
        assert_eq!(checksum_for(&sums, "yt-dlp.exe").unwrap(), HELLO_DIGEST);
        assert_eq!(checksum_for(&sums, "yt-dlp_linux").unwrap(), HELLO_DIGEST);
    }

    #[test]
    fn missing_row_is_reported_as_checksum_missing() {
        let got = checksum_for(SUMS_FIXTURE, "yt-dlp_arm64.exe").unwrap_err();
        assert_eq!(
            got,
            UpdateError::ChecksumMissing { asset: "yt-dlp_arm64.exe".into() }
        );
    }

    #[test]
    fn malformed_sums_are_refused() {
        let bad = [
            "",
            "   \n\n",
            "not a checksum file",
            // digest too short
            "5891b5b522d5df086d0ff0b110fbd9d21bb4fc7163af34d08286a2e846f6be0  yt-dlp_linux",
            // non-hex digest
            "zzzzb5b522d5df086d0ff0b110fbd9d21bb4fc7163af34d08286a2e846f6be03  yt-dlp_linux",
            // digest with no file name
            "5891b5b522d5df086d0ff0b110fbd9d21bb4fc7163af34d08286a2e846f6be03",
            // one valid row plus one garbage line: the whole file is refused
            "5891b5b522d5df086d0ff0b110fbd9d21bb4fc7163af34d08286a2e846f6be03  yt-dlp_linux\ngarbage\n",
        ];
        for sums in bad {
            assert_eq!(
                checksum_for(sums, "yt-dlp_linux"),
                Err(UpdateError::ChecksumMalformed),
                "sums: {sums:?}"
            );
        }
        // conflicting duplicate rows for the same asset are malformed too
        let dup = format!("{HELLO_DIGEST}  yt-dlp_linux\n{}  yt-dlp_linux\n", "0".repeat(64));
        assert_eq!(checksum_for(&dup, "yt-dlp_linux"), Err(UpdateError::ChecksumMalformed));
    }

    #[test]
    fn checksum_comparison_is_case_insensitive_and_strict() {
        assert!(checksums_match(HELLO_DIGEST, HELLO_DIGEST));
        assert!(checksums_match(HELLO_DIGEST, &HELLO_DIGEST.to_uppercase()));
        assert!(checksums_match(&HELLO_DIGEST.to_uppercase(), HELLO_DIGEST));
        assert!(!checksums_match(HELLO_DIGEST, &"0".repeat(64)));
        assert!(!checksums_match(HELLO_DIGEST, "short"));
        assert!(!checksums_match("short", HELLO_DIGEST));
        assert!(!checksums_match(&"z".repeat(64), &"z".repeat(64)));
        assert!(!checksums_match("", ""));
    }

    #[test]
    fn sha256_file_matches_a_known_digest() {
        let dir = temp_dir("sha256");
        let file = dir.join("hello.bin");
        std::fs::write(&file, b"hello\n").unwrap();
        assert_eq!(sha256_file(&file).unwrap(), HELLO_DIGEST);
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "winch_updater_test_{}_{}",
            tag,
            std::process::id()
        ));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn sums_for(asset: &str, digest: &str) -> String {
        format!("{digest}  {asset}\n")
    }

    #[test]
    fn matching_checksum_installs_and_replaces_the_previous_engine() {
        let dir = temp_dir("install");
        let dest = dir.join("yt-dlp");
        let part = dir.join("yt-dlp.part");
        std::fs::write(&dest, b"old-engine").unwrap();
        std::fs::write(&part, b"hello\n").unwrap();
        verify_and_install(
            &part,
            &dest,
            "yt-dlp_linux",
            &sums_for("yt-dlp_linux", HELLO_DIGEST),
            |_| Ok(()),
        )
        .unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), b"hello\n");
        assert!(!part.exists(), ".part is renamed onto dest");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn wrong_checksum_keeps_the_previous_engine_and_removes_part() {
        let dir = temp_dir("mismatch");
        let dest = dir.join("yt-dlp");
        let part = dir.join("yt-dlp.part");
        std::fs::write(&dest, b"old-engine").unwrap();
        std::fs::write(&part, b"hello\n").unwrap();
        let got = verify_and_install(
            &part,
            &dest,
            "yt-dlp_linux",
            &sums_for("yt-dlp_linux", &"0".repeat(64)),
            |_| Ok(()),
        )
        .unwrap_err();
        assert!(matches!(got, UpdateError::ChecksumMismatch { .. }), "{got:?}");
        assert_eq!(std::fs::read(&dest).unwrap(), b"old-engine");
        assert!(!part.exists(), ".part must be removed");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_row_keeps_the_previous_engine_and_removes_part() {
        let dir = temp_dir("missing-row");
        let dest = dir.join("yt-dlp");
        let part = dir.join("yt-dlp.part");
        std::fs::write(&dest, b"old-engine").unwrap();
        std::fs::write(&part, b"hello\n").unwrap();
        let got = verify_and_install(
            &part,
            &dest,
            "yt-dlp_linux",
            &sums_for("yt-dlp.exe", HELLO_DIGEST),
            |_| Ok(()),
        )
        .unwrap_err();
        assert_eq!(got, UpdateError::ChecksumMissing { asset: "yt-dlp_linux".into() });
        assert_eq!(std::fs::read(&dest).unwrap(), b"old-engine");
        assert!(!part.exists(), ".part must be removed");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn malformed_sums_keep_the_previous_engine_and_remove_part() {
        let dir = temp_dir("malformed");
        let dest = dir.join("yt-dlp");
        let part = dir.join("yt-dlp.part");
        std::fs::write(&dest, b"old-engine").unwrap();
        std::fs::write(&part, b"hello\n").unwrap();
        let got = verify_and_install(
            &part,
            &dest,
            "yt-dlp_linux",
            "<html>rate limited</html>",
            |_| Ok(()),
        )
        .unwrap_err();
        assert_eq!(got, UpdateError::ChecksumMalformed);
        assert_eq!(std::fs::read(&dest).unwrap(), b"old-engine");
        assert!(!part.exists(), ".part must be removed");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn failed_engine_probe_keeps_the_previous_engine_and_removes_part() {
        let dir = temp_dir("probe");
        let dest = dir.join("yt-dlp");
        let part = dir.join("yt-dlp.part");
        std::fs::write(&dest, b"old-engine").unwrap();
        std::fs::write(&part, b"hello\n").unwrap();
        let got = verify_and_install(
            &part,
            &dest,
            "yt-dlp_linux",
            &sums_for("yt-dlp_linux", HELLO_DIGEST),
            |_| {
                Err(UpdateError::VerificationFailed {
                    message: "not yt-dlp".into(),
                })
            },
        )
        .unwrap_err();
        assert!(matches!(got, UpdateError::VerificationFailed { .. }), "{got:?}");
        assert_eq!(std::fs::read(&dest).unwrap(), b"old-engine");
        assert!(!part.exists(), ".part must be removed");
        let _ = std::fs::remove_dir_all(&dir);
    }

    // --- #81: bounded network operations (local listeners only) ---------------

    /// A local TCP listener that accepts connections and never writes a
    /// response — the stalled update server.
    struct StalledServer {
        url: String,
        stop: Arc<AtomicBool>,
        handle: Option<std::thread::JoinHandle<()>>,
    }

    impl StalledServer {
        fn start() -> StalledServer {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind stalled listener");
            let addr = listener.local_addr().expect("listener address");
            listener.set_nonblocking(true).expect("nonblocking listener");
            let stop = Arc::new(AtomicBool::new(false));
            let stop_thread = stop.clone();
            let handle = std::thread::spawn(move || {
                let mut held: Vec<std::net::TcpStream> = Vec::new();
                while !stop_thread.load(Ordering::Relaxed) {
                    match listener.accept() {
                        Ok((stream, _)) => held.push(stream),
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                            std::thread::sleep(Duration::from_millis(10));
                        }
                        Err(_) => break,
                    }
                }
                drop(held);
            });
            StalledServer {
                url: format!("http://{addr}/stall"),
                stop,
                handle: Some(handle),
            }
        }
    }

    impl Drop for StalledServer {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::Relaxed);
            if let Some(handle) = self.handle.take() {
                let _ = handle.join();
            }
        }
    }

    #[test]
    fn stalled_server_times_out_within_the_bound_and_keeps_the_engine() {
        let server = StalledServer::start();
        let dir = temp_dir("stalled");
        let dest = dir.join("yt-dlp");
        std::fs::write(&dest, b"old-engine").unwrap();
        let bound = Duration::from_millis(300);
        let client = client_with(None, bound, bound).expect("client");
        let started = Instant::now();
        let got = download_engine_with(
            &client,
            &server.url,
            &dest,
            "yt-dlp_linux",
            &sums_for("yt-dlp_linux", HELLO_DIGEST),
            bound,
            MAX_ENGINE_BYTES,
            |_| Ok(()),
        );
        let elapsed = started.elapsed();
        assert!(matches!(got, Err(UpdateError::Timeout)), "got {got:?}");
        assert!(elapsed < Duration::from_secs(5), "took {elapsed:?} with bound {bound:?}");
        assert_eq!(std::fs::read(&dest).unwrap(), b"old-engine");
        assert!(!part_path(&dest).exists(), ".part must be removed");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn stalled_metadata_request_times_out_within_the_bound() {
        let server = StalledServer::start();
        let bound = Duration::from_millis(300);
        let client = client_with(None, bound, bound).expect("client");
        let started = Instant::now();
        let got = fetch_text(&client, &server.url, bound, MAX_METADATA_BYTES);
        let elapsed = started.elapsed();
        assert!(matches!(got, Err(UpdateError::Timeout)), "got {got:?}");
        assert!(elapsed < Duration::from_secs(5), "took {elapsed:?} with bound {bound:?}");
    }

    /// A local listener that answers one request with `status_line` and
    /// `body`, then closes the connection.
    fn serve_once(status_line: &'static str, body: &'static str) -> (String, std::thread::JoinHandle<()>) {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind listener");
        let addr = listener.local_addr().expect("listener address");
        let handle = std::thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut buf = [0u8; 1024];
                let _ = stream.read(&mut buf);
                let response = format!(
                    "{status_line}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(response.as_bytes());
            }
        });
        (format!("http://{addr}/"), handle)
    }

    #[test]
    fn oversized_response_is_refused_by_the_byte_cap() {
        let body: &'static str = Box::leak("x".repeat(4096).into_boxed_str());
        let (url, handle) = serve_once("HTTP/1.1 200 OK", body);
        let client = client_with(None, Duration::from_secs(2), Duration::from_secs(2)).expect("client");
        let got = fetch_text(&client, &url, Duration::from_secs(2), 1024);
        assert!(matches!(got, Err(UpdateError::Other { .. })), "got {got:?}");
        handle.join().unwrap();
    }

    #[test]
    fn http_error_status_is_classified_as_http_status() {
        let (url, handle) = serve_once("HTTP/1.1 503 Service Unavailable", "");
        let client = client_with(None, Duration::from_secs(2), Duration::from_secs(2)).expect("client");
        let got = fetch_text(&client, &url, Duration::from_secs(2), MAX_SUMS_BYTES);
        assert_eq!(got, Err(UpdateError::HttpStatus { status: 503 }));
        handle.join().unwrap();
    }
}

// --- #24: release manifest update check -------------------------------------

/// The schema-1 release manifest on the `releases` branch; the button reads
/// ONLY this fixed URL, never the network in the background.
pub const RELEASE_MANIFEST_URL: &str =
    "https://raw.githubusercontent.com/auxfix/winch/releases/latest.json";

/// `v0.1.4` / `0.1.4` → numeric parts for ordering.
fn version_parts(version: &str) -> Vec<u64> {
    version
        .trim()
        .trim_start_matches('v')
        .split('.')
        .map(|p| p.trim().parse::<u64>().unwrap_or(0))
        .collect()
}

/// Whether `latest` is strictly newer than `current` (semver numeric order).
pub fn is_newer_version(latest: &str, current: &str) -> bool {
    let a = version_parts(latest);
    let b = version_parts(current);
    for i in 0..a.len().max(b.len()) {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        if x != y {
            return x > y;
        }
    }
    false
}

/// Extract `latest` from the schema-1 manifest JSON.
pub fn manifest_latest(json: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(json).ok()?;
    let latest = value.get("latest")?.as_str()?.trim();
    if latest.is_empty() {
        return None;
    }
    Some(latest.trim_start_matches('v').to_string())
}

#[cfg(test)]
mod version_tests {
    use super::*;

    #[test]
    fn compares_versions_numerically() {
        assert!(is_newer_version("v0.1.4", "0.1.3"));
        assert!(is_newer_version("0.2.0", "0.1.9"));
        assert!(!is_newer_version("0.1.4", "0.1.4"));
        assert!(!is_newer_version("0.1.3", "0.1.4"));
    }

    #[test]
    fn reads_latest_from_manifest() {
        let json = r#"{"schema":1,"latest":"v0.2.0","releases":[{"tag":"v0.2.0"}]}"#;
        assert_eq!(manifest_latest(json).as_deref(), Some("0.2.0"));
        assert_eq!(manifest_latest("{}"), None);
        assert_eq!(manifest_latest("not json"), None);
    }
}
