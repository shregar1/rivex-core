//! CORS abstraction.

use crate::abstraction::UtilityTrait;
use super::config::CorsConfig;

/// CORS utility facade. Holds configuration-related helpers and
/// re-exports the per-concern sub-utilities (`Config`,
/// `OriginMatcher`, `HeadersBuilder`).
pub struct CorsUtil;

impl CorsUtil {
    /// CORS configuration shared by the utility helpers and the
    /// CORS middleware tier.
    pub fn default_config() -> super::config::CorsConfig {
        super::config::CorsConfig::default()
    }

    /// True if `origin` is allowed by the supplied allow-list.
    /// Delegates to [`super::origin::OriginMatcher`].
    pub fn is_origin_allowed(origin: &str, allowed: &[String]) -> bool {
        super::origin::OriginMatcher::is_allowed(origin, allowed)
    }

    /// Build the CORS response headers for `origin` and `config`.
    /// Delegates to [`super::headers::HeadersBuilder`].
    pub fn build_headers(
        origin: &str,
        config: &super::config::CorsConfig,
        is_preflight: bool,
    ) -> Vec<(String, String)> {
        super::headers::HeadersBuilder::build(origin, config, is_preflight)
    }
}

impl UtilityTrait for CorsUtil {
    fn utility_kind(&self) -> &'static str {
        "cors"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_origin_allowed_wildcard() {
        assert!(CorsUtil::is_origin_allowed(
            "https://x",
            &["*".to_string()]
        ));
    }

    #[test]
    fn is_origin_allowed_exact() {
        assert!(CorsUtil::is_origin_allowed(
            "https://a",
            &["https://a".to_string(), "https://b".to_string()]
        ));
        assert!(!CorsUtil::is_origin_allowed(
            "https://c",
            &["https://a".to_string()]
        ));
    }

    #[test]
    fn is_origin_allowed_case_insensitive() {
        assert!(CorsUtil::is_origin_allowed(
            "https://A.com",
            &["https://a.com".to_string()]
        ));
    }

    #[test]
    fn build_headers_minimal() {
        let cfg = CorsConfig {
            allow_origins: vec!["https://a.com".into()],
            ..CorsConfig::default()
        };
        let h = CorsUtil::build_headers("https://a.com", &cfg, false);
        let map: std::collections::HashMap<_, _> = h.into_iter().collect();
        assert_eq!(
            map.get("access-control-allow-origin").map(String::as_str),
            Some("https://a.com")
        );
        assert_eq!(map.get("vary").map(String::as_str), Some("Origin"));
    }

    #[test]
    fn build_headers_wildcard_no_credentials() {
        let cfg = CorsConfig::default();
        let h = CorsUtil::build_headers("https://a", &cfg, false);
        let map: std::collections::HashMap<_, _> = h.into_iter().collect();
        assert_eq!(
            map.get("access-control-allow-origin").map(String::as_str),
            Some("*")
        );
    }

    #[test]
    fn build_headers_preflight() {
        let cfg = CorsConfig {
            allow_origins: vec!["https://a.com".into()],
            allow_methods: vec!["GET".into(), "POST".into()],
            allow_headers: vec!["content-type".into()],
            max_age: 600,
            ..CorsConfig::default()
        };
        let h = CorsUtil::build_headers("https://a.com", &cfg, true);
        let map: std::collections::HashMap<_, _> = h.into_iter().collect();
        assert_eq!(
            map.get("access-control-allow-methods").map(String::as_str),
            Some("GET, POST")
        );
        assert_eq!(
            map.get("access-control-allow-headers").map(String::as_str),
            Some("content-type")
        );
        assert_eq!(
            map.get("access-control-max-age").map(String::as_str),
            Some("600")
        );
    }

    #[test]
    fn build_headers_credentials_reflects_origin() {
        let cfg = CorsConfig {
            allow_credentials: true,
            ..CorsConfig::default()
        };
        let h = CorsUtil::build_headers("https://a.com", &cfg, false);
        let map: std::collections::HashMap<_, _> = h.into_iter().collect();
        assert_eq!(
            map.get("access-control-allow-origin").map(String::as_str),
            Some("https://a.com")
        );
        assert_eq!(
            map.get("access-control-allow-credentials").map(String::as_str),
            Some("true")
        );
    }

    #[test]
    fn utility_kind() {
        assert_eq!(CorsUtil.utility_kind(), "cors");
    }
}
