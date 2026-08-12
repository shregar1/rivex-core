//! Crypto functionsPyO3 wrapper & module registration.

pub mod abstraction;
pub mod algorithms;

use pyo3::prelude::*;
use pyo3::types::PyBytes;
use sha2::Sha256;

use algorithms::aes_gcm::AesGcmAlgorithm;
use algorithms::ed25519::Ed25519Algorithm;
use algorithms::hmac::{HmacSha256Algorithm, HmacSha512Algorithm};
use algorithms::sha256::Sha256Algorithm;
use algorithms::sha512::Sha512Algorithm;
use algorithms::abstraction::{CipherAlgorithmTrait, DigestAlgorithmTrait, HmacAlgorithmTrait, SignatureAlgorithmTrait};

// ---------------------------------------------------------------------------
// SHA digests pyfunctions
// ---------------------------------------------------------------------------

#[pyfunction]
#[pyo3(signature = (data))]
fn sha256(py: Python<'_>, data: Vec<u8>) -> String {
    let algo = Sha256Algorithm::new();
    algo.digest(py, &data)
}

#[pyfunction]
#[pyo3(signature = (data))]
fn sha512(py: Python<'_>, data: Vec<u8>) -> String {
    let algo = Sha512Algorithm::new();
    algo.digest(py, &data)
}

#[pyfunction]
#[pyo3(signature = (data))]
fn sha256_bytes(py: Python<'_>, data: Vec<u8>) -> PyObject {
    let algo = Sha256Algorithm::new();
    algo.digest_bytes(py, &data)
}

#[pyfunction]
#[pyo3(signature = (data))]
fn sha512_bytes(py: Python<'_>, data: Vec<u8>) -> PyObject {
    let algo = Sha512Algorithm::new();
    algo.digest_bytes(py, &data)
}

// ---------------------------------------------------------------------------
// HMAC pyfunctions
// ---------------------------------------------------------------------------

#[pyfunction]
#[pyo3(signature = (key, message))]
fn hmac_sha256(py: Python<'_>, key: Vec<u8>, message: Vec<u8>) -> PyResult<String> {
    let algo = HmacSha256Algorithm::new();
    algo.hmac(py, &key, &message)
}

#[pyfunction]
#[pyo3(signature = (key, message))]
fn hmac_sha512(py: Python<'_>, key: Vec<u8>, message: Vec<u8>) -> PyResult<String> {
    let algo = HmacSha512Algorithm::new();
    algo.hmac(py, &key, &message)
}

#[pyfunction]
#[pyo3(signature = (key, message))]
fn hmac_sha256_bytes(py: Python<'_>, key: Vec<u8>, message: Vec<u8>) -> PyResult<PyObject> {
    let algo = HmacSha256Algorithm::new();
    algo.hmac_bytes(py, &key, &message)
}

#[pyfunction]
#[pyo3(signature = (key, message))]
fn hmac_sha512_bytes(py: Python<'_>, key: Vec<u8>, message: Vec<u8>) -> PyResult<PyObject> {
    let algo = HmacSha512Algorithm::new();
    algo.hmac_bytes(py, &key, &message)
}

#[pyfunction]
#[pyo3(signature = (key, message, signature))]
fn hmac_sha256_verify(py: Python<'_>, key: Vec<u8>, message: Vec<u8>, signature: String) -> PyResult<bool> {
    let algo = HmacSha256Algorithm::new();
    algo.verify(py, &key, &message, &signature)
}

#[pyfunction]
#[pyo3(signature = (key, message, signature))]
fn hmac_sha512_verify(py: Python<'_>, key: Vec<u8>, message: Vec<u8>, signature: String) -> PyResult<bool> {
    let algo = HmacSha512Algorithm::new();
    algo.verify(py, &key, &message, &signature)
}

// ---------------------------------------------------------------------------
// AES-256-GCM pyfunctions
// ---------------------------------------------------------------------------

#[pyfunction]
#[pyo3(signature = (key, plaintext))]
fn aes_gcm_encrypt(py: Python<'_>, key: Vec<u8>, plaintext: Vec<u8>) -> PyResult<PyObject> {
    let algo = AesGcmAlgorithm::new();
    algo.encrypt(py, &key, &plaintext)
}

#[pyfunction]
#[pyo3(signature = (key, data))]
fn aes_gcm_decrypt(py: Python<'_>, key: Vec<u8>, data: Vec<u8>) -> PyResult<PyObject> {
    let algo = AesGcmAlgorithm::new();
    algo.decrypt(py, &key, &data)
}

// ---------------------------------------------------------------------------
// PBKDF2 pyfunctions
// ---------------------------------------------------------------------------

#[pyfunction]
#[pyo3(signature = (password, salt, iterations=100_000, key_length=32))]
fn pbkdf2_derive(
    py: Python<'_>,
    password: Vec<u8>,
    salt: Vec<u8>,
    iterations: u32,
    key_length: usize,
) -> PyResult<PyObject> {
    let result = py.allow_threads(|| {
        let mut output = vec![0u8; key_length];
        pbkdf2::pbkdf2_hmac::<Sha256>(&password, &salt, iterations, &mut output);
        Ok::<Vec<u8>, pyo3::PyErr>(output)
    })?;
    Ok(PyBytes::new_bound(py, &result).into())
}

#[pyfunction]
#[pyo3(signature = (password, salt, iterations, expected_key))]
fn pbkdf2_verify(
    py: Python<'_>,
    password: Vec<u8>,
    salt: Vec<u8>,
    iterations: u32,
    expected_key: Vec<u8>,
) -> bool {
    py.allow_threads(|| {
        let mut output = vec![0u8; expected_key.len()];
        pbkdf2::pbkdf2_hmac::<Sha256>(&password, &salt, iterations, &mut output);
        output.len() == expected_key.len()
            && output
                .iter()
                .zip(expected_key.iter())
                .fold(0u8, |acc, (a, b)| acc | (a ^ b))
                == 0
    })
}

// ---------------------------------------------------------------------------
// Secure random pyfunctions
// ---------------------------------------------------------------------------

#[pyfunction]
#[pyo3(signature = (n))]
fn random_bytes(py: Python<'_>, n: usize) -> PyResult<PyObject> {
    let result = py.allow_threads(|| -> Result<Vec<u8>, pyo3::PyErr> {
        let mut buf = vec![0u8; n];
        getrandom::getrandom(&mut buf)
            .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?;
        Ok(buf)
    })?;
    Ok(PyBytes::new_bound(py, &result).into())
}

#[pyfunction]
#[pyo3(signature = (n_bytes=32))]
fn random_token(py: Python<'_>, n_bytes: usize) -> PyResult<String> {
    py.allow_threads(|| {
        let mut buf = vec![0u8; n_bytes];
        getrandom::getrandom(&mut buf)
            .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?;
        Ok(base64url_encode_no_pad(&buf))
    })
}

const HEX_LUT: &[u8; 16] = b"0123456789abcdef";

fn to_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        s.push(HEX_LUT[(b >> 4) as usize] as char);
        s.push(HEX_LUT[(b & 0x0f) as usize] as char);
    }
    s
}

#[pyfunction]
#[pyo3(signature = (n_bytes=32))]
fn random_hex(py: Python<'_>, n_bytes: usize) -> PyResult<String> {
    py.allow_threads(|| {
        let mut buf = vec![0u8; n_bytes];
        getrandom::getrandom(&mut buf)
            .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?;
        Ok(to_hex(&buf))
    })
}

fn base64url_encode_no_pad(data: &[u8]) -> String {
    use base64ct::{Base64UrlUnpadded, Encoding};
    Base64UrlUnpadded::encode_string(data)
}

// ---------------------------------------------------------------------------
// Ed25519 pyfunctions
// ---------------------------------------------------------------------------

#[pyfunction]
fn ed25519_keygen(py: Python<'_>) -> PyObject {
    let algo = Ed25519Algorithm::new();
    algo.keygen(py)
}

#[pyfunction]
#[pyo3(signature = (private_key, message))]
fn ed25519_sign(py: Python<'_>, private_key: Vec<u8>, message: Vec<u8>) -> PyResult<PyObject> {
    let algo = Ed25519Algorithm::new();
    algo.sign(py, &private_key, &message)
}

#[pyfunction]
#[pyo3(signature = (public_key, message, signature))]
fn ed25519_verify(
    py: Python<'_>,
    public_key: Vec<u8>,
    message: Vec<u8>,
    signature: Vec<u8>,
) -> PyResult<bool> {
    let algo = Ed25519Algorithm::new();
    algo.verify(py, &public_key, &message, &signature)
}

// ---------------------------------------------------------------------------
// Module registration helper
// ---------------------------------------------------------------------------

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(sha256, m)?)?;
    m.add_function(wrap_pyfunction!(sha512, m)?)?;
    m.add_function(wrap_pyfunction!(sha256_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(sha512_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(hmac_sha256, m)?)?;
    m.add_function(wrap_pyfunction!(hmac_sha512, m)?)?;
    m.add_function(wrap_pyfunction!(hmac_sha256_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(hmac_sha512_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(hmac_sha256_verify, m)?)?;
    m.add_function(wrap_pyfunction!(hmac_sha512_verify, m)?)?;
    m.add_function(wrap_pyfunction!(aes_gcm_encrypt, m)?)?;
    m.add_function(wrap_pyfunction!(aes_gcm_decrypt, m)?)?;
    m.add_function(wrap_pyfunction!(pbkdf2_derive, m)?)?;
    m.add_function(wrap_pyfunction!(pbkdf2_verify, m)?)?;
    m.add_function(wrap_pyfunction!(random_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(random_token, m)?)?;
    m.add_function(wrap_pyfunction!(random_hex, m)?)?;
    m.add_function(wrap_pyfunction!(ed25519_keygen, m)?)?;
    m.add_function(wrap_pyfunction!(ed25519_sign, m)?)?;
    m.add_function(wrap_pyfunction!(ed25519_verify, m)?)?;
    Ok(())
}
