//! AES-256-GCM cipher algorithm implementation.

use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use pyo3::prelude::*;
use pyo3::types::PyBytes;

use super::abstraction::CipherAlgorithmTrait;

pub struct AesGcmAlgorithm;

impl AesGcmAlgorithm {
    pub fn new() -> Self {
        Self
    }
}

impl Default for AesGcmAlgorithm {
    fn default() -> Self {
        Self::new()
    }
}

impl CipherAlgorithmTrait for AesGcmAlgorithm {
    fn kind(&self) -> &'static str {
        "aes-256-gcm"
    }

    fn encrypt(&self, py: Python<'_>, key: &[u8], plaintext: &[u8]) -> PyResult<PyObject> {
        let key = key.to_vec();
        let plaintext = plaintext.to_vec();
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

            let mut result = Vec::with_capacity(12 + ciphertext.len());
            result.extend_from_slice(&nonce_bytes);
            result.extend_from_slice(&ciphertext);
            Ok(result)
        })?;
        Ok(PyBytes::new_bound(py, &result).into())
    }

    fn decrypt(&self, py: Python<'_>, key: &[u8], ciphertext: &[u8]) -> PyResult<PyObject> {
        let key = key.to_vec();
        let data = ciphertext.to_vec();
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
}
