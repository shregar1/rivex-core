//! ETag matching utility.

use crate::abstraction::UtilityTrait;

/// ETag matching utility.
pub struct Etag;

impl Etag {
    /// Does `etag` match any value in the `If-None-Match`
    /// header? Supports the `*` wildcard and weak/strong
    /// comparison (the `W/` prefix is stripped before
    /// comparison).
    pub fn matches(etag: &str, if_none_match: &str) -> bool {
        let inm = if_none_match.trim();
        if inm == "*" {
            return true;
        }
        let etag_clean = strip_weak(etag);
        for candidate in inm.split(',') {
            if strip_weak(candidate.trim()) == etag_clean {
                return true;
            }
        }
        false
    }
}

fn strip_weak(s: &str) -> &str {
    s.strip_prefix("W/").unwrap_or(s).trim_matches('"').trim()
}

impl UtilityTrait for Etag {
    fn utility_kind(&self) -> &'static str {
        "etag"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact() {
        assert!(Etag::matches("\"abc\"", "\"abc\""));
    }
    #[test]
    fn wildcard() {
        assert!(Etag::matches("\"abc\"", "*"));
    }
    #[test]
    fn weak() {
        assert!(Etag::matches("W/\"abc\"", "W/\"abc\""));
    }
    #[test]
    fn multi() {
        assert!(Etag::matches("\"b\"", "\"a\", \"b\", \"c\""));
    }
    #[test]
    fn no_match() {
        assert!(!Etag::matches("\"x\"", "\"a\", \"b\""));
    }
    #[test]
    fn utility_kind() {
        assert_eq!(Etag.utility_kind(), "etag");
    }
}
