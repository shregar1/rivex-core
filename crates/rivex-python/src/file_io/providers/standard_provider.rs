//! Standard FileIoProvider implementation.

use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyList};
use std::io::{Read, Write, Cursor};

use super::abstraction::FileIoProviderTrait;

pub struct StandardFileIoProvider;

impl StandardFileIoProvider {
    pub fn new() -> Self {
        Self
    }
}

impl Default for StandardFileIoProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl FileIoProviderTrait for StandardFileIoProvider {
    fn image_resize(&self, py: Python<'_>, data: Vec<u8>, width: u32, height: u32, format: &str) -> PyResult<PyObject> {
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

    fn image_thumbnail(&self, py: Python<'_>, data: Vec<u8>, max_width: u32, max_height: u32, format: &str) -> PyResult<PyObject> {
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

    fn image_dimensions(&self, py: Python<'_>, data: Vec<u8>) -> PyResult<(u32, u32)> {
        py.allow_threads(|| {
            let img = image::load_from_memory(&data)
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(format!("failed to load image: {}", e)))?;
            Ok((img.width(), img.height()))
        })
    }

    fn zip_create(&self, py: Python<'_>, files: Vec<(String, Vec<u8>)>) -> PyResult<PyObject> {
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

    fn zip_extract(&self, py: Python<'_>, data: Vec<u8>) -> PyResult<PyObject> {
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

    fn zip_list(&self, py: Python<'_>, data: Vec<u8>) -> PyResult<Vec<String>> {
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

    fn checksum_md5(&self, py: Python<'_>, data: Vec<u8>) -> String {
        use md5::Digest;
        py.allow_threads(|| {
            let hash = md5::Md5::digest(&data);
            hash.iter().map(|b| format!("{:02x}", b)).collect()
        })
    }

    fn checksum_sha256(&self, py: Python<'_>, data: Vec<u8>) -> String {
        use sha2::Digest;
        py.allow_threads(|| {
            let hash = sha2::Sha256::digest(&data);
            hash.iter().map(|b| format!("{:02x}", b)).collect()
        })
    }

    fn checksum_crc32(&self, py: Python<'_>, data: Vec<u8>) -> u32 {
        py.allow_threads(|| crc32fast::hash(&data))
    }
}
