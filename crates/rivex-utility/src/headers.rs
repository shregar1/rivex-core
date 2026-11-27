//! HTTP header lookup utilities.

use crate::abstraction::UtilityTrait;

/// HTTP header lookup helpers.
pub struct HeadersUtil;

impl HeadersUtil {
    /// Return the first value whose name matches `name`
    /// (case-insensitive).
    pub fn get(headers: &[(String, String)], name: &str) -> Option<String> {
        for (k, v) in headers {
            if k.eq_ignore_ascii_case(name) {
                return Some(v.clone());
            }
        }
        None
    }

    /// Return all values whose name matches `name`
    /// (case-insensitive).
    pub fn get_all(headers: &[(String, String)], name: &str) -> Vec<String> {
        headers
            .iter()
            .filter(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.clone())
            .collect()
    }
}

impl UtilityTrait for HeadersUtil {
    fn utility_kind(&self) -> &'static str {
        "headers"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Vec<(String, String)> {
        vec![
            ("Content-Type".into(), "application/json".into()),
            ("X-Request-Id".into(), "abc".into()),
            ("x-request-id".into(), "def".into()),
        ]
    }

    #[test]
    fn get_first_match() {
        assert_eq!(
            HeadersUtil::get(&sample(), "content-type"),
            Some("application/json".into())
        );
    }
    #[test]
    fn get_case_insensitive() {
        assert_eq!(HeadersUtil::get(&sample(), "X-Request-Id"), Some("abc".into()));
    }
    #[test]
    fn get_missing() {
        assert_eq!(HeadersUtil::get(&sample(), "authorization"), None);
    }
    #[test]
    fn get_all_collects_every_match() {
        let vs = HeadersUtil::get_all(&sample(), "x-request-id");
        assert_eq!(vs, vec!["abc".to_string(), "def".to_string()]);
    }
    #[test]
    fn get_all_empty() {
        let vs = HeadersUtil::get_all(&sample(), "authorization");
        assert!(vs.is_empty());
    }
    #[test]
    fn utility_kind() {
        assert_eq!(HeadersUtil.utility_kind(), "headers");
    }
}
