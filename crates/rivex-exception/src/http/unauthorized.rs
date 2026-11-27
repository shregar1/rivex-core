//! `401 Unauthorized` exception.

use std::fmt;

use super::abstraction::{BaseException, HttpExceptionBase};

#[derive(Clone, Debug)]
pub struct UnauthorizedException(pub BaseException);

impl UnauthorizedException {
    /// 401 UNAUTHORIZED. `key = "UNAUTHORIZED"`,
    /// `code = "UNAUTHORIZED"`.
    pub fn new(message: impl Into<String>) -> Self {
        Self(
            BaseException::new(401, message)
                .with_key("UNAUTHORIZED")
                .with_code("UNAUTHORIZED"),
        )
    }
}

impl HttpExceptionBase for UnauthorizedException {
    fn base(&self) -> &BaseException { &self.0 }
}

impl fmt::Display for UnauthorizedException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "UnauthorizedException: {}", self.0.message)
    }
}

impl std::error::Error for UnauthorizedException {}
