//! Rust-native validators — email, URL, IP, UUID, JSON Schema.

use pyo3::prelude::*;
use std::net::IpAddr;
use std::sync::LazyLock;

// ---------------------------------------------------------------------------
// Compiled regexes (built once, reused across calls)
// ---------------------------------------------------------------------------

/// RFC 5322 email regex — validates the structural form of an email address.
///
/// Matches `local-part@domain` where:
///   - local-part: alphanumerics plus `.!#$%&'*+/=?^_`{|}~-`
///   - domain: one or more labels separated by `.`, each starting with an
///     alphanumeric character.
///
/// Does **not** perform DNS resolution or mailbox verification.
static EMAIL_RE: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(
        r"(?i)^[a-z0-9.!#$%&'*+/=?^_`{|}~-]+@[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?(?:\.[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?)*$",
    )
    .expect("email regex must compile")
});

/// UUID regex — matches the canonical 8-4-4-4-12 hex format (any version).
static UUID_RE: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(
        r"(?i)^[0-9a-f]{8}-[0-9a-f]{4}-[1-5][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$",
    )
    .expect("uuid regex must compile")
});

/// Phone number regex — allows digits, `+`, `-`, spaces, and parentheses.
static PHONE_RE: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(r"^[+\d][\d\s\-()]*$").expect("phone regex must compile")
});

// ---------------------------------------------------------------------------
// PyO3 exposed functions
// ---------------------------------------------------------------------------

/// Validate an email address against RFC 5322 structure.
///
/// Checks the syntactic form only — no DNS or SMTP verification is performed.
///
/// Args:
///     email: The email address string to validate.
///
/// Returns:
///     bool: `True` if the email matches the RFC 5322 structural pattern.
#[pyfunction]
pub fn validate_email(email: &str) -> bool {
    // Quick length guard: RFC 5321 limits the total to 254 octets.
    if email.is_empty() || email.len() > 254 {
        return false;
    }
    EMAIL_RE.is_match(email)
}

/// Validate a URL structure (scheme and host are required).
///
/// Uses the `url` crate's WHATWG URL parser under the hood.
///
/// Args:
///     url: The URL string to validate.
///
/// Returns:
///     bool: `True` if the URL has a valid scheme and a non-empty host.
#[pyfunction]
pub fn validate_url(input: &str) -> bool {
    match url::Url::parse(input) {
        Ok(parsed) => parsed.has_host(),
        Err(_) => false,
    }
}

/// Validate an IPv4 or IPv6 address.
///
/// Args:
///     addr: The IP address string to validate.
///
/// Returns:
///     bool: `True` if the string is a valid IPv4 or IPv6 address.
#[pyfunction]
pub fn validate_ip(addr: &str) -> bool {
    addr.parse::<IpAddr>().is_ok()
}

/// Validate a UUID string (versions 1–5, canonical 8-4-4-4-12 hex format).
///
/// Args:
///     value: The UUID string to validate.
///
/// Returns:
///     bool: `True` if the string matches the UUID format.
#[pyfunction]
pub fn validate_uuid(value: &str) -> bool {
    UUID_RE.is_match(value)
}

/// Validate JSON data against a JSON Schema.
///
/// Both arguments are JSON-encoded strings. Returns a tuple of
/// `(valid, error_message)` where `error_message` is `None` when
/// validation succeeds.
///
/// Args:
///     data_json: The JSON data to validate (as a string).
///     schema_json: The JSON Schema to validate against (as a string).
///
/// Returns:
///     tuple[bool, str | None]: `(True, None)` on success, or
///     `(False, "error description")` on failure.
///
/// Raises:
///     ValueError: If either JSON string cannot be parsed.
#[pyfunction]
pub fn validate_json_schema(data_json: &str, schema_json: &str) -> PyResult<(bool, Option<String>)> {
    let data: serde_json::Value = serde_json::from_str(data_json).map_err(|e| {
        pyo3::exceptions::PyValueError::new_err(format!("invalid data JSON: {}", e))
    })?;
    let schema: serde_json::Value = serde_json::from_str(schema_json).map_err(|e| {
        pyo3::exceptions::PyValueError::new_err(format!("invalid schema JSON: {}", e))
    })?;

    let validator = jsonschema::validator_for(&schema).map_err(|e| {
        pyo3::exceptions::PyValueError::new_err(format!("invalid JSON Schema: {}", e))
    })?;

    match validator.validate(&data) {
        Ok(()) => Ok((true, None)),
        Err(e) => Ok((false, Some(e.to_string()))),
    }
}

/// Check whether a string contains only ASCII characters.
///
/// Args:
///     text: The string to check.
///
/// Returns:
///     bool: `True` if every byte is in the ASCII range (0–127).
#[pyfunction]
pub fn is_ascii(text: &str) -> bool {
    text.is_ascii()
}

/// Basic phone number validation.
///
/// Accepts digits, `+`, `-`, spaces, and parentheses. The total number of
/// digit characters must be between 7 and 15 (inclusive), matching the
/// ITU-T E.164 range.
///
/// Args:
///     phone: The phone number string to validate.
///
/// Returns:
///     bool: `True` if the phone number passes basic structural validation.
#[pyfunction]
pub fn validate_phone(phone: &str) -> bool {
    if phone.is_empty() {
        return false;
    }
    if !PHONE_RE.is_match(phone) {
        return false;
    }
    let digit_count = phone.chars().filter(|c| c.is_ascii_digit()).count();
    (7..=15).contains(&digit_count)
}
