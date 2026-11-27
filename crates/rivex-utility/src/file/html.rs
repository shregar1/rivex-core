//! HTML utility helpers.

use crate::abstraction::UtilityTrait;

/// HTML utility helpers: escaping, unescaping, tag stripping.
pub struct HtmlUtil;

impl HtmlUtil {
    /// Escape `<`, `>`, `&`, `"`, `'` in `input` to their HTML
    /// entity equivalents.
    pub fn escape(input: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(input.len());
        for &b in input {
            match b {
                b'<' => out.extend_from_slice(b"&lt;"),
                b'>' => out.extend_from_slice(b"&gt;"),
                b'&' => out.extend_from_slice(b"&amp;"),
                b'"' => out.extend_from_slice(b"&quot;"),
                b'\'' => out.extend_from_slice(b"&#x27;"),
                _ => out.push(b),
            }
        }
        out
    }

    /// Unescape the five basic HTML entities.
    pub fn unescape(input: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(input.len());
        let mut i = 0;
        while i < input.len() {
            if input[i] == b'&' {
                // Try named entities.
                if input[i..].starts_with(b"&lt;") {
                    out.push(b'<');
                    i += 4;
                    continue;
                }
                if input[i..].starts_with(b"&gt;") {
                    out.push(b'>');
                    i += 4;
                    continue;
                }
                if input[i..].starts_with(b"&amp;") {
                    out.push(b'&');
                    i += 5;
                    continue;
                }
                if input[i..].starts_with(b"&quot;") {
                    out.push(b'"');
                    i += 6;
                    continue;
                }
                if input[i..].starts_with(b"&#x27;") {
                    out.push(b'\'');
                    i += 6;
                    continue;
                }
                // Numeric character reference: &#NN; or &#xHH;
                if i + 2 < input.len() && input[i + 1] == b'#' {
                    let hex = input[i + 2] == b'x' || input[i + 2] == b'X';
                    let start = i + 2 + (hex as usize);
                    let mut j = start;
                    while j < input.len() && input[j] != b';' {
                        j += 1;
                    }
                    if j < input.len() {
                        let digits = &input[start..j];
                        if let Some(cp) = parse_codepoint(digits, hex) {
                            if let Some(ch) = char::from_u32(cp) {
                                let mut buf = [0u8; 4];
                                let s = ch.encode_utf8(&mut buf);
                                out.extend_from_slice(s.as_bytes());
                                i = j + 1;
                                continue;
                            }
                        }
                    }
                }
            }
            out.push(input[i]);
            i += 1;
        }
        out
    }

    /// Strip HTML tags from `input`. Returns a byte vector with
    /// the tag delimiters `<...>` removed. This is a coarse
    /// utility — it does NOT sanitise or interpret attribute
    /// values; use a proper HTML parser for untrusted input.
    pub fn strip_tags(input: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(input.len());
        let mut inside = false;
        for &b in input {
            if b == b'<' {
                inside = true;
            } else if b == b'>' {
                inside = false;
            } else if !inside {
                out.push(b);
            }
        }
        out
    }

    /// Convenience: escape a UTF-8 string slice.
    pub fn escape_str(input: &str) -> String {
        String::from_utf8_lossy(&Self::escape(input.as_bytes())).into_owned()
    }
}

fn parse_codepoint(digits: &[u8], hex: bool) -> Option<u32> {
    let s = std::str::from_utf8(digits).ok()?;
    if hex {
        u32::from_str_radix(s, 16).ok()
    } else {
        s.parse::<u32>().ok()
    }
}

impl UtilityTrait for HtmlUtil {
    fn utility_kind(&self) -> &'static str {
        "html"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_basic() {
        assert_eq!(HtmlUtil::escape_str("<a href=\"x\">&"), "&lt;a href=&quot;x&quot;&gt;&amp;");
    }

    #[test]
    fn unescape_basic() {
        assert_eq!(
            HtmlUtil::unescape(b"&lt;a href=&quot;x&quot;&gt;"),
            b"<a href=\"x\">".to_vec()
        );
    }

    #[test]
    fn unescape_numeric_decimal() {
        assert_eq!(HtmlUtil::unescape(b"&#65;"), b"A".to_vec());
    }

    #[test]
    fn unescape_numeric_hex() {
        assert_eq!(HtmlUtil::unescape(b"&#x41;"), b"A".to_vec());
    }

    #[test]
    fn unescape_named_entities() {
        assert_eq!(HtmlUtil::unescape(b"&amp;&lt;&gt;"), b"&<>".to_vec());
    }

    #[test]
    fn strip_tags_removes_markup() {
        assert_eq!(HtmlUtil::strip_tags(b"<p>hello <b>world</b></p>"), b"hello world".to_vec());
    }

    #[test]
    fn round_trip() {
        let s = "<b>hi & bye</b>";
        let escaped = HtmlUtil::escape_str(s);
        assert_eq!(HtmlUtil::unescape(escaped.as_bytes()), s.as_bytes().to_vec());
    }

    #[test]
    fn utility_kind() {
        assert_eq!(HtmlUtil.utility_kind(), "html");
    }
}
