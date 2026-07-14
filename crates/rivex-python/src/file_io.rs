use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyList};
use std::io::{Read, Write, Cursor};

// ── Image resize ─────────────────────────────────────────────────

#[pyfunction]
#[pyo3(signature = (data, width, height, format="png"))]
fn image_resize(py: Python<'_>, data: Vec<u8>, width: u32, height: u32, format: &str) -> PyResult<PyObject> {
    let result = py.allow_threads(|| -> Result<Vec<u8>, pyo3::PyErr> {
        let img = image::load_from_memory(&data)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(format!("failed to load image: {}", e)))?;
        let resized = img.resize(width, height, image::imageops::FilterType::Lanczos3);
        let mut buf = Cursor::new(Vec::new());
        let fmt = match format.to_lowercase().as_str() {
            "png" => image::ImageFormat::Png,
            "jpeg" | "jpg" => image::ImageFormat::Jpeg,
            "webp" => image::ImageFormat::WebP,
            "gif" => image::ImageFormat::Gif,
            _ => return Err(pyo3::exceptions::PyValueError::new_err(format!("unsupported format: {}", format))),
        };
        resized.write_to(&mut buf, fmt)
            .map_err(|e| pyo3::exceptions::PyIOError::new_err(format!("failed to encode: {}", e)))?;
        Ok(buf.into_inner())
    })?;
    Ok(PyBytes::new_bound(py, &result).into())
}

#[pyfunction]
#[pyo3(signature = (data, max_width, max_height, format="png"))]
fn image_thumbnail(py: Python<'_>, data: Vec<u8>, max_width: u32, max_height: u32, format: &str) -> PyResult<PyObject> {
    let result = py.allow_threads(|| -> Result<Vec<u8>, pyo3::PyErr> {
        let img = image::load_from_memory(&data)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(format!("failed to load image: {}", e)))?;
        let thumb = img.thumbnail(max_width, max_height);
        let mut buf = Cursor::new(Vec::new());
        let fmt = match format.to_lowercase().as_str() {
            "png" => image::ImageFormat::Png,
            "jpeg" | "jpg" => image::ImageFormat::Jpeg,
            "webp" => image::ImageFormat::WebP,
            "gif" => image::ImageFormat::Gif,
            _ => return Err(pyo3::exceptions::PyValueError::new_err(format!("unsupported format: {}", format))),
        };
        thumb.write_to(&mut buf, fmt)
            .map_err(|e| pyo3::exceptions::PyIOError::new_err(format!("failed to encode: {}", e)))?;
        Ok(buf.into_inner())
    })?;
    Ok(PyBytes::new_bound(py, &result).into())
}

#[pyfunction]
#[pyo3(signature = (data))]
fn image_dimensions(py: Python<'_>, data: Vec<u8>) -> PyResult<(u32, u32)> {
    py.allow_threads(|| {
        let img = image::load_from_memory(&data)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(format!("failed to load image: {}", e)))?;
        Ok((img.width(), img.height()))
    })
}

// ── ZIP archive ──────────────────────────────────────────────────

/// Create a ZIP archive from a list of (filename, data) pairs.
#[pyfunction]
#[pyo3(signature = (files))]
fn zip_create(py: Python<'_>, files: Vec<(String, Vec<u8>)>) -> PyResult<PyObject> {
    let result = py.allow_threads(|| -> Result<Vec<u8>, pyo3::PyErr> {
        let buf = Cursor::new(Vec::new());
        let mut zip_writer = zip::ZipWriter::new(buf);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        for (name, data) in &files {
            zip_writer.start_file(name, options)
                .map_err(|e| pyo3::exceptions::PyIOError::new_err(e.to_string()))?;
            zip_writer.write_all(data)
                .map_err(|e| pyo3::exceptions::PyIOError::new_err(e.to_string()))?;
        }
        let result = zip_writer.finish()
            .map_err(|e| pyo3::exceptions::PyIOError::new_err(e.to_string()))?;
        Ok(result.into_inner())
    })?;
    Ok(PyBytes::new_bound(py, &result).into())
}

/// Extract all files from a ZIP archive. Returns list of (filename, bytes).
#[pyfunction]
#[pyo3(signature = (data))]
fn zip_extract(py: Python<'_>, data: Vec<u8>) -> PyResult<PyObject> {
    let files = py.allow_threads(|| -> Result<Vec<(String, Vec<u8>)>, pyo3::PyErr> {
        let reader = Cursor::new(data);
        let mut archive = zip::ZipArchive::new(reader)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        let mut files = Vec::new();
        for i in 0..archive.len() {
            let mut file = archive.by_index(i)
                .map_err(|e| pyo3::exceptions::PyIOError::new_err(e.to_string()))?;
            if file.is_dir() { continue; }
            let name = file.name().to_string();
            let mut contents = Vec::new();
            file.read_to_end(&mut contents)
                .map_err(|e| pyo3::exceptions::PyIOError::new_err(e.to_string()))?;
            files.push((name, contents));
        }
        Ok(files)
    })?;
    let list = PyList::empty_bound(py);
    for (name, contents) in files {
        let bytes = PyBytes::new_bound(py, &contents);
        list.append((name, bytes))?;
    }
    Ok(list.into())
}

/// List files in a ZIP archive without extracting.
#[pyfunction]
#[pyo3(signature = (data))]
fn zip_list(py: Python<'_>, data: Vec<u8>) -> PyResult<Vec<String>> {
    py.allow_threads(|| {
        let reader = Cursor::new(data);
        let mut archive = zip::ZipArchive::new(reader)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        let mut names = Vec::new();
        for i in 0..archive.len() {
            if let Ok(f) = archive.by_index(i) {
                names.push(f.name().to_string());
            }
        }
        Ok(names)
    })
}

// ── File checksum ────────────────────────────────────────────────

#[pyfunction]
#[pyo3(signature = (data))]
fn checksum_md5(py: Python<'_>, data: Vec<u8>) -> String {
    use md5::Digest;
    py.allow_threads(|| {
        let hash = md5::Md5::digest(&data);
        hash.iter().map(|b| format!("{:02x}", b)).collect()
    })
}

#[pyfunction]
#[pyo3(signature = (data))]
fn checksum_sha256(py: Python<'_>, data: Vec<u8>) -> String {
    use sha2::Digest;
    py.allow_threads(|| {
        let hash = sha2::Sha256::digest(&data);
        hash.iter().map(|b| format!("{:02x}", b)).collect()
    })
}

#[pyfunction]
#[pyo3(signature = (data))]
fn checksum_crc32(py: Python<'_>, data: Vec<u8>) -> u32 {
    py.allow_threads(|| crc32fast::hash(&data))
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    // Image
    m.add_function(wrap_pyfunction!(image_resize, m)?)?;
    m.add_function(wrap_pyfunction!(image_thumbnail, m)?)?;
    m.add_function(wrap_pyfunction!(image_dimensions, m)?)?;
    // ZIP
    m.add_function(wrap_pyfunction!(zip_create, m)?)?;
    m.add_function(wrap_pyfunction!(zip_extract, m)?)?;
    m.add_function(wrap_pyfunction!(zip_list, m)?)?;
    // Checksum
    m.add_function(wrap_pyfunction!(checksum_md5, m)?)?;
    m.add_function(wrap_pyfunction!(checksum_sha256, m)?)?;
    m.add_function(wrap_pyfunction!(checksum_crc32, m)?)?;
    Ok(())
}
