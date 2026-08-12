//! Zstd PyO3 class wrapper.

use pyo3::prelude::*;

use super::algorithms::zstd::ZstdAlgorithm;
use super::algorithms::abstraction::CompressionAlgorithmTrait;

/// PyO3 exposed Zstandard compression class.
#[pyclass(name = "Zstd")]
pub struct Zstd;

#[pymethods]
impl Zstd {
    /// Compress data using Zstd level 1-22 (default 3).
    #[staticmethod]
    #[pyo3(signature = (data, level=3))]
    pub fn compress(py: Python<'_>, data: Vec<u8>, level: i32) -> PyResult<PyObject> {
        let algo = ZstdAlgorithm::new();
        algo.compress(py, &data, Some(level))
    }

    /// Decompress Zstandard data.
    #[staticmethod]
    #[pyo3(signature = (data))]
    pub fn decompress(py: Python<'_>, data: Vec<u8>) -> PyResult<PyObject> {
        let algo = ZstdAlgorithm::new();
        algo.decompress(py, &data)
    }
}
