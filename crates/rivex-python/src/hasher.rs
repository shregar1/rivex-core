//! Rust-native password hashing -- bcrypt and Argon2id.
//!
//! Exposes four functions to Python via PyO3:
//!
//! - `hash_password(password, algorithm="argon2")` -- hash with chosen algorithm
//! - `verify_password(password, hash)` -- verify against any supported hash
//! - `hash_bcrypt(password, rounds=12)` -- bcrypt-specific hashing
//! - `hash_argon2(password)` -- argon2id-specific hashing
//!
//! All hashing operations release the GIL via `py.allow_threads` so that
//! other Python threads can run concurrently during the CPU-intensive work.

use pyo3::prelude::*;

use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;

// ---------------------------------------------------------------------------
// Argon2id helpers
// ---------------------------------------------------------------------------

/// Hash a password with Argon2id using default parameters.
///
/// Returns the PHC-formatted hash string (e.g. `$argon2id$v=19$m=...`).
fn argon2_hash(password: &str) -> Result<String, String> {
    // Generate a random salt using getrandom (no OsRng needed)
    let mut salt_bytes = [0u8; 16];
    getrandom::getrandom(&mut salt_bytes)
        .map_err(|e| format!("rng error: {}", e))?;
    let salt = SaltString::encode_b64(&salt_bytes)
        .map_err(|e| format!("salt encoding error: {}", e))?;
    let argon2 = Argon2::default();
    argon2
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| format!("argon2 hash error: {}", e))
}

/// Verify a password against an Argon2id PHC hash string.
fn argon2_verify(password: &str, hash: &str) -> Result<bool, String> {
    let parsed = PasswordHash::new(hash).map_err(|e| format!("invalid argon2 hash: {}", e))?;
    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok())
}

// ---------------------------------------------------------------------------
// bcrypt helpers
// ---------------------------------------------------------------------------

/// Hash a password with bcrypt at the given cost (rounds).
fn bcrypt_hash(password: &str, rounds: u32) -> Result<String, String> {
    bcrypt::hash(password, rounds).map_err(|e| format!("bcrypt hash error: {}", e))
}

/// Verify a password against a bcrypt hash string.
fn bcrypt_verify(password: &str, hash: &str) -> Result<bool, String> {
    bcrypt::verify(password, hash).map_err(|e| format!("bcrypt verify error: {}", e))
}

// ---------------------------------------------------------------------------
// PyO3 exposed functions
// ---------------------------------------------------------------------------

/// Hash a password using the specified algorithm.
///
/// Args:
///     password: The plaintext password to hash.
///     algorithm: Either `"argon2"` (default) or `"bcrypt"`.
///
/// Returns:
///     str: The hashed password string.
///
/// Raises:
///     ValueError: If the algorithm is not supported or hashing fails.
#[pyfunction]
#[pyo3(signature = (password, algorithm="argon2"))]
pub fn hash_password(py: Python<'_>, password: &str, algorithm: &str) -> PyResult<String> {
    let password = password.to_string();
    let algorithm = algorithm.to_string();
    py.allow_threads(move || match algorithm.as_str() {
        "argon2" => argon2_hash(&password)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e)),
        "bcrypt" => bcrypt_hash(&password, 12)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e)),
        _ => Err(pyo3::exceptions::PyValueError::new_err(format!(
            "unsupported algorithm: {} (expected \"argon2\" or \"bcrypt\")",
            algorithm
        ))),
    })
}

/// Verify a password against a hash, auto-detecting the algorithm.
///
/// The algorithm is detected from the hash prefix:
/// - `$argon2` -> Argon2id verification
/// - `$2b$` / `$2a$` / `$2y$` -> bcrypt verification
///
/// Args:
///     password: The plaintext password to verify.
///     hash: The hash string to verify against.
///
/// Returns:
///     bool: `True` if the password matches, `False` otherwise.
///
/// Raises:
///     ValueError: If the hash format is not recognised or verification fails.
#[pyfunction]
pub fn verify_password(py: Python<'_>, password: &str, hash: &str) -> PyResult<bool> {
    let password = password.to_string();
    let hash = hash.to_string();
    py.allow_threads(move || {
        if hash.starts_with("$argon2") {
            argon2_verify(&password, &hash)
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(e))
        } else if hash.starts_with("$2b$")
            || hash.starts_with("$2a$")
            || hash.starts_with("$2y$")
        {
            bcrypt_verify(&password, &hash)
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(e))
        } else {
            Err(pyo3::exceptions::PyValueError::new_err(
                "unrecognised hash format (expected argon2 or bcrypt)",
            ))
        }
    })
}

/// Hash a password with bcrypt at a specific cost.
///
/// Args:
///     password: The plaintext password to hash.
///     rounds: The bcrypt cost factor (default 12). Higher values are slower
///             but more resistant to brute-force attacks.
///
/// Returns:
///     str: The bcrypt hash string (e.g. `$2b$12$...`).
///
/// Raises:
///     ValueError: If hashing fails.
#[pyfunction]
#[pyo3(signature = (password, rounds=12))]
pub fn hash_bcrypt(py: Python<'_>, password: &str, rounds: u32) -> PyResult<String> {
    let password = password.to_string();
    py.allow_threads(move || {
        bcrypt_hash(&password, rounds)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e))
    })
}

/// Hash a password with Argon2id using recommended defaults.
///
/// Args:
///     password: The plaintext password to hash.
///
/// Returns:
///     str: The Argon2id PHC hash string (e.g. `$argon2id$v=19$m=...`).
///
/// Raises:
///     ValueError: If hashing fails.
#[pyfunction]
pub fn hash_argon2(py: Python<'_>, password: &str) -> PyResult<String> {
    let password = password.to_string();
    py.allow_threads(move || {
        argon2_hash(&password).map_err(|e| pyo3::exceptions::PyValueError::new_err(e))
    })
}
