//! `504 Gateway Timeout` exception.

use std::fmt;

use super::abstraction::{BaseException, HttpExceptionBase};

#[derive(Clone, Debug)]
pub struct TimeoutException(pub BaseException);

impl TimeoutException {
    /// 504 REQUEST_TIMEOUT. `key = "REQUEST_TIMEOUT"`,
    /// `code = "REQUEST_TIMEOUT"`.
    pub fn new(message: impl Into<String>) -> Self {
        Self(
            BaseException::new(504, message)
                .with_key("REQUEST_TIMEOUT")
                .with_code("REQUEST_TIMEOUT"),
        )
    }
}

impl HttpExceptionBase for TimeoutException {
    fn base(&self) -> &BaseException { &self.0 }
}

impl fmt::Display for TimeoutException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TimeoutException: {}", self.0.message)
    }
}

impl std::error::Error for TimeoutException {}
