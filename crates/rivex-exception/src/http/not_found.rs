//! `404 Not Found` exception.

use std::fmt;

use super::abstraction::{BaseException, HttpExceptionBase};

#[derive(Clone, Debug)]
pub struct NotFoundException(pub BaseException);

impl NotFoundException {
    /// 404 RESOURCE_NOT_FOUND. `key = "RESOURCE_NOT_FOUND"`,
    /// `code = "RESOURCE_NOT_FOUND"`.
    pub fn new(message: impl Into<String>) -> Self {
        Self(
            BaseException::new(404, message)
                .with_key("RESOURCE_NOT_FOUND")
                .with_code("RESOURCE_NOT_FOUND"),
        )
    }
}

impl HttpExceptionBase for NotFoundException {
    fn base(&self) -> &BaseException { &self.0 }
}

impl fmt::Display for NotFoundException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "NotFoundException: {}", self.0.message)
    }
}

impl std::error::Error for NotFoundException {}
