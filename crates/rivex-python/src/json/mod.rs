//! Json PyO3 module functions.

pub mod abstraction;
pub mod providers;

use pyo3::prelude::*;
use providers::simd_provider::SimdJsonProvider;
use providers::abstraction::JsonProviderTrait;

pub fn dumps(py: Python<'_>, obj: &Bound<'_, PyAny>) -> PyResult<Vec<u8>> {
    let provider = SimdJsonProvider::new();
    provider.dumps(py, obj)
}

pub fn loads(py: Python<'_>, data: &[u8]) -> PyResult<PyObject> {
    let provider = SimdJsonProvider::new();
    provider.loads(py, data)
}
