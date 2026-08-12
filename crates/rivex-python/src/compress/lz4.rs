//! LZ4 PyO3 class wrapper.

use pyo3::prelude::*;

use super::algorithms::lz4::Lz4Algorithm;
use super::algorithms::abstraction::CompressionAlgorithmTrait;

/// PyO3 exposed LZ4 compression class.
#[pyclass(name = "Lz4")]
pub struct Lz4;

#[pymethods]
impl Lz4 {
    /// Compress data using LZ4.
    #[staticmethod]
    #[pyo3(signature = (data))]
    pub fn compress(py: Python<'_>, data: Vec<u8>) -> PyResult<PyObject> {
        let algo = Lz4Algorithm::new();
        algo.compress(py, &data, None)
    }

    /// Decompress LZ4 data.
    #[staticmethod]
    #[pyo3(signature = (data))]
    pub fn decompress(py: Python<'_>, data: Vec<u8>) -> PyResult<PyObject> {
        let algo = Lz4Algorithm::new();
        algo.decompress(py, &data)
    }
}
