//! Abstraction layer and unified password hasher engine.

use super::algorithms::{default_algorithms, HashingAlgorithmTrait};

/// Unified dispatcher engine to handle hashing algorithm abstractions.
pub struct HasherEngine {
    algorithms: Vec<Box<dyn HashingAlgorithmTrait>>,
}

impl HasherEngine {
    pub fn new() -> Self {
        Self {
            algorithms: default_algorithms(),
        }
    }

    /// Register a new algorithm implementation dynamically.
    #[allow(dead_code)]
    pub fn register_algorithm(&mut self, algorithm: Box<dyn HashingAlgorithmTrait>) {
        self.algorithms.push(algorithm);
    }

    pub fn hash(&self, password: &str, algorithm: &str) -> Result<String, String> {
        for algo in &self.algorithms {
            if algo.name() == algorithm {
                return algo.hash_password(password);
            }
        }
        let supported: Vec<&str> = self.algorithms.iter().map(|a| a.name()).collect();
        Err(format!(
            "unsupported algorithm: {} (expected one of: {})",
            algorithm,
            supported.join(", ")
        ))
    }

    pub fn verify(&self, password: &str, hash: &str) -> Result<bool, String> {
        for algo in &self.algorithms {
            if algo.supports_hash(hash) {
                return algo.verify_password(password, hash);
            }
        }
        let supported: Vec<&str> = self.algorithms.iter().map(|a| a.name()).collect();
        Err(format!(
            "unrecognised hash format (expected one of: {})",
            supported.join(", ")
        ))
    }
}

impl Default for HasherEngine {
    fn default() -> Self {
        Self::new()
    }
}

use pyo3::prelude::*;

/// PyO3 exposed unified PasswordHasherEngine class.
#[pyclass(name = "PasswordHasherEngine")]
pub struct PasswordHasherEngine {
    #[allow(dead_code)]
    engine: HasherEngine,
}

#[pymethods]
impl PasswordHasherEngine {
    #[new]
    pub fn new() -> Self {
        Self {
            engine: HasherEngine::new(),
        }
    }

    /// Hash a password using the specified algorithm.
    #[pyo3(signature = (password, algorithm=crate::constants::HashAlgorithm::ARGON2))]
    pub fn hash(&self, py: Python<'_>, password: &str, algorithm: &str) -> PyResult<String> {
        let password = password.to_string();
        let algorithm = algorithm.to_string();
        py.allow_threads(move || {
            let engine = HasherEngine::new();
            engine
                .hash(&password, &algorithm)
                .map_err(pyo3::exceptions::PyValueError::new_err)
        })
    }

    /// Verify a password against a hash string, auto-detecting the algorithm.
    pub fn verify(&self, py: Python<'_>, password: &str, hash: &str) -> PyResult<bool> {
        let password = password.to_string();
        let hash = hash.to_string();
        py.allow_threads(move || {
            let engine = HasherEngine::new();
            engine
                .verify(&password, &hash)
                .map_err(pyo3::exceptions::PyValueError::new_err)
        })
    }
}
