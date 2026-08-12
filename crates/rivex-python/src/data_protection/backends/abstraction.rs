//! Data protection provider backend trait interface.

use pyo3::prelude::*;
use pyo3::types::PyBytes;

/// Trait defining the contract for data protection provider backends.
pub trait DataProtectionBackendTrait: Send + Sync {
    fn rotate_key(&self, new_key: &[u8]) -> PyResult<()>;
    fn protect_raw<'py>(&self, py: Python<'py>, plaintext: &[u8]) -> PyResult<Bound<'py, PyBytes>>;
    fn unprotect_raw<'py>(&self, py: Python<'py>, ciphertext: &[u8]) -> PyResult<Bound<'py, PyBytes>>;
    fn protect(&self, data_json: &str, purpose: Option<&str>) -> PyResult<String>;
    fn unprotect(&self, token: &str, purpose: Option<&str>) -> PyResult<String>;
}
