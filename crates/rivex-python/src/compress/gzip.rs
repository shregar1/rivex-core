//! Gzip PyO3 class wrapper.

use pyo3::prelude::*;

use super::algorithms::gzip::GzipAlgorithm;
use super::algorithms::abstraction::CompressionAlgorithmTrait;

/// PyO3 exposed Gzip compression class.
#[pyclass(name = "Gzip")]
pub struct Gzip;

#[pymethods]
impl Gzip {
    /// Compress data using Gzip with configurable level (0-9, default 6).
    #[staticmethod]
    #[pyo3(signature = (data, level=6))]
    pub fn compress(py: Python<'_>, data: Vec<u8>, level: u32) -> PyResult<PyObject> {
        let algo = GzipAlgorithm::new();
        algo.compress(py, &data, Some(level as i32))
    }

    /// Decompress Gzip data.
    #[staticmethod]
    #[pyo3(signature = (data))]
    pub fn decompress(py: Python<'_>, data: Vec<u8>) -> PyResult<PyObject> {
        let algo = GzipAlgorithm::new();
        algo.decompress(py, &data)
    }
}
