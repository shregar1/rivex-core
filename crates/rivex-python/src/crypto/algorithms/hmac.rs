//! HMAC-SHA256 and HMAC-SHA512 algorithms implementation.

use hmac::{Hmac, Mac};
use pyo3::prelude::*;
use pyo3::types::PyBytes;
use sha2::{Sha256, Sha512};

use super::abstraction::HmacAlgorithmTrait;

type HmacSha256 = Hmac<Sha256>;
type HmacSha512 = Hmac<Sha512>;

const HEX_LUT: &[u8; 16] = b"0123456789abcdef";

fn to_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        s.push(HEX_LUT[(b >> 4) as usize] as char);
        s.push(HEX_LUT[(b & 0x0f) as usize] as char);
    }
    s
}

fn from_hex(hex: &str) -> Option<Vec<u8>> {
    if hex.len() % 2 != 0 {
        return None;
    }
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).ok())
        .collect()
}

pub struct HmacSha256Algorithm;

impl HmacSha256Algorithm {
    pub fn new() -> Self {
        Self
    }
}

impl Default for HmacSha256Algorithm {
    fn default() -> Self {
        Self::new()
    }
}

impl HmacAlgorithmTrait for HmacSha256Algorithm {
    fn kind(&self) -> &'static str {
        "hmac-sha256"
    }

    fn hmac(&self, py: Python<'_>, key: &[u8], message: &[u8]) -> PyResult<String> {
        let key = key.to_vec();
        let message = message.to_vec();
        py.allow_threads(|| {
            let mut mac = <HmacSha256 as Mac>::new_from_slice(&key)
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
            mac.update(&message);
            let result = mac.finalize().into_bytes();
            Ok(to_hex(&result))
        })
    }

    fn hmac_bytes(&self, py: Python<'_>, key: &[u8], message: &[u8]) -> PyResult<PyObject> {
        let key = key.to_vec();
        let message = message.to_vec();
        let result = py.allow_threads(|| -> Result<Vec<u8>, pyo3::PyErr> {
            let mut mac = <HmacSha256 as Mac>::new_from_slice(&key)
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
            mac.update(&message);
            Ok(mac.finalize().into_bytes().to_vec())
        })?;
        Ok(PyBytes::new_bound(py, &result).into())
    }

    fn verify(&self, py: Python<'_>, key: &[u8], message: &[u8], signature: &str) -> PyResult<bool> {
        let key = key.to_vec();
        let message = message.to_vec();
        let signature = signature.to_string();
        py.allow_threads(|| {
            let expected = from_hex(&signature).ok_or_else(|| {
                pyo3::exceptions::PyValueError::new_err("invalid hex signature")
            })?;
            let mut mac = <HmacSha256 as Mac>::new_from_slice(&key)
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
            mac.update(&message);
            Ok(mac.verify_slice(&expected).is_ok())
        })
    }
}

pub struct HmacSha512Algorithm;

impl HmacSha512Algorithm {
    pub fn new() -> Self {
        Self
    }
}

impl Default for HmacSha512Algorithm {
    fn default() -> Self {
        Self::new()
    }
}

impl HmacAlgorithmTrait for HmacSha512Algorithm {
    fn kind(&self) -> &'static str {
        "hmac-sha512"
    }

    fn hmac(&self, py: Python<'_>, key: &[u8], message: &[u8]) -> PyResult<String> {
        let key = key.to_vec();
        let message = message.to_vec();
        py.allow_threads(|| {
            let mut mac = <HmacSha512 as Mac>::new_from_slice(&key)
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
            mac.update(&message);
            let result = mac.finalize().into_bytes();
            Ok(to_hex(&result))
        })
    }

    fn hmac_bytes(&self, py: Python<'_>, key: &[u8], message: &[u8]) -> PyResult<PyObject> {
        let key = key.to_vec();
        let message = message.to_vec();
        let result = py.allow_threads(|| -> Result<Vec<u8>, pyo3::PyErr> {
            let mut mac = <HmacSha512 as Mac>::new_from_slice(&key)
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
            mac.update(&message);
            Ok(mac.finalize().into_bytes().to_vec())
        })?;
        Ok(PyBytes::new_bound(py, &result).into())
    }

    fn verify(&self, py: Python<'_>, key: &[u8], message: &[u8], signature: &str) -> PyResult<bool> {
        let key = key.to_vec();
        let message = message.to_vec();
        let signature = signature.to_string();
        py.allow_threads(|| {
            let expected = from_hex(&signature).ok_or_else(|| {
                pyo3::exceptions::PyValueError::new_err("invalid hex signature")
            })?;
            let mut mac = <HmacSha512 as Mac>::new_from_slice(&key)
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
            mac.update(&message);
            Ok(mac.verify_slice(&expected).is_ok())
        })
    }
}
