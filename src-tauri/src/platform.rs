//! Platform profiles and the pure, offline link pipeline (P-1…P-7):
//! `normalize` (trim → first http(s) link → default scheme → host check)
//! then `classify` (host → platform). No function here touches the network;
//! the classifier decides only the platform — single video vs playlist comes
//! from metadata later.
//!
//! Host shapes confirmed against the bundled engine with
//! `yt-dlp --list-extractors | grep -i -E 'youtube|instagram|vk|rutube'`
//! (read-only, 2026-12-11): `youtube` (watch pages), `YoutubeYtBe` (youtu.be),
//! `youtube:playlist`, `youtube:tab` (channel/@handle/c/user tabs),
//! `YoutubeLivestreamEmbed` (live/embed), `youtube:user`,
//! `youtube:music:search_url` (music.youtube.com), `youtube:clip`;
//! `Instagram` (post/reel/tv pages), `instagram:story` (/stories/),
//! `instagram:tag`, `instagram:user` (profiles — marked CURRENTLY BROKEN
//! upstream, hence the known-limitations note); `vk` (/video-<owner>_<id>
//! video pages), `vk:wallpost` (wall posts), `vk:uservideos`;
//! `rutube` (/video/<id>), `rutube:channel`, `rutube:playlist`,
//! `rutube:embed`, `rutube:movie`, `rutube:person`, `rutube:tags`.
//! Not visible in extractor names and kept from the assignment's P-3 table
//! without confirmation: youtube-nocookie.com, /shorts/ on YouTube,
//! vk.ru / vkvideo.ru, VK clips and /video?z=, Rutube /shorts/. Host matching
//! is host-only, so unconfirmed paths do not affect classification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    Youtube,
    Instagram,
    Vk,
    Rutube,
    Other,
}

/// One row per platform (P-2): adding a platform means adding a row here and
/// its tests — nothing else. Some fields are only consumed by later PRs
/// (per-platform cookies and the argv builder read them from PR 4/5 on); the
/// table-driven tests exercise every row today, so the fields are not dead.
#[allow(dead_code)]
pub struct Profile {
    pub platform: Platform,
    pub display_name: &'static str,
    /// Badge label shown next to the input (same string as the display name
    /// today; a separate field so the two can diverge later).
    pub badge: &'static str,
    /// Hosts this platform owns (exact match, or any subdomain of them).
    pub hosts: &'static [&'static str],
    /// Domains a login cookie for this platform must come from (used by the
    /// per-platform cookie flow of a later PR).
    pub cookie_domains: &'static [&'static str],
    pub login_expected: bool,
    /// P-7: `--impersonate chrome` stays on for every platform; it only
    /// becomes false here if verification shows it breaking one.
    pub impersonate: bool,
    pub known_limitations: &'static str,
    /// Anchor into the landing site's cookies guide.
    pub guide_anchor: &'static str,
}

pub const PROFILES: &[Profile] = &[
    Profile {
        platform: Platform::Youtube,
        display_name: "YouTube",
        badge: "YouTube",
        hosts: &["youtube.com", "youtu.be", "youtube-nocookie.com"],
        cookie_domains: &["youtube.com"],
        login_expected: false,
        impersonate: true,
        known_limitations: "Members-only and age-gated videos need a login; \
            live streams depend on the site's bot checks.",
        guide_anchor: "#youtube",
    },
    Profile {
        platform: Platform::Instagram,
        display_name: "Instagram",
        badge: "Instagram",
        hosts: &["instagram.com"],
        cookie_domains: &["instagram.com"],
        login_expected: true,
        impersonate: true,
        known_limitations: "Most Instagram content needs a login; profile \
            pages use an extractor the engine currently marks as broken.",
        guide_anchor: "#instagram",
    },
    Profile {
        platform: Platform::Vk,
        display_name: "VK",
        badge: "VK",
        hosts: &["vk.com", "vk.ru", "vkvideo.ru"],
        cookie_domains: &["vk.com", "vk.ru", "vkvideo.ru"],
        login_expected: true,
        impersonate: true,
        known_limitations: "Some clips and wall posts need a login; \
            availability can vary by region.",
        guide_anchor: "#vk",
    },
    Profile {
        platform: Platform::Rutube,
        display_name: "Rutube",
        badge: "Rutube",
        hosts: &["rutube.ru"],
        cookie_domains: &["rutube.ru"],
        login_expected: false,
        impersonate: true,
        known_limitations: "Rarely needs a login; some videos restrict \
            quality or embedding.",
        guide_anchor: "#rutube",
    },
    Profile {
        platform: Platform::Other,
        display_name: "Other site",
        badge: "Other",
        hosts: &[],
        cookie_domains: &[],
        login_expected: false,
        impersonate: true,
        known_limitations: "Every site yt-dlp supports is downloaded the \
            same way; site-specific fixes depend on engine updates.",
        guide_anchor: "#other",
    },
];

/// The profile row of a platform (PROFILES is total over the enum).
pub fn profile(platform: Platform) -> &'static Profile {
    PROFILES
        .iter()
        .find(|p| p.platform == platform)
        .expect("PROFILES covers every Platform")
}

pub const NOT_A_LINK: &str = "not a link";

/// P-4: trim; if the text contains a link among other words, the first
/// http(s) link wins; a missing scheme gets https://; no dot in the host is
/// the not-a-link error. Returns the normalized link.
pub fn normalize(input: &str) -> Result<String, &'static str> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(NOT_A_LINK);
    }
    let candidate = first_link(trimmed).unwrap_or(trimmed);
    host_of(candidate).ok_or(NOT_A_LINK)?;
    if has_scheme(candidate) {
        Ok(candidate.to_string())
    } else {
        Ok(format!("https://{candidate}"))
    }
}

/// P-3/P-5: normalize, then match the host case-insensitively, with or
/// without `www.` and `m.`, against the profile hosts. Anything unrecognized
/// is `Other` — an unknown site is never blocked (P-1).
pub fn classify(input: &str) -> Result<Platform, &'static str> {
    let normalized = normalize(input)?;
    let host = host_of(&normalized).ok_or(NOT_A_LINK)?;
    Ok(classify_host(&host))
}

/// P-6: the message for "the engine could not handle a link of platform X";
/// `None` for non-first-class platforms (PR 4's error classifier falls back
/// to its generic classification there and never shows this for Other).
/// Pure and tested now; wired into the error classifier in PR 4.
#[allow(dead_code)]
pub fn unsupported_message(platform: Platform) -> Option<String> {
    match platform {
        Platform::Other => None,
        p => Some(format!(
            "not supported for {} yet",
            profile(p).display_name
        )),
    }
}

/// First http(s) link in the text, up to the next whitespace (P-4). Byte
/// scanning is ASCII-safe: the matched prefixes are ASCII, so the slice
/// bounds never split a character.
fn first_link(text: &str) -> Option<&str> {
    let bytes = text.as_bytes();
    let lower = bytes.to_ascii_lowercase();
    let starts = |needle: &[u8]| {
        lower
            .windows(needle.len())
            .position(|w| w == needle)
    };
    let start = starts(b"https://")
        .into_iter()
        .chain(starts(b"http://"))
        .min()?;
    let end = bytes[start..]
        .iter()
        .position(|b| b.is_ascii_whitespace())
        .map(|i| start + i)
        .unwrap_or(bytes.len());
    Some(&text[start..end])
}

/// Whether the text starts with an http(s) scheme (case-insensitive).
fn has_scheme(text: &str) -> bool {
    let bytes = text.as_bytes();
    let prefix = |p: &[u8]| {
        bytes.len() > p.len() && bytes[..p.len()].eq_ignore_ascii_case(p)
    };
    prefix(b"http://") || prefix(b"https://")
}

/// The host of a URL-ish string, lowercased: empty, whitespace-bearing, or
/// dot-less hosts are the not-a-link error (P-4); userinfo and port are
/// stripped; hosts compare case-insensitively (P-5).
fn host_of(url: &str) -> Option<String> {
    let rest = if let Some(pos) = url.find("://") {
        url.get(pos + 3..)?
    } else {
        url
    };
    let authority_end = rest
        .find(['/', '?', '#'])
        .unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    // drop userinfo (user:pass@host) — inside the authority only, so an
    // '@' in the path (YouTube /@handle) does not break parsing
    let authority = match authority.split_once('@') {
        Some((_, r)) => r,
        None => authority,
    };
    let host = match authority.rsplit_once(':') {
        // port (or nothing) after the last colon; bare IPv6 has no dot and
        // is rejected below either way
        Some((h, _)) if !h.is_empty() => h,
        _ => authority,
    };
    if host.is_empty() || host.contains(char::is_whitespace) || !host.contains('.') {
        return None;
    }
    Some(host.to_ascii_lowercase())
}

fn classify_host(host: &str) -> Platform {
    // P-5: strip any number of leading www./m. before matching
    let mut host = host;
    while let Some(rest) = host
        .strip_prefix("www.")
        .or_else(|| host.strip_prefix("m."))
    {
        host = rest;
    }
    for p in PROFILES {
        if p.hosts
            .iter()
            .any(|h| host == *h || host.ends_with(&format!(".{h}")))
        {
            return p.platform;
        }
    }
    Platform::Other
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- normalize (P-4) --------------------------------------------------

    #[test]
    fn normalize_trims_surrounding_whitespace() {
        let cases = [
            ("  https://youtube.com/watch?v=1  ", "https://youtube.com/watch?v=1"),
            ("\tyoutu.be/abc\n", "https://youtu.be/abc"),
        ];
        for (input, want) in cases {
            assert_eq!(normalize(input), Ok(want.to_string()), "input: {input}");
        }
        assert_eq!(normalize("   "), Err(NOT_A_LINK));
        assert_eq!(normalize(""), Err(NOT_A_LINK));
    }

    #[test]
    fn normalize_takes_the_first_link_from_surrounding_words() {
        let cases = [
            (
                "check this out https://youtu.be/abc please",
                "https://youtu.be/abc",
            ),
            (
                "look http://vk.com/video-1_2 and also https://rutube.ru/video/x",
                "http://vk.com/video-1_2",
            ),
        ];
        for (input, want) in cases {
            assert_eq!(normalize(input), Ok(want.to_string()), "input: {input}");
        }
        // words without any link are not a link
        assert_eq!(normalize("no link in here"), Err(NOT_A_LINK));
    }

    #[test]
    fn normalize_adds_the_https_scheme() {
        let cases = [
            ("youtube.com/watch?v=x", "https://youtube.com/watch?v=x"),
            ("m.rutube.ru/video/abc", "https://m.rutube.ru/video/abc"),
            ("WWW.VK.COM/video-1_2", "https://WWW.VK.COM/video-1_2"),
        ];
        for (input, want) in cases {
            assert_eq!(normalize(input), Ok(want.to_string()), "input: {input}");
        }
        // no dot in the host → error, and no network call anywhere here
        assert_eq!(normalize("youtube"), Err(NOT_A_LINK));
        assert_eq!(normalize("localhost"), Err(NOT_A_LINK));
        assert_eq!(normalize("under the sea"), Err(NOT_A_LINK));
    }

    #[test]
    fn normalize_keeps_userinfo_and_port_out_of_the_host_check() {
        let cases = [
            ("https://user:pass@www.youtube.com/watch?v=1", true),
            ("https://vk.com:8443/video-1_2", true),
            ("https://198.51.100.9/x", true), // dotted quad has a dot
            ("https://[2001:db8::1]/x", false), // no dot in the bracket host
        ];
        for (input, want) in cases {
            assert_eq!(normalize(input).is_ok(), want, "input: {input}");
        }
    }

    // --- classify (P-3, P-5): every shape of the P-3 table ----------------

    #[test]
    fn youtube_shapes() {
        let cases = [
            "https://youtube.com/watch?v=abc",
            "https://www.youtube.com/watch?v=abc",
            "https://m.youtube.com/watch?v=abc",
            "https://music.youtube.com/watch?v=abc",
            "https://youtu.be/abc",
            "https://www.youtube-nocookie.com/embed/abc",
            "https://youtube.com/shorts/abc",
            "https://youtube.com/live/abc",
            "https://youtube.com/playlist?list=PL123",
            "https://youtube.com/@handle",
            "https://youtube.com/channel/UCabc",
            "https://youtube.com/c/somebody",
            "https://youtube.com/user/somebody",
            "https://youtube.com/embed/abc",
            "YOUTUBE.COM/watch?v=abc",
        ];
        for input in cases {
            assert_eq!(classify(input), Ok(Platform::Youtube), "input: {input}");
        }
    }

    #[test]
    fn instagram_shapes() {
        let cases = [
            "https://instagram.com/p/abc123",
            "https://www.instagram.com/reel/abc123",
            "https://m.instagram.com/stories/somebody/123",
            "https://instagram.com/tv/abc123",
            "https://instagram.com/somebody",
            "instagram.com/p/abc123",
        ];
        for input in cases {
            assert_eq!(classify(input), Ok(Platform::Instagram), "input: {input}");
        }
    }

    #[test]
    fn vk_shapes() {
        let cases = [
            "https://vk.com/video-123_456",
            "https://m.vk.com/video-123_456",
            "https://vk.com/video?z=video-123_456",
            "https://vk.com/video/playlist/1_2",
            "https://vk.com/wall-123_456",
            "https://vk.com/clip/123_456",
            "https://vk.ru/video-123_456",
            "https://vkvideo.ru/video-123_456",
        ];
        for input in cases {
            assert_eq!(classify(input), Ok(Platform::Vk), "input: {input}");
        }
    }

    #[test]
    fn rutube_shapes() {
        let cases = [
            "https://rutube.ru/video/abc123",
            "https://rutube.ru/video/abc123/?p=xyz",
            "https://m.rutube.ru/video/abc123",
            "https://rutube.ru/playlists/123",
            "https://rutube.ru/shorts/abc",
            "https://rutube.ru/channel/123",
            "rutube.ru/video/abc123",
        ];
        for input in cases {
            assert_eq!(classify(input), Ok(Platform::Rutube), "input: {input}");
        }
    }

    #[test]
    fn look_alikes_and_plain_words_are_other_or_errors() {
        // look-alike hosts must not match a platform
        let cases = [
            ("https://youtube.com.evil.example/watch", Platform::Other),
            ("https://notvk.com/video-1_2", Platform::Other),
            ("https://rutube.ru.example.org/video/x", Platform::Other),
            ("https://xvk.com/video", Platform::Other),
        ];
        for (input, want) in cases {
            assert_eq!(classify(input), Ok(want), "input: {input}");
        }
        // plain words and empty input are errors, not Other
        assert_eq!(classify("plain words"), Err(NOT_A_LINK));
        assert_eq!(classify(""), Err(NOT_A_LINK));
    }

    #[test]
    fn host_matching_strips_www_and_m_prefixes_only() {
        assert_eq!(classify_host("www.m.www.youtube.com"), Platform::Youtube);
        assert_eq!(classify_host("m.m.vk.com"), Platform::Vk);
        // a subdomain keeps the platform, a suffix does not
        assert_eq!(classify_host("music.youtube.com"), Platform::Youtube);
        assert_eq!(classify_host("evil.youtube.com.br"), Platform::Other);
    }

    // --- profiles (P-1, P-2, P-7) ------------------------------------------

    #[test]
    fn every_first_class_platform_has_a_profile_row() {
        let first_class = [
            Platform::Youtube,
            Platform::Instagram,
            Platform::Vk,
            Platform::Rutube,
        ];
        for p in first_class {
            let profile = profile(p);
            assert!(!profile.display_name.is_empty());
            assert!(!profile.badge.is_empty());
            assert!(!profile.hosts.is_empty(), "{p:?} needs hosts");
            assert!(!profile.cookie_domains.is_empty(), "{p:?} needs cookie domains");
            assert!(!profile.known_limitations.is_empty());
            assert!(profile.guide_anchor.starts_with('#'));
            assert_eq!(classify(profile.hosts[0]), Ok(p), "host must self-classify");
        }
    }

    #[test]
    fn impersonate_stays_on_for_every_platform() {
        for p in PROFILES {
            assert!(p.impersonate, "P-7: {:?} must default to impersonate", p.platform);
        }
    }

    // --- P-6 ----------------------------------------------------------------

    #[test]
    fn unsupported_message_names_the_platform_for_first_class_only() {
        assert_eq!(
            unsupported_message(Platform::Youtube).as_deref(),
            Some("not supported for YouTube yet")
        );
        assert_eq!(
            unsupported_message(Platform::Rutube).as_deref(),
            Some("not supported for Rutube yet")
        );
        assert_eq!(unsupported_message(Platform::Other), None);
    }
}
