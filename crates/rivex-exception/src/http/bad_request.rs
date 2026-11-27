//! `400 Bad Request` exception.

use std::fmt;

use super::abstraction::{BaseException, HttpExceptionBase};

#[derive(Clone, Debug)]
pub struct BadRequestException(pub BaseException);

impl BadRequestException {
    /// 400 BAD_REQUEST. `key = "BAD_REQUEST"`,
    /// `code = "BAD_REQUEST"`.
    pub fn new(message: impl Into<String>) -> Self {
        Self(
            BaseException::new(400, message)
                .with_key("BAD_REQUEST")
                .with_code("BAD_REQUEST"),
        )
    }
}

impl HttpExceptionBase for BadRequestException {
    fn base(&self) -> &BaseException { &self.0 }
}

impl fmt::Display for BadRequestException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "BadRequestException: {}", self.0.message)
    }
}

impl std::error::Error for BadRequestException {}
