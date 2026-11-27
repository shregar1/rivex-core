//! YAML data-format utilities.

use super::abstraction::FileTypeTrait;
use crate::abstraction::UtilityTrait;

/// YAML utility: detect, validate, and resolve MIME types.
pub struct YamlUtil;

impl YamlUtil {
    /// Is `data` likely YAML? Heuristic: starts with a YAML
    /// document marker (`---`), `...`, or whitespace + a key
    /// (`key:`). Excludes JSON-like starting braces and XML-like
    /// starting `<`.
    pub fn is_yaml(data: &[u8]) -> bool {
        let s = skip_ws(data);
        if s.is_empty() {
            return false;
        }
        if s.starts_with(b"---") || s.starts_with(b"...") {
            return true;
        }
        if s[0] == b'{' || s[0] == b'[' {
            return false; // probably JSON
        }
        if s[0] == b'<' {
            return false; // probably XML
        }
        // Look for `key:` at line start followed by space or
        // newline (a YAML mapping).
        for line in s.split(|&b| b == b'\n') {
            let line = trim(line);
            if line.is_empty() || line.starts_with(b"#") {
                continue;
            }
            // Must contain a colon before end-of-line.
            if let Some(idx) = line.iter().position(|&b| b == b':') {
                if idx == 0 {
                    continue;
                }
                let key = &line[..idx];
                let after = &line[idx + 1..];
                if key.iter().all(|&b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') {
                    return true;
                }
                // Allow `: ` or `:\n`
                let _ = after;
            }
        }
        false
    }

    /// Map a file extension to a common YAML-related MIME type.
    pub fn mime_from_extension(ext: &str) -> Option<&'static str> {
        match ext.to_ascii_lowercase().as_str() {
            "yaml" | "yml" => Some("application/yaml"),
            _ => None,
        }
    }
}

impl FileTypeTrait for YamlUtil {
    fn file_kind(&self) -> &'static str {
        "yaml"
    }
}

impl UtilityTrait for YamlUtil {
    fn utility_kind(&self) -> &'static str {
        "yaml"
    }
}

fn skip_ws(data: &[u8]) -> &[u8] {
    let mut i = 0;
    while i < data.len() && (data[i] == b' ' || data[i] == b'\t' || data[i] == b'\n' || data[i] == b'\r') {
        i += 1;
    }
    &data[i..]
}

fn trim(data: &[u8]) -> &[u8] {
    let start = data
        .iter()
        .position(|&b| b != b' ' && b != b'\t')
        .unwrap_or(data.len());
    let end = data
        .iter()
        .rposition(|&b| b != b' ' && b != b'\t' && b != b'\r' && b != b'\n')
        .map(|i| i + 1)
        .unwrap_or(0);
    if end <= start {
        &[]
    } else {
        &data[start..end]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn detects_doc_marker() {
        assert!(YamlUtil::is_yaml(b"---\nname: alice\n"));
    }
    #[test]
    fn detects_doc_end_marker() {
        assert!(YamlUtil::is_yaml(b"...\n"));
    }
    #[test]
    fn detects_mapping() {
        assert!(YamlUtil::is_yaml(b"name: alice\nage: 30\n"));
    }
    #[test]
    fn rejects_json() {
        assert!(!YamlUtil::is_yaml(br#"{"a": 1}"#));
    }
    #[test]
    fn rejects_xml() {
        assert!(!YamlUtil::is_yaml(b"<root/>"));
    }
    #[test]
    fn rejects_plain_text() {
        assert!(!YamlUtil::is_yaml(b"hello world"));
    }
    #[test]
    fn extension_lookup() {
        assert_eq!(YamlUtil::mime_from_extension("yaml"), Some("application/yaml"));
        assert_eq!(YamlUtil::mime_from_extension("YML"), Some("application/yaml"));
        assert!(YamlUtil::mime_from_extension("xyz").is_none());
    }
    #[test]
    fn kinds() {
        let y = YamlUtil;
        assert_eq!(y.utility_kind(), "yaml");
        assert_eq!(y.file_kind(), "yaml");
    }
}
