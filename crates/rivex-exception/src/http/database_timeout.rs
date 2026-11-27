//! `409 Concurrency Conflict` exception.

use std::fmt;

use super::abstraction::{BaseException, HttpExceptionBase};

#[derive(Clone, Debug)]
pub struct ConcurrencyConflictException(pub BaseException);

impl ConcurrencyConflictException {
    /// 409 CONCURRENCY_CONFLICT. `key = "CONCURRENCY_CONFLICT"`,
    /// `code = "CONCURRENCY_CONFLICT"`.
    pub fn new(message: impl Into<String>) -> Self {
        Self(
            BaseException::new(409, message)
                .with_key("CONCURRENCY_CONFLICT")
                .with_code("CONCURRENCY_CONFLICT"),
        )
    }
}

impl HttpExceptionBase for ConcurrencyConflictException {
    fn base(&self) -> &BaseException { &self.0 }
}

impl fmt::Display for ConcurrencyConflictException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ConcurrencyConflictException: {}", self.0.message)
    }
}

impl std::error::Error for ConcurrencyConflictException {}
