//! Compression utilities -- Gzip, Brotli, Zstd, LZ4.
//!
//! All operations release the GIL via `py.allow_threads` so that other
//! Python threads can run concurrently during CPU-intensive compression.
//! Outputs are returned as Python `bytes` objects (`PyBytes`), not lists
//! of integers — the GIL is reacquired before wrapping.

use pyo3::prelude::*;
use pyo3::types::PyBytes;
use std::io::{Read, Write};

// ---------------------------------------------------------------------------
// Gzip
// ---------------------------------------------------------------------------

/// Compress data using gzip with configurable level.
///
/// Args:
///     data:  The raw bytes to compress.
///     level: Compression level 0-9 (default 6). Higher = smaller but slower.
///
/// Returns:
///     bytes: Gzip-compressed data.
#[pyfunction]
#[pyo3(signature = (data, level=6))]
fn gzip_compress_level(py: Python<'_>, data: Vec<u8>, level: u32) -> PyResult<PyObject> {
    let result = py.allow_threads(|| -> Result<Vec<u8>, pyo3::PyErr> {
        let mut encoder =
            flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::new(level));
        encoder
            .write_all(&data)
            .map_err(|e| pyo3::exceptions::PyIOError::new_err(e.to_string()))?;
        encoder
            .finish()
            .map_err(|e| pyo3::exceptions::PyIOError::new_err(e.to_string()))
    })?;
    Ok(PyBytes::new_bound(py, &result).into())
}

/// Decompress gzip data (raw flate2).
///
/// Args:
///     data: Gzip-compressed bytes.
///
/// Returns:
///     bytes: Decompressed data.
#[pyfunction]
#[pyo3(signature = (data))]
fn gzip_decompress_raw(py: Python<'_>, data: Vec<u8>) -> PyResult<PyObject> {
    let result = py.allow_threads(|| -> Result<Vec<u8>, pyo3::PyErr> {
        let mut decoder = flate2::read::GzDecoder::new(&data[..]);
        let mut result = Vec::new();
        decoder
            .read_to_end(&mut result)
            .map_err(|e| pyo3::exceptions::PyIOError::new_err(e.to_string()))?;
        Ok(result)
    })?;
    Ok(PyBytes::new_bound(py, &result).into())
}

// ---------------------------------------------------------------------------
// Brotli
// ---------------------------------------------------------------------------

/// Compress data using Brotli.
///
/// Args:
///     data:    The raw bytes to compress.
///     quality: Compression quality 0-11 (default 6). Higher = smaller but slower.
///
/// Returns:
///     bytes: Brotli-compressed data.
#[pyfunction]
#[pyo3(signature = (data, quality=6))]
fn brotli_compress(py: Python<'_>, data: Vec<u8>, quality: u32) -> PyResult<PyObject> {
    let result = py.allow_threads(|| -> Result<Vec<u8>, pyo3::PyErr> {
        let mut output = Vec::new();
        {
            let mut writer = brotli::CompressorWriter::new(&mut output, 4096, quality, 22);
            writer
                .write_all(&data)
                .map_err(|e| pyo3::exceptions::PyIOError::new_err(e.to_string()))?;
        }
        Ok(output)
    })?;
    Ok(PyBytes::new_bound(py, &result).into())
}

/// Decompress Brotli data.
///
/// Args:
///     data: Brotli-compressed bytes.
///
/// Returns:
///     bytes: Decompressed data.
#[pyfunction]
#[pyo3(signature = (data))]
fn brotli_decompress(py: Python<'_>, data: Vec<u8>) -> PyResult<PyObject> {
    let result = py.allow_threads(|| -> Result<Vec<u8>, pyo3::PyErr> {
        let mut reader = brotli::Decompressor::new(&data[..], 4096);
        let mut result = Vec::new();
        reader
            .read_to_end(&mut result)
            .map_err(|e| pyo3::exceptions::PyIOError::new_err(e.to_string()))?;
        Ok(result)
    })?;
    Ok(PyBytes::new_bound(py, &result).into())
}

// ---------------------------------------------------------------------------
// Zstd
// ---------------------------------------------------------------------------

/// Compress data using Zstandard.
///
/// Args:
///     data:  The raw bytes to compress.
///     level: Compression level 1-22 (default 3). Higher = smaller but slower.
///
/// Returns:
///     bytes: Zstd-compressed data.
#[pyfunction]
#[pyo3(signature = (data, level=3))]
fn zstd_compress(py: Python<'_>, data: Vec<u8>, level: i32) -> PyResult<PyObject> {
    let result = py.allow_threads(|| {
        zstd::encode_all(&data[..], level)
            .map_err(|e| pyo3::exceptions::PyIOError::new_err(e.to_string()))
    })?;
    Ok(PyBytes::new_bound(py, &result).into())
}

/// Decompress Zstandard data.
///
/// Args:
///     data: Zstd-compressed bytes.
///
/// Returns:
///     bytes: Decompressed data.
#[pyfunction]
#[pyo3(signature = (data))]
fn zstd_decompress(py: Python<'_>, data: Vec<u8>) -> PyResult<PyObject> {
    let result = py.allow_threads(|| {
        zstd::decode_all(&data[..])
            .map_err(|e| pyo3::exceptions::PyIOError::new_err(e.to_string()))
    })?;
    Ok(PyBytes::new_bound(py, &result).into())
}

// ---------------------------------------------------------------------------
// LZ4
// ---------------------------------------------------------------------------

/// Compress data using LZ4 (frame format with prepended size).
///
/// Args:
///     data: The raw bytes to compress.
///
/// Returns:
///     bytes: LZ4-compressed data with size prepended for `lz4_decompress`.
#[pyfunction]
#[pyo3(signature = (data))]
fn lz4_compress(py: Python<'_>, data: Vec<u8>) -> PyObject {
    let result = py.allow_threads(|| lz4_flex::compress_prepend_size(&data));
    PyBytes::new_bound(py, &result).into()
}

/// Decompress LZ4 data (expects size-prepended format from `lz4_compress`).
///
/// Args:
///     data: LZ4-compressed bytes with prepended size.
///
/// Returns:
///     bytes: Decompressed data.
///
/// Raises:
///     ValueError: If the data is malformed or the prepended size is invalid.
#[pyfunction]
#[pyo3(signature = (data))]
fn lz4_decompress(py: Python<'_>, data: Vec<u8>) -> PyResult<PyObject> {
    let result = py.allow_threads(|| {
        lz4_flex::decompress_size_prepended(&data)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
    })?;
    Ok(PyBytes::new_bound(py, &result).into())
}

// ---------------------------------------------------------------------------
// Module registration helper
// ---------------------------------------------------------------------------

/// Register all compression functions onto the parent PyModule.
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    // Gzip (with level control)
    m.add_function(wrap_pyfunction!(gzip_compress_level, m)?)?;
    m.add_function(wrap_pyfunction!(gzip_decompress_raw, m)?)?;
    // Brotli
    m.add_function(wrap_pyfunction!(brotli_compress, m)?)?;
    m.add_function(wrap_pyfunction!(brotli_decompress, m)?)?;
    // Zstd
    m.add_function(wrap_pyfunction!(zstd_compress, m)?)?;
    m.add_function(wrap_pyfunction!(zstd_decompress, m)?)?;
    // LZ4
    m.add_function(wrap_pyfunction!(lz4_compress, m)?)?;
    m.add_function(wrap_pyfunction!(lz4_decompress, m)?)?;
    Ok(())
}
