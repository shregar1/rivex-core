//! Encoding provider traits definition.

use pyo3::prelude::*;
use pyo3::types::PyDict;

/// Trait defining the contract for core encoding operations (Base64, Hex, URL).
pub trait EncodingProviderTrait: Send + Sync {
    fn b64_encode(&self, data: &[u8]) -> String;
    fn b64_decode(&self, py: Python<'_>, data: &str) -> PyResult<PyObject>;
    fn b64url_encode(&self, data: &[u8]) -> String;
    fn b64url_decode(&self, py: Python<'_>, data: &str) -> PyResult<PyObject>;
    fn hex_encode(&self, data: &[u8]) -> String;
    fn hex_decode(&self, py: Python<'_>, data: &str) -> PyResult<PyObject>;
    fn url_encode(&self, text: &str) -> String;
    fn url_decode(&self, text: &str) -> PyResult<String>;
}

/// Trait defining the contract for extended encoding operations (Multipart, Query String, JWT).
pub trait EncodingExtProviderTrait: Send + Sync {
    fn parse_multipart_raw(&self, py: Python<'_>, body: Vec<u8>, boundary: String) -> PyResult<String>;
    fn parse_query_string_ext(&self, py: Python<'_>, query: String) -> PyResult<PyObject>;
    fn build_query_string(&self, py: Python<'_>, params: &Bound<'_, PyDict>) -> PyResult<String>;
    fn jwt_encode_alg(&self, py: Python<'_>, payload_json: String, secret: String, algorithm: &str) -> PyResult<String>;
    fn jwt_decode_alg(&self, py: Python<'_>, token: String, secret: String, algorithm: &str, validate: bool) -> PyResult<String>;
}
