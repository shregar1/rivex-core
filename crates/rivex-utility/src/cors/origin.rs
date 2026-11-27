//! CORS origin-matching utility.

use super::config::CorsConfig;

/// Origin matching for CORS.
pub struct OriginMatcher;

impl OriginMatcher {
    /// True if `origin` is allowed by `allowed`. A `*` entry
    /// matches any origin.
    pub fn is_allowed(origin: &str, allowed: &[String]) -> bool {
        if allowed.iter().any(|o| o == "*") {
            return true;
        }
        allowed
            .iter()
            .any(|a| origin.eq_ignore_ascii_case(a))
    }

    /// True if `origin` is allowed by `config.allow_origins`.
    pub fn is_allowed_for(origin: &str, config: &CorsConfig) -> bool {
        Self::is_allowed(origin, &config.allow_origins)
    }
}
