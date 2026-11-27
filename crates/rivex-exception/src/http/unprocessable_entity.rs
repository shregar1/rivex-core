//! `422 Unprocessable Entity` exception.

use std::fmt;

use super::abstraction::{BaseException, HttpExceptionBase};

#[derive(Clone, Debug)]
pub struct UnprocessableEntityException(pub BaseException);

impl UnprocessableEntityException {
    /// 422 UNPROCESSABLE_ENTITY.
    /// `key = "UNPROCESSABLE_ENTITY"`,
    /// `code = "UNPROCESSABLE_ENTITY"`.
    pub fn new(message: impl Into<String>) -> Self {
        Self(
            BaseException::new(422, message)
                .with_key("UNPROCESSABLE_ENTITY")
                .with_code("UNPROCESSABLE_ENTITY"),
        )
    }
}

impl HttpExceptionBase for UnprocessableEntityException {
    fn base(&self) -> &BaseException { &self.0 }
}

impl fmt::Display for UnprocessableEntityException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "UnprocessableEntityException: {}", self.0.message)
    }
}

impl std::error::Error for UnprocessableEntityException {}
