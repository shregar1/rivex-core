//! Cookie parsing / formatting utilities.

use std::collections::HashMap;

use crate::abstraction::UtilityTrait;

/// Cookie utility facade.
pub struct CookieUtil;

impl CookieUtil {
    /// Parse a `Cookie` header value into key-value pairs.
    pub fn parse(header: &str) -> HashMap<String, String> {
        let mut cookies = HashMap::new();
        for pair in header.split(';') {
            let pair = pair.trim();
            if let Some(eq) = pair.find('=') {
                let key = pair[..eq].trim().to_string();
                let value = pair[eq + 1..].trim().to_string();
                cookies.insert(key, value);
            }
        }
        cookies
    }
}

impl UtilityTrait for CookieUtil {
    fn utility_kind(&self) -> &'static str {
        "cookie"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_basic() {
        let cookies = CookieUtil::parse("session=abc123; user=admin");
        assert_eq!(cookies.get("session"), Some(&"abc123".to_string()));
        assert_eq!(cookies.get("user"), Some(&"admin".to_string()));
    }

    #[test]
    fn parse_empty() {
        let cookies = CookieUtil::parse("");
        assert!(cookies.is_empty());
    }

    #[test]
    fn parse_spaces() {
        let cookies = CookieUtil::parse("  a = b ; c = d  ");
        assert_eq!(cookies.get("a"), Some(&"b".to_string()));
        assert_eq!(cookies.get("c"), Some(&"d".to_string()));
    }

    #[test]
    fn utility_kind() {
        assert_eq!(CookieUtil.utility_kind(), "cookie");
    }
}
