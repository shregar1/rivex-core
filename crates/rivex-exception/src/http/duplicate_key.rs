//! `504 Database Timeout` exception.

use std::fmt;

use super::abstraction::{BaseException, HttpExceptionBase};

#[derive(Clone, Debug)]
pub struct DatabaseTimeoutException(pub BaseException);

impl DatabaseTimeoutException {
    /// 504 DATABASE_TIMEOUT. `key = "DATABASE_TIMEOUT"`,
    /// `code = "DATABASE_TIMEOUT"`.
    pub fn new(message: impl Into<String>) -> Self {
        Self(
            BaseException::new(504, message)
                .with_key("DATABASE_TIMEOUT")
                .with_code("DATABASE_TIMEOUT"),
        )
    }
}

impl HttpExceptionBase for DatabaseTimeoutException {
    fn base(&self) -> &BaseException { &self.0 }
}

impl fmt::Display for DatabaseTimeoutException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "DatabaseTimeoutException: {}", self.0.message)
    }
}

impl std::error::Error for DatabaseTimeoutException {}
