//! Brotli compression algorithm implementation.

use pyo3::prelude::*;
use pyo3::types::PyBytes;
use std::io::{Read, Write};

use super::abstraction::CompressionAlgorithmTrait;

pub struct BrotliAlgorithm;

impl BrotliAlgorithm {
    pub fn new() -> Self {
        Self
    }
}

impl Default for BrotliAlgorithm {
    fn default() -> Self {
        Self::new()
    }
}

impl CompressionAlgorithmTrait for BrotliAlgorithm {
    fn name(&self) -> &'static str {
        "brotli"
    }

    fn compress(&self, py: Python<'_>, data: &[u8], level: Option<i32>) -> PyResult<PyObject> {
        let data = data.to_vec();
        let quality = level.unwrap_or(6) as u32;
        let result = py.allow_threads(|| -> Result<Vec<u8>, pyo3::PyErr> {
            let mut output = Vec::new();
            {
                let mut writer = brotli::CompressorWriter::new(&mut output, 4096, quality, 22);
                writer
                    .write_all(&data)
                    .map_err(|e| pyo3::exceptions::PyIOError::new_err(e.to_string()))?;
            }
            Ok(output)
        })?;
        Ok(PyBytes::new_bound(py, &result).into())
    }

    fn decompress(&self, py: Python<'_>, data: &[u8]) -> PyResult<PyObject> {
        let data = data.to_vec();
        let result = py.allow_threads(|| -> Result<Vec<u8>, pyo3::PyErr> {
            let mut reader = brotli::Decompressor::new(&data[..], 4096);
            let mut result = Vec::new();
            reader
                .read_to_end(&mut result)
                .map_err(|e| pyo3::exceptions::PyIOError::new_err(e.to_string()))?;
            Ok(result)
        })?;
        Ok(PyBytes::new_bound(py, &result).into())
    }
}
