//! Proxy settings (X-1…X-6): one global address, an optional per-platform
//! override, pure validation, credential masking and resolution. The
//! download argv, the engine updater and the bounded "Test connection"
//! check all go through [`effective`] / [`Client`] plumbing in `lib.rs` and
//! `updater.rs`; nothing here touches the network.

use crate::platform::Platform;
use crate::settings::ProxyOverrides;

/// Accepted schemes (X-2). `socks5h` resolves the host through the proxy.
pub const SCHEMES: [&str; 4] = ["http", "https", "socks5", "socks5h"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    Scheme,
    Host,
    Port,
}

impl Problem {
    /// Stable wire form; the prose lives in `src/strings.ts`.
    pub fn as_str(self) -> &'static str {
        match self {
            Problem::Scheme => "proxy_bad_scheme",
            Problem::Host => "proxy_bad_host",
            Problem::Port => "proxy_bad_port",
        }
    }
}

/// X-2: `scheme://[user:password@]host:port`, scheme in [`SCHEMES`], a
/// non-empty host and a port in 1–65535 (IPv6 hosts in brackets). Empty
/// input is "direct", never an error — callers check [`is_empty`] first.
pub fn validate(addr: &str) -> Result<(), Problem> {
    let addr = addr.trim();
    let (scheme, rest) = addr.split_once("://").ok_or(Problem::Scheme)?;
    if !SCHEMES.contains(&scheme.to_ascii_lowercase().as_str()) {
        return Err(Problem::Scheme);
    }
    if rest.is_empty() {
        return Err(Problem::Host);
    }
    // credentials: everything before the LAST '@' (passwords with '@' must
    // be percent-encoded; the last separator wins either way)
    let hostport = match rest.rsplit_once('@') {
        Some((userinfo, host)) => {
            if userinfo.is_empty() {
                return Err(Problem::Host);
            }
            host
        }
        None => rest,
    };
    if hostport.is_empty() {
        return Err(Problem::Host);
    }
    // bracketed IPv6: [::1]:1080
    if let Some(close) = hostport.find(']') {
        if !hostport.starts_with('[') {
            return Err(Problem::Host);
        }
        let host = &hostport[1..close];
        if host.is_empty() {
            return Err(Problem::Host);
        }
        let port = hostport[close + 1..].strip_prefix(':').ok_or(Problem::Port)?;
        return check_port(port);
    }
    let (host, port) = hostport.rsplit_once(':').ok_or(Problem::Port)?;
    if host.is_empty() {
        return Err(Problem::Host);
    }
    check_port(port)
}

fn check_port(port: &str) -> Result<(), Problem> {
    match port.parse::<u16>() {
        Ok(0) => Err(Problem::Port),
        Ok(_) => Ok(()),
        Err(_) => Err(Problem::Port),
    }
}

pub fn is_empty(addr: &str) -> bool {
    addr.trim().is_empty()
}

/// X-5: credentials are masked everywhere the app shows a proxy address:
/// `socks5://user:•••@host:port`. A credential-free address passes through.
pub fn mask(addr: &str) -> String {
    let addr = addr.trim();
    match addr.rsplit_once("://") {
        None => addr.to_string(),
        Some((scheme, rest)) => match rest.rsplit_once('@') {
            Some((userinfo, host)) => {
                let user = userinfo.split(':').next().unwrap_or(userinfo);
                format!("{scheme}://{user}:•••@{host}")
            }
            None => addr.to_string(),
        },
    }
}

/// X-1: the platform's override (when set and valid) wins over the global
/// address; an invalid override is ignored in favor of the global one
/// (saving an invalid value is already refused, this is belt-and-braces).
pub fn effective(platform: Platform, global: &str, overrides: &ProxyOverrides) -> Option<String> {
    let pick = |addr: &str| (!is_empty(addr) && validate(addr).is_ok()).then(|| addr.trim().to_string());
    let override_addr = match platform {
        Platform::Youtube => &overrides.youtube,
        Platform::Instagram => &overrides.instagram,
        Platform::Vk => &overrides.vk,
        Platform::Rutube => &overrides.rutube,
        Platform::Other => &overrides.other,
    };
    pick(override_addr).or_else(|| pick(global))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::ProxyOverrides;

    #[test]
    fn accepted_forms() {
        for addr in [
            "http://proxy.example:3128",
            "https://proxy.example:8080",
            "socks5://127.0.0.1:1080",
            "socks5h://127.0.0.1:10808",
            "http://user:pass@proxy.example:3128",
            "SOCKS5://user@host:1080",
            "http://[2001:db8::1]:3128",
            "http://[::1]:1080",
        ] {
            assert_eq!(validate(addr), Ok(()), "addr: {addr}");
        }
    }

    #[test]
    fn rejected_forms_carry_a_reason() {
        let rows = [
            ("ftp://host:21", Problem::Scheme),
            ("proxy.example:3128", Problem::Scheme), // no scheme
            ("http://", Problem::Host),
            ("http://user:pass@", Problem::Host),
            ("http://@host:3128", Problem::Host),
            ("http://host", Problem::Port),
            ("http://host:0", Problem::Port),
            ("http://host:70000", Problem::Port),
            ("http://host:port", Problem::Port),
            ("http://[::1]", Problem::Port),
            ("", Problem::Scheme),
        ];
        for (addr, want) in rows {
            assert_eq!(validate(addr), Err(want), "addr: {addr}");
        }
    }

    #[test]
    fn empty_means_direct() {
        assert!(is_empty(""));
        assert!(is_empty("   "));
        assert!(!is_empty("socks5://127.0.0.1:1080"));
    }

    #[test]
    fn credentials_are_masked() {
        assert_eq!(
            mask("socks5://alice:s3cret@proxy.example:1080"),
            "socks5://alice:•••@proxy.example:1080"
        );
        assert_eq!(
            mask("http://bob@10.0.0.2:8080"),
            "http://bob:•••@10.0.0.2:8080"
        );
        // masked form contains neither the password nor the '@'-userinfo
        let masked = mask("socks5://alice:top-secret-pass@host:1080");
        assert!(!masked.contains("top-secret-pass"));
        assert_eq!(mask("http://host:3128"), "http://host:3128");
    }

    #[test]
    fn platform_override_wins_then_global() {
        let mut over = ProxyOverrides {
            instagram: "socks5h://127.0.0.1:10808".into(),
            ..Default::default()
        };
        assert_eq!(
            effective(Platform::Instagram, "http://global:3128", &over).as_deref(),
            Some("socks5h://127.0.0.1:10808")
        );
        assert_eq!(
            effective(Platform::Youtube, "http://global:3128", &over).as_deref(),
            Some("http://global:3128")
        );
        // empty global → direct
        assert_eq!(effective(Platform::Youtube, "", &ProxyOverrides::default()), None);
        // an invalid override falls through to the global address
        over.vk = "http://noport".into();
        assert_eq!(
            effective(Platform::Vk, "http://global:3128", &over).as_deref(),
            Some("http://global:3128")
        );
    }

    // X-5: the argv must carry the real address while displayed/stored
    // renderings carry the masked one — the argv side is asserted in
    // downloader's args tests, this asserts the mask is lossless for hosts.
    #[test]
    fn mask_keeps_scheme_host_and_port_intact() {
        let addr = "socks5h://user:pw@127.0.0.1:10808";
        let masked = mask(addr);
        assert!(masked.ends_with("127.0.0.1:10808"));
        assert!(masked.starts_with("socks5h://user:"));
    }
}
