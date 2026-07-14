//! HMAC and SHA digest functions — Rust-accelerated, GIL-released.
//!
//! Exposes to Python:
//!
//! - `sha256(data)` → hex digest
//! - `sha512(data)` → hex digest
//! - `sha256_bytes(data)` → raw 32-byte digest
//! - `sha512_bytes(data)` → raw 64-byte digest
//! - `hmac_sha256(key, message)` → hex digest
//! - `hmac_sha512(key, message)` → hex digest
//! - `hmac_sha256_bytes(key, message)` → raw bytes
//! - `hmac_sha512_bytes(key, message)` → raw bytes
//! - `hmac_sha256_verify(key, message, signature)` → bool
//! - `hmac_sha512_verify(key, message, signature)` → bool
//!
//! All operations release the GIL via `py.allow_threads`.

use hmac::{Hmac, Mac};
use pyo3::prelude::*;
use pyo3::types::PyBytes;
use sha2::{Digest, Sha256, Sha512};

type HmacSha256 = Hmac<Sha256>;
type HmacSha512 = Hmac<Sha512>;

// ---------------------------------------------------------------------------
// Hex helper
// ---------------------------------------------------------------------------

const HEX_LUT: &[u8; 16] = b"0123456789abcdef";

fn to_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        s.push(HEX_LUT[(b >> 4) as usize] as char);
        s.push(HEX_LUT[(b & 0x0f) as usize] as char);
    }
    s
}

fn from_hex(hex: &str) -> Option<Vec<u8>> {
    if hex.len() % 2 != 0 {
        return None;
    }
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).ok())
        .collect()
}

// ---------------------------------------------------------------------------
// SHA digests
// ---------------------------------------------------------------------------

/// Compute SHA-256 hash of the input data. Returns a hex string.
///
/// Accepts `str` or `bytes`. The GIL is released during hashing.
#[pyfunction]
#[pyo3(signature = (data))]
fn sha256(py: Python<'_>, data: Vec<u8>) -> String {
    py.allow_threads(|| {
        let digest = Sha256::digest(&data);
        to_hex(&digest)
    })
}

/// Compute SHA-512 hash of the input data. Returns a hex string.
#[pyfunction]
#[pyo3(signature = (data))]
fn sha512(py: Python<'_>, data: Vec<u8>) -> String {
    py.allow_threads(|| {
        let digest = Sha512::digest(&data);
        to_hex(&digest)
    })
}

/// Compute SHA-256 hash. Returns raw 32 bytes.
#[pyfunction]
#[pyo3(signature = (data))]
fn sha256_bytes(py: Python<'_>, data: Vec<u8>) -> PyObject {
    let result = py.allow_threads(|| Sha256::digest(&data).to_vec());
    PyBytes::new_bound(py, &result).into()
}

/// Compute SHA-512 hash. Returns raw 64 bytes.
#[pyfunction]
#[pyo3(signature = (data))]
fn sha512_bytes(py: Python<'_>, data: Vec<u8>) -> PyObject {
    let result = py.allow_threads(|| Sha512::digest(&data).to_vec());
    PyBytes::new_bound(py, &result).into()
}

// ---------------------------------------------------------------------------
// HMAC
// ---------------------------------------------------------------------------

/// Compute HMAC-SHA256 of message using key. Returns hex string.
///
/// Both key and message accept `str` or `bytes`.
#[pyfunction]
#[pyo3(signature = (key, message))]
fn hmac_sha256(py: Python<'_>, key: Vec<u8>, message: Vec<u8>) -> PyResult<String> {
    py.allow_threads(|| {
        let mut mac = <HmacSha256 as Mac>::new_from_slice(&key)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        mac.update(&message);
        let result = mac.finalize().into_bytes();
        Ok(to_hex(&result))
    })
}

/// Compute HMAC-SHA512 of message using key. Returns hex string.
#[pyfunction]
#[pyo3(signature = (key, message))]
fn hmac_sha512(py: Python<'_>, key: Vec<u8>, message: Vec<u8>) -> PyResult<String> {
    py.allow_threads(|| {
        let mut mac = <HmacSha512 as Mac>::new_from_slice(&key)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        mac.update(&message);
        let result = mac.finalize().into_bytes();
        Ok(to_hex(&result))
    })
}

/// Compute HMAC-SHA256 of message using key. Returns raw bytes.
#[pyfunction]
#[pyo3(signature = (key, message))]
fn hmac_sha256_bytes(py: Python<'_>, key: Vec<u8>, message: Vec<u8>) -> PyResult<PyObject> {
    let result = py.allow_threads(|| -> Result<Vec<u8>, pyo3::PyErr> {
        let mut mac = <HmacSha256 as Mac>::new_from_slice(&key)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        mac.update(&message);
        Ok(mac.finalize().into_bytes().to_vec())
    })?;
    Ok(PyBytes::new_bound(py, &result).into())
}

/// Compute HMAC-SHA512 of message using key. Returns raw bytes.
#[pyfunction]
#[pyo3(signature = (key, message))]
fn hmac_sha512_bytes(py: Python<'_>, key: Vec<u8>, message: Vec<u8>) -> PyResult<PyObject> {
    let result = py.allow_threads(|| -> Result<Vec<u8>, pyo3::PyErr> {
        let mut mac = <HmacSha512 as Mac>::new_from_slice(&key)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        mac.update(&message);
        Ok(mac.finalize().into_bytes().to_vec())
    })?;
    Ok(PyBytes::new_bound(py, &result).into())
}

/// Verify an HMAC-SHA256 signature (constant-time comparison).
///
/// `signature` is a hex string.
#[pyfunction]
#[pyo3(signature = (key, message, signature))]
fn hmac_sha256_verify(py: Python<'_>, key: Vec<u8>, message: Vec<u8>, signature: String) -> PyResult<bool> {
    py.allow_threads(|| {
        let expected = from_hex(&signature).ok_or_else(|| {
            pyo3::exceptions::PyValueError::new_err("invalid hex signature")
        })?;
        let mut mac = <HmacSha256 as Mac>::new_from_slice(&key)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        mac.update(&message);
        Ok(mac.verify_slice(&expected).is_ok())
    })
}

/// Verify an HMAC-SHA512 signature (constant-time comparison).
///
/// `signature` is a hex string.
#[pyfunction]
#[pyo3(signature = (key, message, signature))]
fn hmac_sha512_verify(py: Python<'_>, key: Vec<u8>, message: Vec<u8>, signature: String) -> PyResult<bool> {
    py.allow_threads(|| {
        let expected = from_hex(&signature).ok_or_else(|| {
            pyo3::exceptions::PyValueError::new_err("invalid hex signature")
        })?;
        let mut mac = <HmacSha512 as Mac>::new_from_slice(&key)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        mac.update(&message);
        Ok(mac.verify_slice(&expected).is_ok())
    })
}

// ---------------------------------------------------------------------------
// AES-256-GCM encrypt / decrypt
// ---------------------------------------------------------------------------

use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};

/// Encrypt plaintext with AES-256-GCM.
///
/// Returns `nonce || ciphertext || tag` as bytes (12 + len + 16 bytes).
/// Key must be exactly 32 bytes.
#[pyfunction]
#[pyo3(signature = (key, plaintext))]
fn aes_gcm_encrypt(py: Python<'_>, key: Vec<u8>, plaintext: Vec<u8>) -> PyResult<PyObject> {
    let result = py.allow_threads(|| -> Result<Vec<u8>, pyo3::PyErr> {
        if key.len() != 32 {
            return Err(pyo3::exceptions::PyValueError::new_err(
                "AES-256-GCM key must be exactly 32 bytes",
            ));
        }
        let cipher = Aes256Gcm::new_from_slice(&key)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;

        let mut nonce_bytes = [0u8; 12];
        getrandom::getrandom(&mut nonce_bytes)
            .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?;
        let nonce = Nonce::from_slice(&nonce_bytes);

        let ciphertext = cipher
            .encrypt(nonce, plaintext.as_ref())
            .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?;

        // nonce (12) || ciphertext+tag
        let mut result = Vec::with_capacity(12 + ciphertext.len());
        result.extend_from_slice(&nonce_bytes);
        result.extend_from_slice(&ciphertext);
        Ok(result)
    })?;
    Ok(PyBytes::new_bound(py, &result).into())
}

/// Decrypt AES-256-GCM ciphertext.
///
/// Input format: `nonce (12 bytes) || ciphertext || tag (16 bytes)`.
/// Key must be exactly 32 bytes.
#[pyfunction]
#[pyo3(signature = (key, data))]
fn aes_gcm_decrypt(py: Python<'_>, key: Vec<u8>, data: Vec<u8>) -> PyResult<PyObject> {
    let result = py.allow_threads(|| -> Result<Vec<u8>, pyo3::PyErr> {
        if key.len() != 32 {
            return Err(pyo3::exceptions::PyValueError::new_err(
                "AES-256-GCM key must be exactly 32 bytes",
            ));
        }
        if data.len() < 12 + 16 {
            return Err(pyo3::exceptions::PyValueError::new_err(
                "ciphertext too short (need at least 28 bytes: 12 nonce + 16 tag)",
            ));
        }
        let cipher = Aes256Gcm::new_from_slice(&key)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;

        let nonce = Nonce::from_slice(&data[..12]);
        let plaintext = cipher
            .decrypt(nonce, &data[12..])
            .map_err(|_| pyo3::exceptions::PyValueError::new_err("decryption failed (invalid key or tampered data)"))?;
        Ok(plaintext)
    })?;
    Ok(PyBytes::new_bound(py, &result).into())
}

// ---------------------------------------------------------------------------
// PBKDF2 key derivation
// ---------------------------------------------------------------------------

/// Derive a key from a password using PBKDF2-HMAC-SHA256.
///
/// Returns raw derived key bytes.
///
/// Args:
///     password: The password bytes.
///     salt: The salt bytes (should be ≥16 bytes random).
///     iterations: Number of iterations (recommended ≥100_000).
///     key_length: Desired output key length in bytes (e.g., 32 for AES-256).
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

/// Verify a password against a PBKDF2-derived key.
///
/// Returns True if the password + salt + iterations produces the same key.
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
        // Constant-time comparison
        output.len() == expected_key.len()
            && output
                .iter()
                .zip(expected_key.iter())
                .fold(0u8, |acc, (a, b)| acc | (a ^ b))
                == 0
    })
}

// ---------------------------------------------------------------------------
// Secure random bytes / tokens
// ---------------------------------------------------------------------------

/// Generate cryptographically secure random bytes.
///
/// Args:
///     n: Number of bytes to generate.
///
/// Returns raw bytes.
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

/// Generate a URL-safe random token (base64url-encoded).
///
/// Args:
///     n_bytes: Number of random bytes (token will be ~4/3 × n_bytes chars).
///              Default 32 → 43-char token.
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

/// Generate a random hex token.
///
/// Args:
///     n_bytes: Number of random bytes (token will be 2 × n_bytes hex chars).
///              Default 32 → 64-char hex token.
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
// Ed25519 sign / verify
// ---------------------------------------------------------------------------

use ed25519_dalek::{Signer, SigningKey, Verifier, VerifyingKey};

/// Generate an Ed25519 keypair.
///
/// Returns (private_key_bytes, public_key_bytes) — 32 bytes each.
#[pyfunction]
fn ed25519_keygen(py: Python<'_>) -> PyObject {
    let (priv_bytes, pub_bytes) = py.allow_threads(|| {
        let mut rng = rand::thread_rng();
        let signing_key = SigningKey::generate(&mut rng);
        let verifying_key = signing_key.verifying_key();
        (signing_key.to_bytes().to_vec(), verifying_key.to_bytes().to_vec())
    });
    let priv_py = PyBytes::new_bound(py, &priv_bytes);
    let pub_py = PyBytes::new_bound(py, &pub_bytes);
    (priv_py, pub_py).to_object(py)
}

/// Sign a message with an Ed25519 private key.
///
/// Returns the 64-byte signature.
#[pyfunction]
#[pyo3(signature = (private_key, message))]
fn ed25519_sign(py: Python<'_>, private_key: Vec<u8>, message: Vec<u8>) -> PyResult<PyObject> {
    let result = py.allow_threads(|| -> Result<Vec<u8>, pyo3::PyErr> {
        if private_key.len() != 32 {
            return Err(pyo3::exceptions::PyValueError::new_err(
                "Ed25519 private key must be exactly 32 bytes",
            ));
        }
        let key_bytes: [u8; 32] = private_key
            .try_into()
            .map_err(|_| pyo3::exceptions::PyValueError::new_err("invalid key length"))?;
        let signing_key = SigningKey::from_bytes(&key_bytes);
        let signature = signing_key.sign(&message);
        Ok(signature.to_bytes().to_vec())
    })?;
    Ok(PyBytes::new_bound(py, &result).into())
}

/// Verify an Ed25519 signature.
///
/// Returns True if the signature is valid for the message + public key.
#[pyfunction]
#[pyo3(signature = (public_key, message, signature))]
fn ed25519_verify(
    py: Python<'_>,
    public_key: Vec<u8>,
    message: Vec<u8>,
    signature: Vec<u8>,
) -> PyResult<bool> {
    py.allow_threads(|| {
        if public_key.len() != 32 {
            return Err(pyo3::exceptions::PyValueError::new_err(
                "Ed25519 public key must be exactly 32 bytes",
            ));
        }
        if signature.len() != 64 {
            return Err(pyo3::exceptions::PyValueError::new_err(
                "Ed25519 signature must be exactly 64 bytes",
            ));
        }
        let key_bytes: [u8; 32] = public_key
            .try_into()
            .map_err(|_| pyo3::exceptions::PyValueError::new_err("invalid key length"))?;
        let sig_bytes: [u8; 64] = signature
            .try_into()
            .map_err(|_| pyo3::exceptions::PyValueError::new_err("invalid signature length"))?;

        let verifying_key = VerifyingKey::from_bytes(&key_bytes)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        let sig = ed25519_dalek::Signature::from_bytes(&sig_bytes);
        Ok(verifying_key.verify(&message, &sig).is_ok())
    })
}

// ---------------------------------------------------------------------------
// Module registration helper
// ---------------------------------------------------------------------------

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    // SHA digests
    m.add_function(wrap_pyfunction!(sha256, m)?)?;
    m.add_function(wrap_pyfunction!(sha512, m)?)?;
    m.add_function(wrap_pyfunction!(sha256_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(sha512_bytes, m)?)?;
    // HMAC
    m.add_function(wrap_pyfunction!(hmac_sha256, m)?)?;
    m.add_function(wrap_pyfunction!(hmac_sha512, m)?)?;
    m.add_function(wrap_pyfunction!(hmac_sha256_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(hmac_sha512_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(hmac_sha256_verify, m)?)?;
    m.add_function(wrap_pyfunction!(hmac_sha512_verify, m)?)?;
    // AES-GCM
    m.add_function(wrap_pyfunction!(aes_gcm_encrypt, m)?)?;
    m.add_function(wrap_pyfunction!(aes_gcm_decrypt, m)?)?;
    // PBKDF2
    m.add_function(wrap_pyfunction!(pbkdf2_derive, m)?)?;
    m.add_function(wrap_pyfunction!(pbkdf2_verify, m)?)?;
    // Secure random
    m.add_function(wrap_pyfunction!(random_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(random_token, m)?)?;
    m.add_function(wrap_pyfunction!(random_hex, m)?)?;
    // Ed25519
    m.add_function(wrap_pyfunction!(ed25519_keygen, m)?)?;
    m.add_function(wrap_pyfunction!(ed25519_sign, m)?)?;
    m.add_function(wrap_pyfunction!(ed25519_verify, m)?)?;
    Ok(())
}
