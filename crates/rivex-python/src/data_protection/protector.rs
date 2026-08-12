//! PyO3 DataProtector class implementation delegating to DataProtectionBackendTrait.

use pyo3::prelude::*;
use pyo3::types::PyBytes;

use super::backends::abstraction::DataProtectionBackendTrait;
use super::backends::standard::StandardDataProtectionBackend;

#[pyclass(name = "DataProtector")]
pub struct DataProtector {
    backend: Box<dyn DataProtectionBackendTrait>,
}

#[pymethods]
impl DataProtector {
    #[new]
    fn new(key: &[u8]) -> PyResult<Self> {
        let backend = StandardDataProtectionBackend::new(key)?;
        Ok(DataProtector {
            backend: Box::new(backend),
        })
    }

    fn rotate_key(&self, new_key: &[u8]) -> PyResult<()> {
        self.backend.rotate_key(new_key)
    }

    fn protect_raw<'py>(&self, py: Python<'py>, plaintext: &[u8]) -> PyResult<Bound<'py, PyBytes>> {
        self.backend.protect_raw(py, plaintext)
    }

    fn unprotect_raw<'py>(&self, py: Python<'py>, ciphertext: &[u8]) -> PyResult<Bound<'py, PyBytes>> {
        self.backend.unprotect_raw(py, ciphertext)
    }

    #[pyo3(signature = (data_json, purpose=None))]
    fn protect(&self, data_json: &str, purpose: Option<&str>) -> PyResult<String> {
        self.backend.protect(data_json, purpose)
    }

    #[pyo3(signature = (token, purpose=None))]
    fn unprotect(&self, token: &str, purpose: Option<&str>) -> PyResult<String> {
        self.backend.unprotect(token, purpose)
    }
}
