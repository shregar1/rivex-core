//! Gzip compression algorithm implementation.

use pyo3::prelude::*;
use pyo3::types::PyBytes;
use std::io::{Read, Write};

use super::abstraction::CompressionAlgorithmTrait;

pub struct GzipAlgorithm;

impl GzipAlgorithm {
    pub fn new() -> Self {
        Self
    }
}

impl Default for GzipAlgorithm {
    fn default() -> Self {
        Self::new()
    }
}

impl CompressionAlgorithmTrait for GzipAlgorithm {
    fn name(&self) -> &'static str {
        "gzip"
    }

    fn compress(&self, py: Python<'_>, data: &[u8], level: Option<i32>) -> PyResult<PyObject> {
        let data = data.to_vec();
        let level = level.unwrap_or(6) as u32;
        let result = py.allow_threads(|| -> Result<Vec<u8>, pyo3::PyErr> {
            let mut encoder =
                flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::new(level));
            encoder
                .write_all(&data)
                .map_err(|e| pyo3::exceptions::PyIOError::new_err(e.to_string()))?;
            encoder
                .finish()
                .map_err(|e| pyo3::exceptions::PyIOError::new_err(e.to_string()))
        })?;
        Ok(PyBytes::new_bound(py, &result).into())
    }

    fn decompress(&self, py: Python<'_>, data: &[u8]) -> PyResult<PyObject> {
        let data = data.to_vec();
        let result = py.allow_threads(|| -> Result<Vec<u8>, pyo3::PyErr> {
            let mut decoder = flate2::read::GzDecoder::new(&data[..]);
            let mut result = Vec::new();
            decoder
                .read_to_end(&mut result)
                .map_err(|e| pyo3::exceptions::PyIOError::new_err(e.to_string()))?;
            Ok(result)
        })?;
        Ok(PyBytes::new_bound(py, &result).into())
    }
}
