//! Compression algorithm trait definition.

use pyo3::prelude::*;

/// Trait defining the contract for compression algorithm implementations.
pub trait CompressionAlgorithmTrait: Send + Sync {
    /// Name of the compression algorithm (e.g. "gzip", "brotli", "zstd", "lz4").
    fn name(&self) -> &'static str;

    /// Compress raw bytes.
    fn compress(&self, py: Python<'_>, data: &[u8], level: Option<i32>) -> PyResult<PyObject>;

    /// Decompress compressed bytes.
    fn decompress(&self, py: Python<'_>, data: &[u8]) -> PyResult<PyObject>;
}
