//! Argon2 PyO3 class wrapper.

use pyo3::prelude::*;

use super::algorithms::argon2::Argon2Algorithm;
use super::algorithms::abstraction::HashingAlgorithmTrait;

/// PyO3 exposed Argon2 class.
#[pyclass(name = "Argon2")]
pub struct Argon2 {
    #[allow(dead_code)]
    inner: Argon2Algorithm,
}

#[pymethods]
impl Argon2 {
    #[new]
    pub fn new() -> Self {
        Self {
            inner: Argon2Algorithm::new(),
        }
    }

    /// Hash a password with Argon2 using recommended defaults.
    #[staticmethod]
    pub fn hash(py: Python<'_>, password: &str) -> PyResult<String> {
        let password = password.to_string();
        py.allow_threads(move || {
            let algo = Argon2Algorithm::new();
            algo.hash_password(&password)
                .map_err(pyo3::exceptions::PyValueError::new_err)
        })
    }

    /// Verify a password against an Argon2 hash string.
    pub fn verify(&self, py: Python<'_>, password: &str, hash: &str) -> PyResult<bool> {
        let password = password.to_string();
        let hash = hash.to_string();
        py.allow_threads(move || {
            let algo = Argon2Algorithm::new();
            algo.verify_password(&password, &hash)
                .map_err(pyo3::exceptions::PyValueError::new_err)
        })
    }
}
