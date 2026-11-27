//! Text / document file-type utilities.

use super::abstraction::FileTypeTrait;
use crate::abstraction::UtilityTrait;

/// Text / document utility: MIME detection from bytes and
/// extensions, plus plain-text detection.
pub struct TextUtil;

impl TextUtil {
    /// Heuristic: is `data` likely plain text? Returns `true`
    /// when ≥ 95% of bytes are printable ASCII or common
    /// whitespace.
    pub fn is_plain_text(data: &[u8]) -> bool {
        if data.is_empty() {
            return true;
        }
        let printable = data
            .iter()
            .filter(|b| b.is_ascii_graphic() || matches!(**b, b'\t' | b'\n' | b'\r' | b' '))
            .count();
        (printable * 100) / data.len() >= 95
    }

    /// Map a file extension to a common text MIME type.
    pub fn mime_from_extension(ext: &str) -> Option<&'static str> {
        match ext.to_ascii_lowercase().as_str() {
            "txt" => Some("text/plain"),
            "html" | "htm" => Some("text/html"),
            "css" => Some("text/css"),
            "csv" => Some("text/csv"),
            "tsv" => Some("text/tab-separated-values"),
            "xml" => Some("application/xml"),
            "json" => Some("application/json"),
            "yaml" | "yml" => Some("application/yaml"),
            "toml" => Some("application/toml"),
            "md" => Some("text/markdown"),
            "js" => Some("application/javascript"),
            "mjs" => Some("application/javascript"),
            "ts" => Some("application/typescript"),
            "sh" | "bash" | "zsh" => Some("application/x-shellscript"),
            "py" => Some("text/x-python"),
            "rs" => Some("text/x-rust"),
            "go" => Some("text/x-go"),
            _ => None,
        }
    }
}

impl UtilityTrait for TextUtil {
    fn utility_kind(&self) -> &'static str {
        "text"
    }
}

impl FileTypeTrait for TextUtil {
    fn file_kind(&self) -> &'static str {
        "text"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_text_detected() {
        assert!(TextUtil::is_plain_text(b"hello world\nthis is text"));
    }

    #[test]
    fn binary_not_plain_text() {
        let binary: Vec<u8> = (0..255u8).collect();
        assert!(!TextUtil::is_plain_text(&binary));
    }

    #[test]
    fn empty_data_is_plain() {
        assert!(TextUtil::is_plain_text(&[]));
    }

    #[test]
    fn extension_lookup() {
        assert_eq!(TextUtil::mime_from_extension("txt"), Some("text/plain"));
        assert_eq!(TextUtil::mime_from_extension("HTML"), Some("text/html"));
        assert_eq!(TextUtil::mime_from_extension("json"), Some("application/json"));
        assert!(TextUtil::mime_from_extension("xyz").is_none());
    }

    #[test]
    fn file_kind() {
        assert_eq!(TextUtil.file_kind(), "text");
    }
}
