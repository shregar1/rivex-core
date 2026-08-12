//! Brotli PyO3 class wrapper.

use pyo3::prelude::*;

use super::algorithms::brotli::BrotliAlgorithm;
use super::algorithms::abstraction::CompressionAlgorithmTrait;

/// PyO3 exposed Brotli compression class.
#[pyclass(name = "Brotli")]
pub struct Brotli;

#[pymethods]
impl Brotli {
    /// Compress data using Brotli quality 0-11 (default 6).
    #[staticmethod]
    #[pyo3(signature = (data, quality=6))]
    pub fn compress(py: Python<'_>, data: Vec<u8>, quality: u32) -> PyResult<PyObject> {
        let algo = BrotliAlgorithm::new();
        algo.compress(py, &data, Some(quality as i32))
    }

    /// Decompress Brotli data.
    #[staticmethod]
    #[pyo3(signature = (data))]
    pub fn decompress(py: Python<'_>, data: Vec<u8>) -> PyResult<PyObject> {
        let algo = BrotliAlgorithm::new();
        algo.decompress(py, &data)
    }
}
