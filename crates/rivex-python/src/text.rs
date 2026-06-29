//! Fast text utilities — slugification, HTML escaping, case conversion.

use pyo3::prelude::*;
use unicode_normalization::UnicodeNormalization;

// ---------------------------------------------------------------------------
// slugify
// ---------------------------------------------------------------------------

/// Convert text to a URL-friendly slug.
///
/// Lowercases the input, strips accents via Unicode NFKD decomposition,
/// replaces non-alphanumeric characters with `separator`, collapses
/// consecutive separators, and trims leading/trailing separators.
///
/// Args:
///     text:      The input string.
///     separator: Character(s) used to replace non-alphanumeric runs (default `"-"`).
///
/// Returns:
///     str: URL-safe slug, e.g. `"hello-world"`.
#[pyfunction]
#[pyo3(signature = (text, separator="-"))]
pub fn slugify(text: &str, separator: &str) -> String {
    // Step 1: lowercase
    let lower = text.to_lowercase();

    // Step 2: NFKD decomposition — strips accents by discarding combining marks
    let decomposed: String = lower
        .nfkd()
        .filter(|c| !unicode_normalization::char::is_combining_mark(*c))
        .collect();

    // Step 3: replace non-alphanumeric characters with separator
    let mut result = String::with_capacity(decomposed.len());
    let mut prev_was_sep = true; // start true to trim leading separators
    for ch in decomposed.chars() {
        if ch.is_ascii_alphanumeric() {
            result.push(ch);
            prev_was_sep = false;
        } else if !prev_was_sep {
            result.push_str(separator);
            prev_was_sep = true;
        }
    }

    // Step 4: trim trailing separator
    if let Some(stripped) = result.strip_suffix(separator) {
        stripped.to_string()
    } else {
        result
    }
}

// ---------------------------------------------------------------------------
// normalize_unicode
// ---------------------------------------------------------------------------

/// Normalize a Unicode string to the specified form.
///
/// Supported forms: `"NFC"`, `"NFD"`, `"NFKC"`, `"NFKD"`.
///
/// Args:
///     text: The input string.
///     form: Normalization form (default `"NFC"`).
///
/// Returns:
///     str: The normalized string.
///
/// Raises:
///     ValueError: If `form` is not one of the supported forms.
#[pyfunction]
#[pyo3(signature = (text, form="NFC"))]
pub fn normalize_unicode(text: &str, form: &str) -> PyResult<String> {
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

// ---------------------------------------------------------------------------
// HTML escaping
// ---------------------------------------------------------------------------

/// Escape HTML special characters.
///
/// Replaces `&`, `<`, `>`, `"`, and `'` with their HTML entity equivalents.
///
/// Args:
///     text: The input string.
///
/// Returns:
///     str: HTML-escaped string.
#[pyfunction]
pub fn escape_html(text: &str) -> String {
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

/// Unescape HTML entities back to their original characters.
///
/// Reverses the escaping performed by `escape_html`: decodes `&amp;`,
/// `&lt;`, `&gt;`, `&quot;`, `&#x27;`, and `&#39;`.
///
/// Args:
///     text: The HTML-escaped input string.
///
/// Returns:
///     str: Unescaped string.
#[pyfunction]
pub fn unescape_html(text: &str) -> String {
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

// ---------------------------------------------------------------------------
// truncate
// ---------------------------------------------------------------------------

/// Truncate a string to a maximum length, breaking at word boundaries.
///
/// If the text is shorter than or equal to `max_len`, it is returned
/// unchanged.  Otherwise the text is truncated at the last word boundary
/// before `max_len - suffix.len()`, and `suffix` is appended.
///
/// All length calculations are UTF-8 character-aware.
///
/// Args:
///     text:    The input string.
///     max_len: Maximum number of characters in the result (including suffix).
///     suffix:  String appended when truncation occurs (default `"..."`).
///
/// Returns:
///     str: The (possibly truncated) string.
#[pyfunction]
#[pyo3(signature = (text, max_len, suffix="..."))]
pub fn truncate(text: &str, max_len: usize, suffix: &str) -> String {
    let char_count = text.chars().count();
    if char_count <= max_len {
        return text.to_string();
    }

    let suffix_len = suffix.chars().count();
    if max_len <= suffix_len {
        // Not enough room for any text — just return the suffix truncated to max_len
        return suffix.chars().take(max_len).collect();
    }

    let budget = max_len - suffix_len;

    // Collect the prefix up to `budget` characters
    let prefix: String = text.chars().take(budget).collect();

    // Find the last word boundary (space)
    if let Some(last_space) = prefix.rfind(' ') {
        let trimmed = &prefix[..last_space];
        format!("{}{}", trimmed.trim_end(), suffix)
    } else {
        // No word boundary found — hard truncate
        format!("{}{}", prefix, suffix)
    }
}

// ---------------------------------------------------------------------------
// strip_html
// ---------------------------------------------------------------------------

/// Strip HTML tags from a string, keeping only text content.
///
/// Removes everything between `<` and `>` (inclusive).  Does not decode
/// HTML entities — use `unescape_html` for that.
///
/// Args:
///     text: The HTML string.
///
/// Returns:
///     str: Plain text with all tags removed.
#[pyfunction]
pub fn strip_html(text: &str) -> String {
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

// ---------------------------------------------------------------------------
// Case conversion
// ---------------------------------------------------------------------------

/// Convert a CamelCase (or PascalCase) string to snake_case.
///
/// Inserts underscores before uppercase letters that follow a lowercase
/// letter or digit, and handles runs of uppercase letters (e.g.
/// `"HTTPSConnection"` becomes `"https_connection"`).
///
/// Args:
///     text: The CamelCase input string.
///
/// Returns:
///     str: snake_case string.
#[pyfunction]
pub fn camel_to_snake(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    let chars: Vec<char> = text.chars().collect();

    for (i, &ch) in chars.iter().enumerate() {
        if ch.is_uppercase() {
            if i > 0 {
                let prev = chars[i - 1];
                // Insert underscore before an uppercase that follows:
                // - a lowercase letter: `camelCase` -> `camel_Case`
                // - a digit: `item2Group` -> `item2_Group`
                // - an uppercase when the NEXT char is lowercase (acronym boundary):
                //   `HTTPSConn` -> `HTTPS_Conn`
                if prev.is_lowercase() || prev.is_ascii_digit() {
                    out.push('_');
                } else if prev.is_uppercase() {
                    // Check if the next char is lowercase — marks end of acronym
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

/// Convert a snake_case string to CamelCase (PascalCase) or camelCase.
///
/// Splits on underscores and capitalises the first letter of each segment.
/// When `upper` is `false`, the very first character is kept lowercase
/// (camelCase).
///
/// Args:
///     text:  The snake_case input string.
///     upper: If `true` (default), produce PascalCase.  If `false`, produce camelCase.
///
/// Returns:
///     str: CamelCase or camelCase string.
#[pyfunction]
#[pyo3(signature = (text, upper=true))]
pub fn snake_to_camel(text: &str, upper: bool) -> String {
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

// ---------------------------------------------------------------------------
// Module registration helper
// ---------------------------------------------------------------------------

/// Register all text utility functions onto the parent PyModule.
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(slugify, m)?)?;
    m.add_function(wrap_pyfunction!(normalize_unicode, m)?)?;
    m.add_function(wrap_pyfunction!(escape_html, m)?)?;
    m.add_function(wrap_pyfunction!(unescape_html, m)?)?;
    m.add_function(wrap_pyfunction!(truncate, m)?)?;
    m.add_function(wrap_pyfunction!(strip_html, m)?)?;
    m.add_function(wrap_pyfunction!(camel_to_snake, m)?)?;
    m.add_function(wrap_pyfunction!(snake_to_camel, m)?)?;
    Ok(())
}
