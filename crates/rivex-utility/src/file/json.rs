//! JSON data-format utilities.

use super::abstraction::FileTypeTrait;
use crate::abstraction::UtilityTrait;

/// JSON utility: detect, validate, parse, and resolve MIME
/// types.
pub struct JsonUtil;

impl JsonUtil {
    /// Is `data` likely JSON? Heuristic: starts with `{` or `[`
    /// (with optional whitespace), and contains no `<` (so we
    /// don't mistake HTML for JSON).
    pub fn is_json(data: &[u8]) -> bool {
        let s = skip_ws(data);
        if s.is_empty() {
            return false;
        }
        let first = s[0];
        if first != b'{' && first != b'[' {
            return false;
        }
        // Cheap reject: a JSON document shouldn't contain an
        // opening `<` tag.
        !s.contains(&b'<')
    }

    /// Try to parse `data` as JSON.
    pub fn parse(data: &[u8]) -> Result<serde_json::Value, String> {
        serde_json::from_slice(data).map_err(|e| e.to_string())
    }

    /// Serialise `value` to a JSON string.
    pub fn to_string(value: &serde_json::Value) -> Result<String, String> {
        serde_json::to_string(value).map_err(|e| e.to_string())
    }

    /// Map a file extension to a common JSON-related MIME type.
    pub fn mime_from_extension(ext: &str) -> Option<&'static str> {
        match ext.to_ascii_lowercase().as_str() {
            "json" => Some("application/json"),
            "jsonc" | "json5" => Some("application/json5"),
            "geojson" => Some("application/geo+json"),
            "jsonl" | "ndjson" => Some("application/x-ndjson"),
            _ => None,
        }
    }
}

impl FileTypeTrait for JsonUtil {
    fn file_kind(&self) -> &'static str {
        "json"
    }
}

impl UtilityTrait for JsonUtil {
    fn utility_kind(&self) -> &'static str {
        "json"
    }
}

fn skip_ws(data: &[u8]) -> &[u8] {
    let mut i = 0;
    while i < data.len() && (data[i] == b' ' || data[i] == b'\t' || data[i] == b'\n' || data[i] == b'\r') {
        i += 1;
    }
    &data[i..]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn detects_object() {
        assert!(JsonUtil::is_json(br#"{"a": 1}"#));
    }
    #[test]
    fn detects_array() {
        assert!(JsonUtil::is_json(br#"[1, 2, 3]"#));
    }
    #[test]
    fn rejects_non_json() {
        assert!(!JsonUtil::is_json(b"hello"));
        assert!(!JsonUtil::is_json(b"<html></html>"));
    }
    #[test]
    fn parses_object() {
        let v = JsonUtil::parse(br#"{"x": 1}"#).unwrap();
        assert_eq!(v["x"], serde_json::json!(1));
    }
    #[test]
    fn invalid_parse() {
        assert!(JsonUtil::parse(b"{not json}").is_err());
    }
    #[test]
    fn extension_lookup() {
        assert_eq!(JsonUtil::mime_from_extension("json"), Some("application/json"));
        assert_eq!(JsonUtil::mime_from_extension("NDJSON"), Some("application/x-ndjson"));
        assert!(JsonUtil::mime_from_extension("xyz").is_none());
    }
    #[test]
    fn kinds() {
        let j = JsonUtil;
        assert_eq!(j.utility_kind(), "json");
        assert_eq!(j.file_kind(), "json");
    }
}
