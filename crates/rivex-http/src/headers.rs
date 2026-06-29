//! Case-insensitive header lookup helpers.

/// Return the first value whose name matches `name` (case-insensitive).
pub fn headers_get(headers: &[(String, String)], name: &str) -> Option<String> {
    for (k, v) in headers {
        if k.eq_ignore_ascii_case(name) {
            return Some(v.clone());
        }
    }
    None
}

/// Return all values whose name matches `name` (case-insensitive).
pub fn headers_get_all(headers: &[(String, String)], name: &str) -> Vec<String> {
    headers
        .iter()
        .filter(|(k, _)| k.eq_ignore_ascii_case(name))
        .map(|(_, v)| v.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_headers() -> Vec<(String, String)> {
        vec![
            ("Content-Type".to_string(), "application/json".to_string()),
            ("X-Custom".to_string(), "first".to_string()),
            ("x-custom".to_string(), "second".to_string()),
            ("Accept".to_string(), "text/html".to_string()),
        ]
    }

    // -- headers_get --------------------------------------------------------

    #[test]
    fn test_headers_get_exact_case() {
        let h = sample_headers();
        assert_eq!(
            headers_get(&h, "Content-Type"),
            Some("application/json".to_string())
        );
    }

    #[test]
    fn test_headers_get_case_insensitive() {
        let h = sample_headers();
        assert_eq!(
            headers_get(&h, "content-type"),
            Some("application/json".to_string())
        );
        assert_eq!(
            headers_get(&h, "CONTENT-TYPE"),
            Some("application/json".to_string())
        );
    }

    #[test]
    fn test_headers_get_missing() {
        let h = sample_headers();
        assert_eq!(headers_get(&h, "Authorization"), None);
    }

    #[test]
    fn test_headers_get_returns_first() {
        let h = sample_headers();
        assert_eq!(headers_get(&h, "x-custom"), Some("first".to_string()));
    }

    // -- headers_get_all ----------------------------------------------------

    #[test]
    fn test_headers_get_all_multiple() {
        let h = sample_headers();
        assert_eq!(
            headers_get_all(&h, "x-custom"),
            vec!["first".to_string(), "second".to_string()]
        );
    }

    #[test]
    fn test_headers_get_all_single() {
        let h = sample_headers();
        assert_eq!(headers_get_all(&h, "Accept"), vec!["text/html".to_string()]);
    }

    #[test]
    fn test_headers_get_all_missing() {
        let h = sample_headers();
        let result: Vec<String> = headers_get_all(&h, "Authorization");
        assert!(result.is_empty());
    }

    #[test]
    fn test_headers_get_all_case_insensitive() {
        let h = sample_headers();
        assert_eq!(
            headers_get_all(&h, "X-CUSTOM"),
            vec!["first".to_string(), "second".to_string()]
        );
    }
}
