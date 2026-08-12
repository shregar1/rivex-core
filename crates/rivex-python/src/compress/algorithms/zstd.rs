//! Zstd compression algorithm implementation.

use pyo3::prelude::*;
use pyo3::types::PyBytes;

use super::abstraction::CompressionAlgorithmTrait;

pub struct ZstdAlgorithm;

impl ZstdAlgorithm {
    pub fn new() -> Self {
        Self
    }
}

impl Default for ZstdAlgorithm {
    fn default() -> Self {
        Self::new()
    }
}

impl CompressionAlgorithmTrait for ZstdAlgorithm {
    fn name(&self) -> &'static str {
        "zstd"
    }

    fn compress(&self, py: Python<'_>, data: &[u8], level: Option<i32>) -> PyResult<PyObject> {
        let data = data.to_vec();
        let level = level.unwrap_or(3);
        let result = py.allow_threads(|| {
            zstd::encode_all(&data[..], level)
                .map_err(|e| pyo3::exceptions::PyIOError::new_err(e.to_string()))
        })?;
        Ok(PyBytes::new_bound(py, &result).into())
    }

    fn decompress(&self, py: Python<'_>, data: &[u8]) -> PyResult<PyObject> {
        let data = data.to_vec();
        let result = py.allow_threads(|| {
            zstd::decode_all(&data[..])
                .map_err(|e| pyo3::exceptions::PyIOError::new_err(e.to_string()))
        })?;
        Ok(PyBytes::new_bound(py, &result).into())
    }
}
