//! Content-type utility.

use crate::abstraction::UtilityTrait;

/// Content-type utility facade.
pub struct ContentType;

impl ContentType {
    /// Pull the bare MIME type from a `(name, value)` header
    /// list (case-insensitive `Content-Type` lookup, strips
    /// `; charset=...` parameters, lowercases the result).
    pub fn extract_from(headers: &[(String, String)]) -> Option<String> {
        for (name, value) in headers {
            if name.eq_ignore_ascii_case("content-type") {
                let ct = match value.find(';') {
                    Some(pos) => value[..pos].trim(),
                    None => value.trim(),
                };
                if ct.is_empty() {
                    return None;
                }
                return Some(ct.to_ascii_lowercase());
            }
        }
        None
    }

    /// Should a body with this `content_type` and `body_len`
    /// (bytes) be compressed? Returns `true` when the type is
    /// compressible AND the body is larger than 256 bytes.
    pub fn should_compress(content_type: &str, body_len: usize) -> bool {
        if body_len < 256 {
            return false;
        }
        let compressible = [
            "text/",
            "application/json",
            "application/xml",
            "application/javascript",
            "image/svg+xml",
        ];
        compressible
            .iter()
            .any(|prefix| content_type.starts_with(prefix))
    }

    /// Strip parameters (e.g. `; charset=utf-8`) from a
    /// `Content-Type` value, returning the bare MIME type.
    pub fn bare(content_type: &str) -> &str {
        content_type
            .split(';')
            .next()
            .unwrap_or(content_type)
            .trim()
    }

    /// True if the content type carries a `charset=` parameter.
    pub fn has_charset(content_type: &str) -> bool {
        content_type.contains("charset=")
    }
}

impl UtilityTrait for ContentType {
    fn utility_kind(&self) -> &'static str {
        "content_type"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extract_simple() {
        let h = vec![("Content-Type".into(), "application/json".into())];
        assert_eq!(ContentType::extract_from(&h), Some("application/json".into()));
    }
    #[test]
    fn extract_charset() {
        let h = vec![("content-type".into(), "text/html; charset=utf-8".into())];
        assert_eq!(ContentType::extract_from(&h), Some("text/html".into()));
    }
    #[test]
    fn extract_missing() {
        let h = vec![("Accept".into(), "text/html".into())];
        assert_eq!(ContentType::extract_from(&h), None);
    }
    #[test]
    fn extract_case_insensitive() {
        let h = vec![("CONTENT-TYPE".into(), "Application/JSON".into())];
        assert_eq!(ContentType::extract_from(&h), Some("application/json".into()));
    }
    #[test]
    fn compresses_large_text() {
        assert!(ContentType::should_compress("text/html", 1024));
        assert!(ContentType::should_compress("application/json", 1024));
        assert!(ContentType::should_compress("image/svg+xml", 1024));
    }
    #[test]
    fn skips_small_bodies() {
        assert!(!ContentType::should_compress("text/html", 100));
    }
    #[test]
    fn skips_incompressible_types() {
        assert!(!ContentType::should_compress("image/png", 4096));
        assert!(!ContentType::should_compress("video/mp4", 4096));
        assert!(!ContentType::should_compress("application/zip", 4096));
    }
    #[test]
    fn bare_strips_params() {
        assert_eq!(ContentType::bare("text/html; charset=utf-8"), "text/html");
        assert_eq!(ContentType::bare("application/json"), "application/json");
    }
    #[test]
    fn has_charset_detection() {
        assert!(ContentType::has_charset("text/html; charset=utf-8"));
        assert!(!ContentType::has_charset("application/json"));
    }
    #[test]
    fn utility_kind() {
        assert_eq!(ContentType.utility_kind(), "content_type");
    }
}
