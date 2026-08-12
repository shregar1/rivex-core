//! Compression abstraction and engine dispatcher.

use pyo3::prelude::*;

use super::algorithms::{default_algorithms, CompressionAlgorithmTrait};

/// Unified compression engine dispatcher.
pub struct CompressionEngine {
    algorithms: Vec<Box<dyn CompressionAlgorithmTrait>>,
}

impl CompressionEngine {
    pub fn new() -> Self {
        Self {
            algorithms: default_algorithms(),
        }
    }

    /// Register a new compression algorithm implementation dynamically.
    #[allow(dead_code)]
    pub fn register_algorithm(&mut self, algorithm: Box<dyn CompressionAlgorithmTrait>) {
        self.algorithms.push(algorithm);
    }

    #[allow(dead_code)]
    pub fn compress(&self, py: Python<'_>, data: &[u8], algorithm: &str, level: Option<i32>) -> PyResult<PyObject> {
        for algo in &self.algorithms {
            if algo.name() == algorithm {
                return algo.compress(py, data, level);
            }
        }
        let supported: Vec<&str> = self.algorithms.iter().map(|a| a.name()).collect();
        Err(pyo3::exceptions::PyValueError::new_err(format!(
            "unsupported compression algorithm: {} (expected one of: {})",
            algorithm,
            supported.join(", ")
        )))
    }

    #[allow(dead_code)]
    pub fn decompress(&self, py: Python<'_>, data: &[u8], algorithm: &str) -> PyResult<PyObject> {
        for algo in &self.algorithms {
            if algo.name() == algorithm {
                return algo.decompress(py, data);
            }
        }
        let supported: Vec<&str> = self.algorithms.iter().map(|a| a.name()).collect();
        Err(pyo3::exceptions::PyValueError::new_err(format!(
            "unsupported compression algorithm: {} (expected one of: {})",
            algorithm,
            supported.join(", ")
        )))
    }
}

impl Default for CompressionEngine {
    fn default() -> Self {
        Self::new()
    }
}
