//! XML data-format utilities.

use super::abstraction::FileTypeTrait;
use crate::abstraction::UtilityTrait;

/// XML utility: detect, validate, and resolve MIME types.
pub struct XmlUtil;

impl XmlUtil {
    /// Is `data` likely XML? Heuristic: starts with `<?xml`
    /// (with optional whitespace) or with `<` followed by a
    /// letter, `_`, or `/` (an element, comment, or
    /// processing-instruction opener).
    pub fn is_xml(data: &[u8]) -> bool {
        let s = skip_whitespace(data);
        if s.starts_with(b"<?xml") {
            return true;
        }
        if let Some(&b) = s.first() {
            if b != b'<' {
                return false;
            }
            if let Some(&c) = s.get(1) {
                return c.is_ascii_alphabetic() || c == b'/' || c == b'!' || c == b'?';
            }
        }
        false
    }

    /// Try to parse `data` as XML. Returns `Ok(())` on parse
    /// success, `Err(message)` otherwise. Uses a minimal
    /// streaming pull-parser so we don't drag a heavy XML
    /// dependency.
    pub fn validate(data: &[u8]) -> Result<(), String> {
        if !Self::is_xml(data) {
            return Err("input does not start with an XML element".into());
        }
        let mut depth: i32 = 0;
        let mut i = 0;
        let bytes = data;
        while i < bytes.len() {
            if bytes[i] != b'<' {
                i += 1;
                continue;
            }
            // Comment or PI?
            if i + 4 <= bytes.len() && &bytes[i..i + 4] == b"<!--" {
                match find_subslice(&bytes[i + 4..], b"-->") {
                    Some(end) => i += 4 + end + 3,
                    None => return Err("unterminated comment".into()),
                }
                continue;
            }
            if i + 2 <= bytes.len() && &bytes[i..i + 2] == b"<?" {
                match find_subslice(&bytes[i + 2..], b"?>") {
                    Some(end) => i += 2 + end + 2,
                    None => return Err("unterminated processing instruction".into()),
                }
                continue;
            }
            // CDATA?
            if i + 9 <= bytes.len() && &bytes[i..i + 9] == b"<![CDATA[" {
                match find_subslice(&bytes[i + 9..], b"]]>") {
                    Some(end) => i += 9 + end + 3,
                    None => return Err("unterminated CDATA".into()),
                }
                continue;
            }
            if bytes[i + 1..].starts_with(b"/") {
                // Closing tag
                depth -= 1;
                i += 2;
                let end = bytes[i..]
                    .iter()
                    .position(|&b| b == b'>')
                    .ok_or_else(|| "unterminated closing tag".to_string())?;
                i += end + 1;
                continue;
            }
            // Opening tag — count depth.
            if bytes[i + 1] == b'<' {
                return Err("nested `<` in tag".into());
            }
            depth += 1;
            // Skip past `>`, self-closing tags `/>` count as 0 net depth.
            let tag_end = bytes[i..]
                .iter()
                .position(|&b| b == b'>')
                .ok_or_else(|| "unterminated opening tag".to_string())?;
            if tag_end > 0 && bytes[i + tag_end - 1] == b'/' {
                depth -= 1;
            }
            i += tag_end + 1;
        }
        if depth != 0 {
            return Err(format!("unbalanced tags (depth {depth})"));
        }
        Ok(())
    }

    /// Map a file extension to a common XML-related MIME type.
    pub fn mime_from_extension(ext: &str) -> Option<&'static str> {
        match ext.to_ascii_lowercase().as_str() {
            "xml" => Some("application/xml"),
            "xsd" => Some("application/xml+xsd"),
            "xsl" | "xslt" => Some("application/xml+xslt"),
            "svg" => Some("image/svg+xml"),
            "rss" | "atom" => Some("application/rss+xml"),
            "xhtml" => Some("application/xhtml+xml"),
            _ => None,
        }
    }
}

impl FileTypeTrait for XmlUtil {
    fn file_kind(&self) -> &'static str {
        "xml"
    }
}

impl UtilityTrait for XmlUtil {
    fn utility_kind(&self) -> &'static str {
        "xml"
    }
}

fn skip_whitespace(data: &[u8]) -> &[u8] {
    let mut i = 0;
    while i < data.len() && (data[i] == b' ' || data[i] == b'\t' || data[i] == b'\n' || data[i] == b'\r') {
        i += 1;
    }
    &data[i..]
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    for i in 0..=haystack.len() - needle.len() {
        if &haystack[i..i + needle.len()] == needle {
            return Some(i);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn detects_xml_prolog() {
        assert!(XmlUtil::is_xml(b"<?xml version=\"1.0\"?>"));
    }
    #[test]
    fn detects_xml_element() {
        assert!(XmlUtil::is_xml(b"<root><child/></root>"));
    }
    #[test]
    fn rejects_non_xml() {
        assert!(!XmlUtil::is_xml(b"hello"));
        assert!(!XmlUtil::is_xml(b"{\"a\":1}"));
    }
    #[test]
    fn validates_balanced() {
        XmlUtil::validate(b"<a><b/></a>").unwrap();
    }
    #[test]
    fn validates_unbalanced() {
        assert!(XmlUtil::validate(b"<a><b></a>").is_err());
    }
    #[test]
    fn extension_lookup() {
        assert_eq!(XmlUtil::mime_from_extension("xml"), Some("application/xml"));
        assert_eq!(XmlUtil::mime_from_extension("XSL"), Some("application/xml+xslt"));
        assert_eq!(XmlUtil::mime_from_extension("rss"), Some("application/rss+xml"));
        assert!(XmlUtil::mime_from_extension("xyz").is_none());
    }
    #[test]
    fn kinds() {
        let x = XmlUtil;
        assert_eq!(x.utility_kind(), "xml");
        assert_eq!(x.file_kind(), "xml");
    }
}
