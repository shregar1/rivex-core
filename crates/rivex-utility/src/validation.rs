//! Validation utilities (email, URL, IP, port, hex, base64, ...).
//!
//! Pure-data validators — no I/O. Each method returns `true` /
//! `false`. Heavier validation (DNS lookups, IDN, etc.) lives
//! in upstream crates.

use crate::abstraction::UtilityTrait;

/// Validation utility facade.
pub struct Validator;

impl Validator {
    /// Is `s` a syntactically valid email address (very basic
    /// `local@domain` check, no RFC 5321 deep parse).
    pub fn is_email(s: &str) -> bool {
        let s = s.trim();
        if s.is_empty() || s.len() > 254 {
            return false;
        }
        let (local, domain) = match s.split_once('@') {
            Some(parts) => parts,
            None => return false,
        };
        if local.is_empty() || local.len() > 64 {
            return false;
        }
        if !Self::is_domain(domain) {
            return false;
        }
        // Local part: printable ASCII, no unescaped spaces/quotes.
        local
            .bytes()
            .all(|b| b.is_ascii_graphic() && b != b' ' && b != b'"' && b != b'<')
    }

    /// Is `s` a syntactically valid domain name?
    pub fn is_domain(s: &str) -> bool {
        if s.is_empty() || s.len() > 253 {
            return false;
        }
        for label in s.split('.') {
            if label.is_empty() || label.len() > 63 {
                return false;
            }
            if !label.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
                return false;
            }
            if label.starts_with('-') || label.ends_with('-') {
                return false;
            }
        }
        true
    }

    /// Is `s` a valid URL with a scheme and host?
    pub fn is_url(s: &str) -> bool {
        let (scheme, rest) = match s.split_once("://") {
            Some(parts) => parts,
            None => return false,
        };
        if !scheme.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'-' || b == b'.') {
            return false;
        }
        if scheme.is_empty() {
            return false;
        }
        let host_end = rest.find(|c: char| c == '/' || c == '?' || c == '#').unwrap_or(rest.len());
        let host_port = &rest[..host_end];
        if host_port.is_empty() {
            return false;
        }
        // Strip the port: host can be `example.com:8080` or
        // `127.0.0.1:8080` or `[::1]:8080`.
        let (host, _port) = if host_port.starts_with('[') {
            // IPv6 in brackets; the closing `]` is required.
            match host_port.find(']') {
                Some(end) => {
                    // `]:port` — strip the leading ':'
                    let rest = &host_port[end + 1..];
                    let port = rest.strip_prefix(':').unwrap_or(rest);
                    (&host_port[1..end], Some(port))
                }
                None => return false,
            }
        } else {
            match host_port.rfind(':') {
                Some(idx) if idx < host_port.len() - 1 => {
                    (&host_port[..idx], Some(&host_port[idx + 1..]))
                }
                _ => (host_port, None),
            }
        };
        if host.is_empty() {
            return false;
        }
        if let Some(port) = _port {
            if !Self::is_port(port) {
                return false;
            }
        }
        // host can be a domain, IPv4, or IPv6
        if host.starts_with('[') && host.ends_with(']') {
            return Self::is_ipv6(&host[1..host.len() - 1]);
        }
        Self::is_ipv4(host) || Self::is_ipv6(host) || Self::is_domain(host)
    }

    /// Is `s` a valid IPv4 address?
    pub fn is_ipv4(s: &str) -> bool {
        let parts: Vec<&str> = s.split('.').collect();
        if parts.len() != 4 {
            return false;
        }
        parts.iter().all(|p| {
            if p.is_empty() || p.len() > 3 {
                return false;
            }
            p.bytes().all(|b| b.is_ascii_digit())
                && p.parse::<u8>().is_ok()
        })
    }

    /// Is `s` a valid IPv6 address (with or without `[]`)?
    pub fn is_ipv6(s: &str) -> bool {
        let stripped = s.trim_start_matches('[').trim_end_matches(']');
        if stripped.is_empty() {
            return false;
        }
        // Reject anything outside hex digits, ':' and '.'
        if !stripped
            .bytes()
            .all(|b| b.is_ascii_hexdigit() || b == b':' || b == b'.')
        {
            return false;
        }
        stripped.contains(':')
    }

    /// Is `s` a valid TCP/UDP port (1..=65535)?
    pub fn is_port(s: &str) -> bool {
        s.parse::<u16>()
            .map(|p| p >= 1)
            .unwrap_or(false)
    }

    /// Is `s` a valid hex string (with or without `0x` prefix)?
    pub fn is_hex(s: &str) -> bool {
        let s = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")).unwrap_or(s);
        !s.is_empty() && s.bytes().all(|b| b.is_ascii_hexdigit())
    }

    /// Is `s` a valid base64 string?
    pub fn is_base64(s: &str) -> bool {
        use base64ct::Encoding;
        base64ct::Base64::decode_vec(s.trim()).is_ok()
    }

    /// Is `s` a valid UUID (any version)?
    pub fn is_uuid(s: &str) -> bool {
        uuid::Uuid::parse_str(s).is_ok()
    }

    /// Is `s` non-empty and composed entirely of ASCII alphanumeric
    /// characters?
    pub fn is_alphanumeric(s: &str) -> bool {
        !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric())
    }
}

impl UtilityTrait for Validator {
    fn utility_kind(&self) -> &'static str {
        "validator"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emails() {
        assert!(Validator::is_email("a@b.cd"));
        assert!(Validator::is_email("user.name+tag@example.com"));
        assert!(!Validator::is_email("no-at"));
        assert!(!Validator::is_email("@no-local.com"));
        assert!(!Validator::is_email("a@"));
        assert!(!Validator::is_email(""));
    }

    #[test]
    fn domains() {
        assert!(Validator::is_domain("example.com"));
        assert!(Validator::is_domain("sub.example.com"));
        assert!(Validator::is_domain("a-b.example.com"));
        assert!(!Validator::is_domain("-bad.com"));
        assert!(!Validator::is_domain("bad-.com"));
        assert!(!Validator::is_domain(""));
    }

    #[test]
    fn urls() {
        assert!(Validator::is_url("https://example.com"));
        assert!(Validator::is_url("http://a.b/path?x=1"));
        assert!(Validator::is_url("http://127.0.0.1:8080"));
        assert!(Validator::is_url("http://[::1]:8080"));
        assert!(!Validator::is_url("not a url"));
        assert!(!Validator::is_url("://nohost"));
    }

    #[test]
    fn ipv4() {
        assert!(Validator::is_ipv4("0.0.0.0"));
        assert!(Validator::is_ipv4("192.168.1.1"));
        assert!(Validator::is_ipv4("255.255.255.255"));
        assert!(!Validator::is_ipv4("256.0.0.1"));
        assert!(!Validator::is_ipv4("1.2.3"));
        assert!(!Validator::is_ipv4("1.2.3.4.5"));
    }

    #[test]
    fn ipv6() {
        assert!(Validator::is_ipv6("::1"));
        assert!(Validator::is_ipv6("2001:db8::1"));
        assert!(Validator::is_ipv6("::"));
        assert!(!Validator::is_ipv6("not::v6"));
    }

    #[test]
    fn ports() {
        assert!(Validator::is_port("80"));
        assert!(Validator::is_port("8080"));
        assert!(Validator::is_port("65535"));
        assert!(!Validator::is_port("0"));
        assert!(!Validator::is_port("65536"));
        assert!(!Validator::is_port("abc"));
    }

    #[test]
    fn hex() {
        assert!(Validator::is_hex("deadbeef"));
        assert!(Validator::is_hex("0xdeadbeef"));
        assert!(!Validator::is_hex(""));
        assert!(!Validator::is_hex("xyz"));
    }

    #[test]
    fn base64() {
        assert!(Validator::is_base64("aGVsbG8="));
        assert!(Validator::is_base64("aGVsbG8gd29ybGQ="));
        assert!(!Validator::is_base64("not!valid*base64"));
    }

    #[test]
    fn uuids() {
        assert!(Validator::is_uuid("550e8400-e29b-41d4-a716-446655440000"));
        assert!(!Validator::is_uuid("not-a-uuid"));
    }

    #[test]
    fn alphanumeric() {
        assert!(Validator::is_alphanumeric("abc123"));
        assert!(!Validator::is_alphanumeric("abc-123"));
        assert!(!Validator::is_alphanumeric(""));
    }

    #[test]
    fn utility_kind() {
        assert_eq!(Validator.utility_kind(), "validator");
    }
}
