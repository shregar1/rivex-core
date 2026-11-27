//! CORS response-headers builder.

use super::config::CorsConfig;

/// CORS response-headers builder.
pub struct HeadersBuilder;

impl HeadersBuilder {
    /// Build the appropriate CORS response headers for the given
    /// origin and config.
    ///
    /// When `is_preflight` is `true` the response includes
    /// `Access-Control-Max-Age`, `Access-Control-Allow-Methods`,
    /// and `Access-Control-Allow-Headers`.
    pub fn build(
        origin: &str,
        config: &CorsConfig,
        is_preflight: bool,
    ) -> Vec<(String, String)> {
        let mut headers: Vec<(String, String)> = Vec::new();

        // Origin value to return.
        let origin_value = if config.allow_origins.iter().any(|o| o == "*") {
            if config.allow_credentials {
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
}
