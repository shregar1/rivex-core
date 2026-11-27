//! `400 Constraint Violation` exception.

use std::fmt;

use super::abstraction::{BaseException, HttpExceptionBase};

#[derive(Clone, Debug)]
pub struct ConstraintViolationException(pub BaseException);

impl ConstraintViolationException {
    /// 400 CONSTRAINT_VIOLATION. `key = "CONSTRAINT_VIOLATION"`,
    /// `code = "CONSTRAINT_VIOLATION"`.
    pub fn new(message: impl Into<String>) -> Self {
        Self(
            BaseException::new(400, message)
                .with_key("CONSTRAINT_VIOLATION")
                .with_code("CONSTRAINT_VIOLATION"),
        )
    }
}

impl HttpExceptionBase for ConstraintViolationException {
    fn base(&self) -> &BaseException { &self.0 }
}

impl fmt::Display for ConstraintViolationException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ConstraintViolationException: {}", self.0.message)
    }
}

impl std::error::Error for ConstraintViolationException {}
