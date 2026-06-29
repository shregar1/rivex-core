//! Fast encoding utilities — Base64, hex, URL percent-encoding.

use base64ct::{Base64, Base64Unpadded, Base64Url, Base64UrlUnpadded, Encoding};
use percent_encoding::{percent_decode_str, utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
use pyo3::prelude::*;
use pyo3::types::PyBytes;

// RFC 3986 unreserved characters: ALPHA / DIGIT / "-" / "." / "_" / "~"
// We start from NON_ALPHANUMERIC (encodes everything except [A-Za-z0-9]) and
// remove the four characters that RFC 3986 Section 2.3 marks as unreserved.
const RFC3986: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

// ---------------------------------------------------------------------------
// Base64 — standard (RFC 4648 Section 4)
// ---------------------------------------------------------------------------

/// Encode bytes to a standard Base64 string (with padding).
#[pyfunction]
#[pyo3(signature = (data))]
pub fn b64_encode(data: &[u8]) -> String {
    Base64::encode_string(data)
}

/// Decode a standard Base64 string to bytes.
///
/// Accepts both padded and unpadded input.
#[pyfunction]
#[pyo3(signature = (data))]
pub fn b64_decode(py: Python<'_>, data: &str) -> PyResult<PyObject> {
    // Try padded first, then unpadded — this matches the permissive
    // behaviour callers typically expect.
    let bytes = Base64::decode_vec(data)
        .or_else(|_| Base64Unpadded::decode_vec(data))
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(format!("base64 decode error: {}", e)))?;
    Ok(PyBytes::new_bound(py, &bytes).into())
}

// ---------------------------------------------------------------------------
// Base64 — URL-safe (RFC 4648 Section 5, no padding)
// ---------------------------------------------------------------------------

/// Encode bytes to a URL-safe Base64 string (no padding).
#[pyfunction]
#[pyo3(signature = (data))]
pub fn b64url_encode(data: &[u8]) -> String {
    Base64UrlUnpadded::encode_string(data)
}

/// Decode a URL-safe Base64 string to bytes.
///
/// Accepts both padded and unpadded input.
#[pyfunction]
#[pyo3(signature = (data))]
pub fn b64url_decode(py: Python<'_>, data: &str) -> PyResult<PyObject> {
    let bytes = Base64UrlUnpadded::decode_vec(data)
        .or_else(|_| Base64Url::decode_vec(data))
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(format!("base64url decode error: {}", e)))?;
    Ok(PyBytes::new_bound(py, &bytes).into())
}

// ---------------------------------------------------------------------------
// Hex
// ---------------------------------------------------------------------------

/// Encode bytes to a lowercase hex string.
#[pyfunction]
#[pyo3(signature = (data))]
pub fn hex_encode(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len() * 2);
    for &byte in data {
        out.push(HEX_CHARS[(byte >> 4) as usize]);
        out.push(HEX_CHARS[(byte & 0x0f) as usize]);
    }
    out
}

const HEX_CHARS: [char; 16] = [
    '0', '1', '2', '3', '4', '5', '6', '7',
    '8', '9', 'a', 'b', 'c', 'd', 'e', 'f',
];

/// Decode a hex string to bytes.
///
/// Accepts both uppercase and lowercase hex characters.
#[pyfunction]
#[pyo3(signature = (data))]
pub fn hex_decode(py: Python<'_>, data: &str) -> PyResult<PyObject> {
    let data = data.as_bytes();
    if data.len() % 2 != 0 {
        return Err(pyo3::exceptions::PyValueError::new_err(
            "hex decode error: odd-length string",
        ));
    }
    let mut out = Vec::with_capacity(data.len() / 2);
    for chunk in data.chunks(2) {
        let hi = hex_nibble(chunk[0])?;
        let lo = hex_nibble(chunk[1])?;
        out.push((hi << 4) | lo);
    }
    Ok(PyBytes::new_bound(py, &out).into())
}

#[inline]
fn hex_nibble(c: u8) -> PyResult<u8> {
    match c {
        b'0'..=b'9' => Ok(c - b'0'),
        b'a'..=b'f' => Ok(c - b'a' + 10),
        b'A'..=b'F' => Ok(c - b'A' + 10),
        _ => Err(pyo3::exceptions::PyValueError::new_err(format!(
            "hex decode error: invalid character '{}'",
            c as char,
        ))),
    }
}

// ---------------------------------------------------------------------------
// URL percent-encoding (RFC 3986)
// ---------------------------------------------------------------------------

/// Percent-encode a string following RFC 3986.
///
/// Unreserved characters (A-Z, a-z, 0-9, `-`, `.`, `_`, `~`) are not encoded.
#[pyfunction]
#[pyo3(signature = (text))]
pub fn url_encode(text: &str) -> String {
    utf8_percent_encode(text, RFC3986).to_string()
}

/// Percent-decode a string.
#[pyfunction]
#[pyo3(signature = (text))]
pub fn url_decode(text: &str) -> PyResult<String> {
    percent_decode_str(text)
        .decode_utf8()
        .map(|s| s.into_owned())
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(format!("url decode error: {}", e)))
}
