//! `409 Duplicate Key` exception.

use std::fmt;

use super::abstraction::{BaseException, HttpExceptionBase};

#[derive(Clone, Debug)]
pub struct DuplicateKeyException(pub BaseException);

impl DuplicateKeyException {
    /// 409 DUPLICATE_KEY. `key = "DUPLICATE_KEY"`,
    /// `code = "DUPLICATE_KEY"`.
    pub fn new(message: impl Into<String>) -> Self {
        Self(
            BaseException::new(409, message)
                .with_key("DUPLICATE_KEY")
                .with_code("DUPLICATE_KEY"),
        )
    }
}

impl HttpExceptionBase for DuplicateKeyException {
    fn base(&self) -> &BaseException { &self.0 }
}

impl fmt::Display for DuplicateKeyException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "DuplicateKeyException: {}", self.0.message)
    }
}

impl std::error::Error for DuplicateKeyException {}
