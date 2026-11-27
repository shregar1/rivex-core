//! `409 Conflict` exception.

use std::fmt;

use super::abstraction::{BaseException, HttpExceptionBase};

#[derive(Clone, Debug)]
pub struct ConflictException(pub BaseException);

impl ConflictException {
    /// 409 CONFLICT. `key = "CONFLICT"`,
    /// `code = "CONFLICT"`.
    pub fn new(message: impl Into<String>) -> Self {
        Self(
            BaseException::new(409, message)
                .with_key("CONFLICT")
                .with_code("CONFLICT"),
        )
    }
}

impl HttpExceptionBase for ConflictException {
    fn base(&self) -> &BaseException { &self.0 }
}

impl fmt::Display for ConflictException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ConflictException: {}", self.0.message)
    }
}

impl std::error::Error for ConflictException {}
