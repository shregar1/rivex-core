//! bcrypt PyO3 class wrapper.

use pyo3::prelude::*;

use super::algorithms::bcrypt::BcryptAlgorithm;
use super::algorithms::abstraction::HashingAlgorithmTrait;

/// PyO3 exposed Bcrypt class.
#[pyclass(name = "Bcrypt")]
pub struct Bcrypt {
    rounds: u32,
}

#[pymethods]
impl Bcrypt {
    #[new]
    #[pyo3(signature = (rounds=12))]
    pub fn new(rounds: u32) -> Self {
        Self { rounds }
    }

    /// Hash a password using bcrypt (instance method using configured cost).
    #[pyo3(signature = (password, rounds=None))]
    pub fn hash(&self, py: Python<'_>, password: &str, rounds: Option<u32>) -> PyResult<String> {
        let password = password.to_string();
        let rounds = rounds.unwrap_or(self.rounds);
        py.allow_threads(move || {
            let algo = BcryptAlgorithm::new(rounds);
            algo.hash_password(&password)
                .map_err(pyo3::exceptions::PyValueError::new_err)
        })
    }

    /// Verify a password against a bcrypt hash string.
    pub fn verify(&self, py: Python<'_>, password: &str, hash: &str) -> PyResult<bool> {
        let password = password.to_string();
        let hash = hash.to_string();
        let rounds = self.rounds;
        py.allow_threads(move || {
            let algo = BcryptAlgorithm::new(rounds);
            algo.verify_password(&password, &hash)
                .map_err(pyo3::exceptions::PyValueError::new_err)
        })
    }
}
