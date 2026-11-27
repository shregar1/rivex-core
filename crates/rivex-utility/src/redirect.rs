//! HTTPS redirect URL builder.

use crate::abstraction::UtilityTrait;

/// HTTPS redirect URL builder.
pub struct Redirect;

impl Redirect {
    /// Build an `https://<host><path>[?query]` URL from
    /// individual components.
    pub fn https_url(path: &str, query_string: &str, host: &str) -> String {
        if query_string.is_empty() {
            format!("https://{}{}", host, path)
        } else {
            format!("https://{}{}?{}", host, path, query_string)
        }
    }
}

impl UtilityTrait for Redirect {
    fn utility_kind(&self) -> &'static str {
        "redirect"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_query() {
        assert_eq!(Redirect::https_url("/foo", "", "example.com"), "https://example.com/foo");
    }
    #[test]
    fn with_query() {
        assert_eq!(
            Redirect::https_url("/search", "q=rust", "example.com"),
            "https://example.com/search?q=rust"
        );
    }
    #[test]
    fn utility_kind() {
        assert_eq!(Redirect.utility_kind(), "redirect");
    }
}
