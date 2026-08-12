//! Standard EncodingProvider implementation.

use base64ct::{Base64, Base64Unpadded, Base64Url, Base64UrlUnpadded, Encoding};
use percent_encoding::{percent_decode_str, utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
use pyo3::prelude::*;
use pyo3::types::PyBytes;

use super::abstraction::EncodingProviderTrait;

const RFC3986: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

const HEX_CHARS: [char; 16] = [
    '0', '1', '2', '3', '4', '5', '6', '7',
    '8', '9', 'a', 'b', 'c', 'd', 'e', 'f',
];

pub struct StandardEncodingProvider;

impl StandardEncodingProvider {
    pub fn new() -> Self {
        Self
    }
}

impl Default for StandardEncodingProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl EncodingProviderTrait for StandardEncodingProvider {
    fn b64_encode(&self, data: &[u8]) -> String {
        Base64::encode_string(data)
    }

    fn b64_decode(&self, py: Python<'_>, data: &str) -> PyResult<PyObject> {
        let bytes = Base64::decode_vec(data)
            .or_else(|_| Base64Unpadded::decode_vec(data))
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(format!("base64 decode error: {}", e)))?;
        Ok(PyBytes::new_bound(py, &bytes).into())
    }

    fn b64url_encode(&self, data: &[u8]) -> String {
        Base64UrlUnpadded::encode_string(data)
    }

    fn b64url_decode(&self, py: Python<'_>, data: &str) -> PyResult<PyObject> {
        let bytes = Base64UrlUnpadded::decode_vec(data)
            .or_else(|_| Base64Url::decode_vec(data))
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(format!("base64url decode error: {}", e)))?;
        Ok(PyBytes::new_bound(py, &bytes).into())
    }

    fn hex_encode(&self, data: &[u8]) -> String {
        let mut out = String::with_capacity(data.len() * 2);
        for &byte in data {
            out.push(HEX_CHARS[(byte >> 4) as usize]);
            out.push(HEX_CHARS[(byte & 0x0f) as usize]);
        }
        out
    }

    fn hex_decode(&self, py: Python<'_>, data: &str) -> PyResult<PyObject> {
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

    fn url_encode(&self, text: &str) -> String {
        utf8_percent_encode(text, RFC3986).to_string()
    }

    fn url_decode(&self, text: &str) -> PyResult<String> {
        percent_decode_str(text)
            .decode_utf8()
            .map(|s| s.into_owned())
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(format!("url decode error: {}", e)))
    }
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
