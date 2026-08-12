//! LZ4 compression algorithm implementation.

use pyo3::prelude::*;
use pyo3::types::PyBytes;

use super::abstraction::CompressionAlgorithmTrait;

pub struct Lz4Algorithm;

impl Lz4Algorithm {
    pub fn new() -> Self {
        Self
    }
}

impl Default for Lz4Algorithm {
    fn default() -> Self {
        Self::new()
    }
}

impl CompressionAlgorithmTrait for Lz4Algorithm {
    fn name(&self) -> &'static str {
        "lz4"
    }

    fn compress(&self, py: Python<'_>, data: &[u8], _level: Option<i32>) -> PyResult<PyObject> {
        let data = data.to_vec();
        let result = py.allow_threads(|| lz4_flex::compress_prepend_size(&data));
        Ok(PyBytes::new_bound(py, &result).into())
    }

    fn decompress(&self, py: Python<'_>, data: &[u8]) -> PyResult<PyObject> {
        let data = data.to_vec();
        let result = py.allow_threads(|| {
            lz4_flex::decompress_size_prepended(&data)
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
        })?;
        Ok(PyBytes::new_bound(py, &result).into())
    }
}
