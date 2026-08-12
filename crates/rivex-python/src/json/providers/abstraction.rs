//! Json provider trait definition.

use pyo3::prelude::*;

/// Trait defining the contract for zero-copy / SIMD JSON serialization and deserialization.
pub trait JsonProviderTrait: Send + Sync {
    fn dumps(&self, py: Python<'_>, obj: &Bound<'_, PyAny>) -> PyResult<Vec<u8>>;
    fn loads(&self, py: Python<'_>, data: &[u8]) -> PyResult<PyObject>;
}
