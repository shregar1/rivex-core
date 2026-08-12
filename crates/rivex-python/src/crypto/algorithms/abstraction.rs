//! Crypto algorithm trait definitions.

use pyo3::prelude::*;

/// Trait defining the contract for cryptographic hash algorithms (e.g. SHA256, SHA512).
pub trait DigestAlgorithmTrait: Send + Sync {
    #[allow(dead_code)]
    fn kind(&self) -> &'static str;
    fn digest(&self, py: Python<'_>, data: &[u8]) -> String;
    fn digest_bytes(&self, py: Python<'_>, data: &[u8]) -> PyObject;
}

/// Trait defining the contract for HMAC algorithms.
pub trait HmacAlgorithmTrait: Send + Sync {
    #[allow(dead_code)]
    fn kind(&self) -> &'static str;
    fn hmac(&self, py: Python<'_>, key: &[u8], message: &[u8]) -> PyResult<String>;
    fn hmac_bytes(&self, py: Python<'_>, key: &[u8], message: &[u8]) -> PyResult<PyObject>;
    fn verify(&self, py: Python<'_>, key: &[u8], message: &[u8], signature: &str) -> PyResult<bool>;
}

/// Trait defining the contract for symmetric cipher algorithms (e.g. AES-GCM).
pub trait CipherAlgorithmTrait: Send + Sync {
    #[allow(dead_code)]
    fn kind(&self) -> &'static str;
    fn encrypt(&self, py: Python<'_>, key: &[u8], plaintext: &[u8]) -> PyResult<PyObject>;
    fn decrypt(&self, py: Python<'_>, key: &[u8], ciphertext: &[u8]) -> PyResult<PyObject>;
}

/// Trait defining the contract for asymmetric signature algorithms (e.g. Ed25519).
pub trait SignatureAlgorithmTrait: Send + Sync {
    #[allow(dead_code)]
    fn kind(&self) -> &'static str;
    fn keygen(&self, py: Python<'_>) -> PyObject;
    fn sign(&self, py: Python<'_>, private_key: &[u8], message: &[u8]) -> PyResult<PyObject>;
    fn verify(&self, py: Python<'_>, public_key: &[u8], message: &[u8], signature: &[u8]) -> PyResult<bool>;
}
