//! `403 Forbidden` exception.

use std::fmt;

use super::abstraction::{BaseException, HttpExceptionBase};

#[derive(Clone, Debug)]
pub struct ForbiddenException(pub BaseException);

impl ForbiddenException {
    /// 403 FORBIDDEN. `key = "FORBIDDEN"`,
    /// `code = "FORBIDDEN"`.
    pub fn new(message: impl Into<String>) -> Self {
        Self(
            BaseException::new(403, message)
                .with_key("FORBIDDEN")
                .with_code("FORBIDDEN"),
        )
    }
}

impl HttpExceptionBase for ForbiddenException {
    fn base(&self) -> &BaseException { &self.0 }
}

impl fmt::Display for ForbiddenException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ForbiddenException: {}", self.0.message)
    }
}

impl std::error::Error for ForbiddenException {}
