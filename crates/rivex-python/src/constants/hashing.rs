//! Hashing algorithm constants and PyO3 class.

use pyo3::prelude::*;

use super::abstraction::ConstantTrait;

/// Hashing algorithm constants exposed to Python.
#[pyclass(name = "HashAlgorithm")]
pub struct HashAlgorithm;

impl ConstantTrait for HashAlgorithm {
    fn kind(&self) -> &'static str {
        "HashAlgorithm"
    }
}

#[pymethods]
impl HashAlgorithm {
    #[classattr]
    pub const ARGON2: &'static str = "argon2";

    #[classattr]
    pub const BCRYPT: &'static str = "bcrypt";
}
