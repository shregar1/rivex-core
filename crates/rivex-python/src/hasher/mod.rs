//! Rust-native password hashing -- bcrypt and Argon2id.
//!
//! Exposes PyO3 classes to Python:
//!
//! - `Argon2` -- Argon2id hasher class (`hash`, `verify`)
//! - `Bcrypt` -- Bcrypt hasher class (`hash`, `verify`)
//! - `PasswordHasherEngine` -- Unified password hasher engine class (`hash`, `verify`)

pub mod abstraction;
pub mod algorithms;
pub mod argon2;
pub mod bcrypt;

pub use abstraction::{HasherEngine, PasswordHasherEngine};
pub use argon2::Argon2;
pub use bcrypt::Bcrypt;

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

fn run_hash(password: String, algorithm: String, py: Python<'_>) -> PyResult<String> {
    py.allow_threads(move || {
        HasherEngine::new()
            .hash(&password, &algorithm)
            .map_err(PyValueError::new_err)
    })
}

/// Hash a password with the named algorithm ("argon2" or "bcrypt").
#[pyfunction]
#[pyo3(signature = (password, algorithm = "argon2"))]
pub fn hash_password(py: Python<'_>, password: &str, algorithm: &str) -> PyResult<String> {
    run_hash(password.to_string(), algorithm.to_string(), py)
}

/// Verify a password against a previously produced hash, auto-detecting the algorithm.
#[pyfunction]
pub fn verify_password(
    py: Python<'_>,
    password: &str,
    password_hash: &str,
) -> PyResult<bool> {
    let password = password.to_string();
    let password_hash = password_hash.to_string();
    py.allow_threads(move || {
        HasherEngine::new()
            .verify(&password, &password_hash)
            .map_err(PyValueError::new_err)
    })
}

/// Hash a password with bcrypt.
#[pyfunction]
pub fn hash_bcrypt(py: Python<'_>, password: &str) -> PyResult<String> {
    run_hash(password.to_string(), "bcrypt".to_string(), py)
}

/// Hash a password with Argon2id.
#[pyfunction]
pub fn hash_argon2(py: Python<'_>, password: &str) -> PyResult<String> {
    run_hash(password.to_string(), "argon2".to_string(), py)
}
