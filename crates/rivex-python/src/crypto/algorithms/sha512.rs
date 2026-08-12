//! SHA-512 digest algorithm implementation.

use pyo3::prelude::*;
use pyo3::types::PyBytes;
use sha2::{Digest, Sha512};

use super::abstraction::DigestAlgorithmTrait;

const HEX_LUT: &[u8; 16] = b"0123456789abcdef";

fn to_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        s.push(HEX_LUT[(b >> 4) as usize] as char);
        s.push(HEX_LUT[(b & 0x0f) as usize] as char);
    }
    s
}

pub struct Sha512Algorithm;

impl Sha512Algorithm {
    pub fn new() -> Self {
        Self
    }
}

impl Default for Sha512Algorithm {
    fn default() -> Self {
        Self::new()
    }
}

impl DigestAlgorithmTrait for Sha512Algorithm {
    fn kind(&self) -> &'static str {
        "sha512"
    }

    fn digest(&self, py: Python<'_>, data: &[u8]) -> String {
        let data = data.to_vec();
        py.allow_threads(|| {
            let digest = Sha512::digest(&data);
            to_hex(&digest)
        })
    }

    fn digest_bytes(&self, py: Python<'_>, data: &[u8]) -> PyObject {
        let data = data.to_vec();
        let result = py.allow_threads(|| Sha512::digest(&data).to_vec());
        PyBytes::new_bound(py, &result).into()
    }
}
