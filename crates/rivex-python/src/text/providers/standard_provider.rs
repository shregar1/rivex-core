//! Standard TextProvider implementation.

use pyo3::prelude::*;
use unicode_normalization::UnicodeNormalization;

use super::abstraction::TextProviderTrait;

pub struct StandardTextProvider;

impl StandardTextProvider {
    pub fn new() -> Self {
        Self
    }
}

impl Default for StandardTextProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl TextProviderTrait for StandardTextProvider {
    fn slugify(&self, text: &str, separator: &str) -> String {
        let lower = text.to_lowercase();
        let decomposed: String = lower
            .nfkd()
            .filter(|c| !unicode_normalization::char::is_combining_mark(*c))
            .collect();

        let mut result = String::with_capacity(decomposed.len());
        let mut prev_was_sep = true;
        for ch in decomposed.chars() {
            if ch.is_ascii_alphanumeric() {
                result.push(ch);
                prev_was_sep = false;
            } else if !prev_was_sep {
                result.push_str(separator);
                prev_was_sep = true;
            }
        }

        if let Some(stripped) = result.strip_suffix(separator) {
            stripped.to_string()
        } else {
            result
        }
    }

    fn normalize_unicode(&self, text: &str, form: &str) -> PyResult<String> {
        match form {
            "NFC" => Ok(text.nfc().collect()),
            "NFD" => Ok(text.nfd().collect()),
            "NFKC" => Ok(text.nfkc().collect()),
            "NFKD" => Ok(text.nfkd().collect()),
            _ => Err(pyo3::exceptions::PyValueError::new_err(format!(
                "unsupported normalization form '{}': expected NFC, NFD, NFKC, or NFKD",
                form
            ))),
        }
    }

    fn escape_html(&self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        for ch in text.chars() {
            match ch {
                '&' => out.push_str("&amp;"),
                '<' => out.push_str("&lt;"),
                '>' => out.push_str("&gt;"),
                '"' => out.push_str("&quot;"),
                '\'' => out.push_str("&#x27;"),
                _ => out.push(ch),
            }
        }
        out
    }

    fn unescape_html(&self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let bytes = text.as_bytes();
        let len = bytes.len();
        let mut i = 0;

        while i < len {
            if bytes[i] == b'&' {
                if i + 4 <= len && &bytes[i..i + 4] == b"&lt;" {
                    out.push('<');
                    i += 4;
                } else if i + 4 <= len && &bytes[i..i + 4] == b"&gt;" {
                    out.push('>');
                    i += 4;
                } else if i + 5 <= len && &bytes[i..i + 5] == b"&amp;" {
                    out.push('&');
                    i += 5;
                } else if i + 6 <= len && &bytes[i..i + 6] == b"&quot;" {
                    out.push('"');
                    i += 6;
                } else if i + 6 <= len && &bytes[i..i + 6] == b"&#x27;" {
                    out.push('\'');
                    i += 6;
                } else if i + 5 <= len && &bytes[i..i + 5] == b"&#39;" {
                    out.push('\'');
                    i += 5;
                } else {
                    out.push('&');
                    i += 1;
                }
            } else {
                out.push(bytes[i] as char);
                i += 1;
            }
        }
        out
    }

    fn truncate(&self, text: &str, max_len: usize, suffix: &str) -> String {
        let char_count = text.chars().count();
        if char_count <= max_len {
            return text.to_string();
        }

        let suffix_len = suffix.chars().count();
        if max_len <= suffix_len {
            return suffix.chars().take(max_len).collect();
        }

        let budget = max_len - suffix_len;
        let prefix: String = text.chars().take(budget).collect();

        if let Some(last_space) = prefix.rfind(' ') {
            let trimmed = &prefix[..last_space];
            format!("{}{}", trimmed.trim_end(), suffix)
        } else {
            format!("{}{}", prefix, suffix)
        }
    }

    fn strip_html(&self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let mut inside_tag = false;
        for ch in text.chars() {
            match ch {
                '<' => inside_tag = true,
                '>' => inside_tag = false,
                _ if !inside_tag => out.push(ch),
                _ => {}
            }
        }
        out
    }

    fn camel_to_snake(&self, text: &str) -> String {
        let mut out = String::with_capacity(text.len() + 8);
        let chars: Vec<char> = text.chars().collect();

        for (i, &ch) in chars.iter().enumerate() {
            if ch.is_uppercase() {
                if i > 0 {
                    let prev = chars[i - 1];
                    if prev.is_lowercase() || prev.is_ascii_digit() {
                        out.push('_');
                    } else if prev.is_uppercase() {
                        if let Some(&next) = chars.get(i + 1) {
                            if next.is_lowercase() {
                                out.push('_');
                            }
                        }
                    }
                }
                for lower in ch.to_lowercase() {
                    out.push(lower);
                }
            } else {
                out.push(ch);
            }
        }
        out
    }

    fn snake_to_camel(&self, text: &str, upper: bool) -> String {
        let mut out = String::with_capacity(text.len());
        let mut capitalise_next = upper;

        for ch in text.chars() {
            if ch == '_' {
                capitalise_next = true;
            } else if capitalise_next {
                for upper_ch in ch.to_uppercase() {
                    out.push(upper_ch);
                }
                capitalise_next = false;
            } else {
                out.push(ch);
            }
        }
        out
    }
}
