//! Encoding PyO3 module functions and registration.

pub mod abstraction;
pub mod providers;

use pyo3::prelude::*;
use pyo3::types::PyDict;
use providers::extended_provider::ExtendedEncodingProvider;
use providers::standard_provider::StandardEncodingProvider;
use providers::abstraction::{EncodingExtProviderTrait, EncodingProviderTrait};

// ---------------------------------------------------------------------------
// Base64
// ---------------------------------------------------------------------------

#[pyfunction]
#[pyo3(signature = (data))]
pub fn b64_encode(data: &[u8]) -> String {
    let provider = StandardEncodingProvider::new();
    provider.b64_encode(data)
}

#[pyfunction]
#[pyo3(signature = (data))]
pub fn b64_decode(py: Python<'_>, data: &str) -> PyResult<PyObject> {
    let provider = StandardEncodingProvider::new();
    provider.b64_decode(py, data)
}

#[pyfunction]
#[pyo3(signature = (data))]
pub fn b64url_encode(data: &[u8]) -> String {
    let provider = StandardEncodingProvider::new();
    provider.b64url_encode(data)
}

#[pyfunction]
#[pyo3(signature = (data))]
pub fn b64url_decode(py: Python<'_>, data: &str) -> PyResult<PyObject> {
    let provider = StandardEncodingProvider::new();
    provider.b64url_decode(py, data)
}

// ---------------------------------------------------------------------------
// Hex
// ---------------------------------------------------------------------------

#[pyfunction]
#[pyo3(signature = (data))]
pub fn hex_encode(data: &[u8]) -> String {
    let provider = StandardEncodingProvider::new();
    provider.hex_encode(data)
}

#[pyfunction]
#[pyo3(signature = (data))]
pub fn hex_decode(py: Python<'_>, data: &str) -> PyResult<PyObject> {
    let provider = StandardEncodingProvider::new();
    provider.hex_decode(py, data)
}

// ---------------------------------------------------------------------------
// URL percent-encoding
// ---------------------------------------------------------------------------

#[pyfunction]
#[pyo3(signature = (text))]
pub fn url_encode(text: &str) -> String {
    let provider = StandardEncodingProvider::new();
    provider.url_encode(text)
}

#[pyfunction]
#[pyo3(signature = (text))]
pub fn url_decode(text: &str) -> PyResult<String> {
    let provider = StandardEncodingProvider::new();
    provider.url_decode(text)
}

// ---------------------------------------------------------------------------
// Multipart, Query String, JWT
// ---------------------------------------------------------------------------

#[pyfunction]
#[pyo3(signature = (body, boundary))]
pub fn parse_multipart_raw(py: Python<'_>, body: Vec<u8>, boundary: String) -> PyResult<String> {
    let provider = ExtendedEncodingProvider::new();
    provider.parse_multipart_raw(py, body, boundary)
}

#[pyfunction]
#[pyo3(signature = (query))]
pub fn parse_query_string_ext(py: Python<'_>, query: String) -> PyResult<PyObject> {
    let provider = ExtendedEncodingProvider::new();
    provider.parse_query_string_ext(py, query)
}

#[pyfunction]
#[pyo3(signature = (params))]
pub fn build_query_string(py: Python<'_>, params: &Bound<'_, PyDict>) -> PyResult<String> {
    let provider = ExtendedEncodingProvider::new();
    provider.build_query_string(py, params)
}

#[pyfunction]
#[pyo3(signature = (payload_json, secret, algorithm="HS256"))]
pub fn jwt_encode_alg(
    py: Python<'_>,
    payload_json: String,
    secret: String,
    algorithm: &str,
) -> PyResult<String> {
    let provider = ExtendedEncodingProvider::new();
    provider.jwt_encode_alg(py, payload_json, secret, algorithm)
}

#[pyfunction]
#[pyo3(signature = (token, secret, algorithm="HS256", validate=true))]
pub fn jwt_decode_alg(
    py: Python<'_>,
    token: String,
    secret: String,
    algorithm: &str,
    validate: bool,
) -> PyResult<String> {
    let provider = ExtendedEncodingProvider::new();
    provider.jwt_decode_alg(py, token, secret, algorithm, validate)
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(b64_encode, m)?)?;
    m.add_function(wrap_pyfunction!(b64_decode, m)?)?;
    m.add_function(wrap_pyfunction!(b64url_encode, m)?)?;
    m.add_function(wrap_pyfunction!(b64url_decode, m)?)?;
    m.add_function(wrap_pyfunction!(hex_encode, m)?)?;
    m.add_function(wrap_pyfunction!(hex_decode, m)?)?;
    m.add_function(wrap_pyfunction!(url_encode, m)?)?;
    m.add_function(wrap_pyfunction!(url_decode, m)?)?;
    m.add_function(wrap_pyfunction!(parse_query_string_ext, m)?)?;
    m.add_function(wrap_pyfunction!(build_query_string, m)?)?;
    m.add_function(wrap_pyfunction!(parse_multipart_raw, m)?)?;
    m.add_function(wrap_pyfunction!(jwt_encode_alg, m)?)?;
    m.add_function(wrap_pyfunction!(jwt_decode_alg, m)?)?;
    Ok(())
}
