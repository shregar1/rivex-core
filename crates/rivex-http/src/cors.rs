//! CORS header generation logic.

#[derive(Debug, Clone)]
pub struct CorsConfig {
    pub allow_origins: Vec<String>,
    pub allow_methods: Vec<String>,
    pub allow_headers: Vec<String>,
    pub expose_headers: Vec<String>,
    pub allow_credentials: bool,
    pub max_age: u64,
}

/// Check if `origin` is allowed by the given list.
/// A single `"*"` entry matches everything.
pub fn is_origin_allowed(origin: &str, allowed_origins: &[&str]) -> bool {
    if allowed_origins.contains(&"*") {
        return true;
    }
    allowed_origins
        .iter()
        .any(|allowed| origin.eq_ignore_ascii_case(allowed))
}

/// Build the appropriate CORS response headers for the given origin and config.
///
/// When `is_preflight` is true the response includes `Access-Control-Max-Age`,
/// `Access-Control-Allow-Methods`, and `Access-Control-Allow-Headers`.
pub fn build_cors_headers(
    origin: &str,
    config: &CorsConfig,
    is_preflight: bool,
) -> Vec<(String, String)> {
    let mut headers: Vec<(String, String)> = Vec::new();

    // Determine the origin value to return.
    let origin_value = if config.allow_origins.iter().any(|o| o == "*") {
        if config.allow_credentials {
            // When credentials are used we must echo the actual origin.
            origin.to_string()
        } else {
            "*".to_string()
        }
    } else {
        origin.to_string()
    };
    headers.push(("access-control-allow-origin".to_string(), origin_value));

    if config.allow_credentials {
        headers.push((
            "access-control-allow-credentials".to_string(),
            "true".to_string(),
        ));
    }

    if !config.expose_headers.is_empty() {
        headers.push((
            "access-control-expose-headers".to_string(),
            config.expose_headers.join(", "),
        ));
    }

    if is_preflight {
        headers.push((
            "access-control-allow-methods".to_string(),
            config.allow_methods.join(", "),
        ));
        headers.push((
            "access-control-allow-headers".to_string(),
            config.allow_headers.join(", "),
        ));
        headers.push((
            "access-control-max-age".to_string(),
            config.max_age.to_string(),
        ));
    }

    if !config.allow_origins.iter().any(|o| o == "*") {
        headers.push(("vary".to_string(), "Origin".to_string()));
    }

    headers
}

#[cfg(test)]
mod tests {
    use super::*;

    // -- is_origin_allowed --------------------------------------------------

    #[test]
    fn test_origin_allowed_exact() {
        assert!(is_origin_allowed(
            "https://example.com",
            &["https://example.com"]
        ));
    }

    #[test]
    fn test_origin_allowed_wildcard() {
        assert!(is_origin_allowed("https://anything.test", &["*"]));
    }

    #[test]
    fn test_origin_not_allowed() {
        assert!(!is_origin_allowed(
            "https://evil.com",
            &["https://example.com"]
        ));
    }

    #[test]
    fn test_origin_allowed_case_insensitive() {
        assert!(is_origin_allowed(
            "HTTPS://EXAMPLE.COM",
            &["https://example.com"]
        ));
    }

    #[test]
    fn test_origin_allowed_multiple() {
        assert!(is_origin_allowed(
            "https://b.com",
            &["https://a.com", "https://b.com"]
        ));
    }

    // -- build_cors_headers -------------------------------------------------

    fn test_config() -> CorsConfig {
        CorsConfig {
            allow_origins: vec!["https://example.com".to_string()],
            allow_methods: vec!["GET".to_string(), "POST".to_string()],
            allow_headers: vec!["Content-Type".to_string()],
            expose_headers: vec!["X-Custom".to_string()],
            allow_credentials: false,
            max_age: 600,
        }
    }

    #[test]
    fn test_build_cors_headers_simple() {
        let headers = build_cors_headers("https://example.com", &test_config(), false);
        assert!(headers
            .iter()
            .any(|(k, v)| k == "access-control-allow-origin" && v == "https://example.com"));
        assert!(headers
            .iter()
            .any(|(k, v)| k == "access-control-expose-headers" && v == "X-Custom"));
        // Non-preflight must not include Allow-Methods.
        assert!(!headers
            .iter()
            .any(|(k, _)| k == "access-control-allow-methods"));
    }

    #[test]
    fn test_build_cors_headers_preflight() {
        let headers = build_cors_headers("https://example.com", &test_config(), true);
        assert!(headers
            .iter()
            .any(|(k, v)| k == "access-control-allow-methods" && v == "GET, POST"));
        assert!(headers
            .iter()
            .any(|(k, v)| k == "access-control-allow-headers" && v == "Content-Type"));
        assert!(headers
            .iter()
            .any(|(k, v)| k == "access-control-max-age" && v == "600"));
    }

    #[test]
    fn test_build_cors_headers_credentials() {
        let mut config = test_config();
        config.allow_credentials = true;
        let headers = build_cors_headers("https://example.com", &config, false);
        assert!(headers
            .iter()
            .any(|(k, v)| k == "access-control-allow-credentials" && v == "true"));
    }

    #[test]
    fn test_build_cors_headers_wildcard_with_credentials() {
        let mut config = test_config();
        config.allow_origins = vec!["*".to_string()];
        config.allow_credentials = true;
        let headers = build_cors_headers("https://specific.com", &config, false);
        // Must echo the actual origin, not "*".
        assert!(headers
            .iter()
            .any(|(k, v)| k == "access-control-allow-origin" && v == "https://specific.com"));
    }

    #[test]
    fn test_build_cors_headers_wildcard_no_credentials() {
        let mut config = test_config();
        config.allow_origins = vec!["*".to_string()];
        let headers = build_cors_headers("https://any.com", &config, false);
        assert!(headers
            .iter()
            .any(|(k, v)| k == "access-control-allow-origin" && v == "*"));
    }

    #[test]
    fn test_build_cors_headers_no_expose() {
        let mut config = test_config();
        config.expose_headers = vec![];
        let headers = build_cors_headers("https://example.com", &config, false);
        assert!(!headers
            .iter()
            .any(|(k, _)| k == "access-control-expose-headers"));
    }
}
