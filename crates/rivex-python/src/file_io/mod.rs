//! FileIO PyO3 module functions and registration.

pub mod abstraction;
pub mod providers;

use pyo3::prelude::*;
use providers::standard_provider::StandardFileIoProvider;
use providers::abstraction::FileIoProviderTrait;

#[pyfunction]
#[pyo3(signature = (data, width, height, format="png"))]
pub fn image_resize(py: Python<'_>, data: Vec<u8>, width: u32, height: u32, format: &str) -> PyResult<PyObject> {
    let provider = StandardFileIoProvider::new();
    provider.image_resize(py, data, width, height, format)
}

#[pyfunction]
#[pyo3(signature = (data, max_width, max_height, format="png"))]
pub fn image_thumbnail(py: Python<'_>, data: Vec<u8>, max_width: u32, max_height: u32, format: &str) -> PyResult<PyObject> {
    let provider = StandardFileIoProvider::new();
    provider.image_thumbnail(py, data, max_width, max_height, format)
}

#[pyfunction]
#[pyo3(signature = (data))]
pub fn image_dimensions(py: Python<'_>, data: Vec<u8>) -> PyResult<(u32, u32)> {
    let provider = StandardFileIoProvider::new();
    provider.image_dimensions(py, data)
}

#[pyfunction]
#[pyo3(signature = (files))]
pub fn zip_create(py: Python<'_>, files: Vec<(String, Vec<u8>)>) -> PyResult<PyObject> {
    let provider = StandardFileIoProvider::new();
    provider.zip_create(py, files)
}

#[pyfunction]
#[pyo3(signature = (data))]
pub fn zip_extract(py: Python<'_>, data: Vec<u8>) -> PyResult<PyObject> {
    let provider = StandardFileIoProvider::new();
    provider.zip_extract(py, data)
}

#[pyfunction]
#[pyo3(signature = (data))]
pub fn zip_list(py: Python<'_>, data: Vec<u8>) -> PyResult<Vec<String>> {
    let provider = StandardFileIoProvider::new();
    provider.zip_list(py, data)
}

#[pyfunction]
#[pyo3(signature = (data))]
pub fn checksum_md5(py: Python<'_>, data: Vec<u8>) -> String {
    let provider = StandardFileIoProvider::new();
    provider.checksum_md5(py, data)
}

#[pyfunction]
#[pyo3(signature = (data))]
pub fn checksum_sha256(py: Python<'_>, data: Vec<u8>) -> String {
    let provider = StandardFileIoProvider::new();
    provider.checksum_sha256(py, data)
}

#[pyfunction]
#[pyo3(signature = (data))]
pub fn checksum_crc32(py: Python<'_>, data: Vec<u8>) -> u32 {
    let provider = StandardFileIoProvider::new();
    provider.checksum_crc32(py, data)
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(image_resize, m)?)?;
    m.add_function(wrap_pyfunction!(image_thumbnail, m)?)?;
    m.add_function(wrap_pyfunction!(image_dimensions, m)?)?;
    m.add_function(wrap_pyfunction!(zip_create, m)?)?;
    m.add_function(wrap_pyfunction!(zip_extract, m)?)?;
    m.add_function(wrap_pyfunction!(zip_list, m)?)?;
    m.add_function(wrap_pyfunction!(checksum_md5, m)?)?;
    m.add_function(wrap_pyfunction!(checksum_sha256, m)?)?;
    m.add_function(wrap_pyfunction!(checksum_crc32, m)?)?;
    Ok(())
}
