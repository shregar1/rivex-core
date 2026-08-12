//! Standard AES-GCM-based DataProtector backend.

use base64ct::{Base64UrlUnpadded, Encoding};
use pyo3::prelude::*;
use pyo3::types::PyBytes;
use rivex_middleware::data_protection::DataProtector;

use super::abstraction::DataProtectionBackendTrait;

pub struct StandardDataProtectionBackend {
    inner: DataProtector,
}

impl StandardDataProtectionBackend {
    pub fn new(key: &[u8]) -> PyResult<Self> {
        let inner = DataProtector::new(key).map_err(|e| pyo3::exceptions::PyValueError::new_err(e))?;
        Ok(Self { inner })
    }
}

impl DataProtectionBackendTrait for StandardDataProtectionBackend {
    fn rotate_key(&self, new_key: &[u8]) -> PyResult<()> {
        self.inner
            .rotate_key(new_key)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e))
    }

    fn protect_raw<'py>(&self, py: Python<'py>, plaintext: &[u8]) -> PyResult<Bound<'py, PyBytes>> {
        let encrypted = self
            .inner
            .protect_raw(plaintext)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e))?;
        Ok(PyBytes::new_bound(py, &encrypted))
    }

    fn unprotect_raw<'py>(&self, py: Python<'py>, ciphertext: &[u8]) -> PyResult<Bound<'py, PyBytes>> {
        let decrypted = self
            .inner
            .unprotect_raw(ciphertext)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e))?;
        Ok(PyBytes::new_bound(py, &decrypted))
    }

    fn protect(&self, data_json: &str, purpose: Option<&str>) -> PyResult<String> {
        let val: serde_json::Value = serde_json::from_str(data_json)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        let encrypted = self
            .inner
            .protect_json(val, purpose)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e))?;
        Ok(Base64UrlUnpadded::encode_string(&encrypted))
    }

    fn unprotect(&self, token: &str, purpose: Option<&str>) -> PyResult<String> {
        let token_clean = token.trim_end_matches('=');
        let ciphertext = Base64UrlUnpadded::decode_vec(token_clean)
            .map_err(|_| pyo3::exceptions::PyValueError::new_err("Decryption failed: invalid base64 encoding"))?;
        let val = self
            .inner
            .unprotect_json(&ciphertext, purpose)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e))?;
        serde_json::to_string(&val).map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
    }
}
