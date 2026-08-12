//! Ed25519 signature algorithm implementation.

use ed25519_dalek::{Signer, SigningKey, Verifier, VerifyingKey};
use pyo3::prelude::*;
use pyo3::types::PyBytes;

use super::abstraction::SignatureAlgorithmTrait;

pub struct Ed25519Algorithm;

impl Ed25519Algorithm {
    pub fn new() -> Self {
        Self
    }
}

impl Default for Ed25519Algorithm {
    fn default() -> Self {
        Self::new()
    }
}

impl SignatureAlgorithmTrait for Ed25519Algorithm {
    fn kind(&self) -> &'static str {
        "ed25519"
    }

    fn keygen(&self, py: Python<'_>) -> PyObject {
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

    fn sign(&self, py: Python<'_>, private_key: &[u8], message: &[u8]) -> PyResult<PyObject> {
        let private_key = private_key.to_vec();
        let message = message.to_vec();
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

    fn verify(&self, py: Python<'_>, public_key: &[u8], message: &[u8], signature: &[u8]) -> PyResult<bool> {
        let public_key = public_key.to_vec();
        let message = message.to_vec();
        let signature = signature.to_vec();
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
}
