//! FileIO provider traits definition.

use pyo3::prelude::*;

/// Trait defining the contract for File/IO operations (Image, ZIP, Checksums).
pub trait FileIoProviderTrait: Send + Sync {
    fn image_resize(&self, py: Python<'_>, data: Vec<u8>, width: u32, height: u32, format: &str) -> PyResult<PyObject>;
    fn image_thumbnail(&self, py: Python<'_>, data: Vec<u8>, max_width: u32, max_height: u32, format: &str) -> PyResult<PyObject>;
    fn image_dimensions(&self, py: Python<'_>, data: Vec<u8>) -> PyResult<(u32, u32)>;
    fn zip_create(&self, py: Python<'_>, files: Vec<(String, Vec<u8>)>) -> PyResult<PyObject>;
    fn zip_extract(&self, py: Python<'_>, data: Vec<u8>) -> PyResult<PyObject>;
    fn zip_list(&self, py: Python<'_>, data: Vec<u8>) -> PyResult<Vec<String>>;
    fn checksum_md5(&self, py: Python<'_>, data: Vec<u8>) -> String;
    fn checksum_sha256(&self, py: Python<'_>, data: Vec<u8>) -> String;
    fn checksum_crc32(&self, py: Python<'_>, data: Vec<u8>) -> u32;
}
