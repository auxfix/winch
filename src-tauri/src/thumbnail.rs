//! V-2: remote thumbnails load through exactly ONE allowlisted mechanism —
//! this command. The webview's CSP allows no remote `img-src`; the
//! frontend asks `fetch_thumbnail`, which checks the URL's host against
//! the first-class platforms' thumbnail hosts (YouTube, Instagram, VK,
//! Rutube), fetches it over https, and answers with a `data:` URL the
//! CSP accepts. No other remote load path exists or is planned: preview
//! (PR 6) and history (PR 9) both go through here.

/// Hosts (or `*.suffix` entries) whose images may be fetched. Everything
/// else is refused before any request is made.
const ALLOWED_HOST_SUFFIXES: &[&str] = &[
    // YouTube video thumbnails and channel avatars (i.ytimg.com,
    // i9.ytimg.com, … all live one label under ytimg.com)
    "ytimg.com",
    "yt3.ggpht.com",
    "yt3.googleusercontent.com",
    // Instagram media CDN (scontent.*.cdninstagram.com / *.fbcdn.net)
    "cdninstagram.com",
    "fbcdn.net",
    // VK media (sun9-*.userapi.com and friends)
    "userapi.com",
    // Rutube preview images (pic.rutubelist.ru; pic.rtbcdn.ru is the CDN
    // host rutube pages actually embed)
    "rutubelist.ru",
    "pic.rtbcdn.ru",
];

/// Refuse oversized payloads before they reach the webview. Also the cap
/// for the cached-thumbnail reads (`history::load_thumb_data_url`).
pub(crate) const MAX_BYTES: usize = 3 * 1024 * 1024;
const TIMEOUT_SECS: u64 = 10;

/// The https host of `raw`, or `None` when the URL is not a plain
/// https URL (no other scheme, no userinfo, no port tricks).
fn https_host(raw: &str) -> Option<String> {
    let rest = raw.strip_prefix("https://")?;
    if rest.contains('@') {
        return None; // userinfo belongs to credentials, never thumbnails
    }
    let host_port = rest.split(['/', '?', '#']).next()?;
    let host = host_port.rsplit_once(':').map_or(host_port, |(h, _)| h);
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    (!host.is_empty()).then_some(host)
}

/// One label or subdomain chain under an allowlist entry: exact match, or
/// a proper subdomain of an entry (`*.suffix` semantics — `a.b.c` is
/// allowed by entry `b.c`, but `b.c`-in-`evilsite.com/b.c` is not because
/// the comparison is whole-label).
pub fn host_allowed(host: &str) -> bool {
    ALLOWED_HOST_SUFFIXES.iter().any(|entry| {
        host == *entry || host.ends_with(&format!(".{entry}"))
    })
}

/// Minimal standard-base64 encoder (alphabet + padding). Thumbnails are
/// small, so the O(n²)-free windowed implementation below is plenty; a
/// `base64` dependency would buy nothing the app does not already have.
fn base64(data: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        out.push(ALPHABET[(n >> 18) as usize & 63] as char);
        out.push(ALPHABET[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { ALPHABET[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { ALPHABET[n as usize & 63] as char } else { '=' });
    }
    out
}

/// Fetch one thumbnail URL and answer with its raw bytes, or the reason
/// it was refused. THE allowlisted door (V-2, rule 17): https only, host
/// allowlist, size cap. `fetch` wraps this into a `data:` URL for the
/// webview; the history thumbnail cache (PR 9) calls it directly. Runs on
/// the blocking thread pool — this is I/O and must never sit on the main
/// thread (U-7, rule 4).
pub async fn fetch_bytes(url: &str) -> Result<(String, Vec<u8>), String> {
    let Some(host) = https_host(url) else {
        return Err("not_https_url".into());
    };
    if !host_allowed(&host) {
        return Err("host_not_allowed".into());
    }
    let url = url.to_string();
    tauri::async_runtime::spawn_blocking(move || {
        let client = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(TIMEOUT_SECS))
            .build()
            .map_err(|e| e.to_string())?;
        let response = client.get(&url).send().map_err(|e| e.to_string())?;
        let status = response.status();
        if !status.is_success() {
            return Err(format!("http_{status}"));
        }
        let content_type = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        if !content_type.starts_with("image/") {
            return Err("not_an_image".into());
        }
        let bytes = response.bytes().map_err(|e| e.to_string())?;
        if bytes.len() > MAX_BYTES {
            return Err("too_large".into());
        }
        Ok((content_type, bytes.to_vec()))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Fetch one thumbnail URL and answer with a `data:` URL, or the reason
/// it was refused.
pub async fn fetch(url: &str) -> Result<String, String> {
    let (content_type, bytes) = fetch_bytes(url).await?;
    Ok(format!("data:{content_type};base64,{}", base64(&bytes)))
}

/// The mime of an image payload by magic bytes. The thumbnail cache stores
/// the raw bytes under `thumbnails/<id>` with no extension and no recorded
/// content type, so a read needs to sniff; an unrecognized payload falls
/// back to PNG — a wrong guess at worst renders the row's placeholder via
/// the `<img>` error path.
pub(crate) fn image_mime(bytes: &[u8]) -> &'static str {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        "image/png"
    } else if bytes.starts_with(&[0xFF, 0xD8]) {
        "image/jpeg"
    } else if bytes.starts_with(b"GIF8") {
        "image/gif"
    } else if bytes.len() > 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        "image/webp"
    } else {
        "image/png"
    }
}

/// Wrap raw image bytes as a `data:` URL for the webview (the CSP allows
/// neither local files nor remote hosts — this is the only door, V-2).
pub(crate) fn data_url(bytes: &[u8]) -> String {
    format!("data:{};base64,{}", image_mime(bytes), base64(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allowlist_matches_first_class_platform_hosts() {
        for host in [
            "i.ytimg.com",
            "i9.ytimg.com",
            "yt3.ggpht.com",
            "yt3.googleusercontent.com",
            "scontent.cdninstagram.com",
            "scontent-arn2-1.cdninstagram.com",
            "scontent.cdninstagram.com",
            "scontent.xx.fbcdn.net",
            "sun9-12.userapi.com",
            "sun1-99.userapi.com",
            "pic.rutubelist.ru",
            "pic.rtbcdn.ru",
        ] {
            assert!(host_allowed(host), "{host} must be allowed");
        }
    }

    #[test]
    fn allowlist_rejects_lookalikes_and_other_hosts() {
        for host in [
            "evilytimg.com",           // no dot boundary
            "i.ytimg.com.evil.test",   // suffix inside a longer name
            "userapi.com.evil.test",
            "example.com",
            "i.imgyield.com",
            "rtbcdn.ru",                // only the pic. subdomain is allowed
            "pic.rtbcdn.ru.evil.example", // suffix inside a longer name
        ] {
            assert!(!host_allowed(host), "{host} must be refused");
        }
    }

    #[test]
    fn only_plain_https_urls_have_hosts() {
        assert_eq!(https_host("https://I.YTImg.com/x.jpg").as_deref(), Some("i.ytimg.com"));
        assert_eq!(https_host("https://i.ytimg.com:443/x.jpg").as_deref(), Some("i.ytimg.com"));
        assert_eq!(https_host("http://i.ytimg.com/x.jpg"), None);
        assert_eq!(https_host("https://user:pw@i.ytimg.com/x.jpg"), None);
        assert_eq!(https_host("file:///etc/passwd"), None);
        assert_eq!(https_host("https://"), None);
    }

    #[test]
    fn base64_matches_the_standard_vectors() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    }
}
