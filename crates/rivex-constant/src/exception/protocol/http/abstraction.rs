//! HTTP exception constant trait interfaces and abstractions.

use crate::exception::abstraction::ExceptionConstantTrait;
use crate::protocol::http::abstraction::HTTPConstantTrait;

/// Trait for HTTP exception constants.
///
/// Exposes an `http_exception_kind` identifying the role of the
/// constant (code, label, description, ...).
pub trait HTTPExceptionConstantTrait: ExceptionConstantTrait + HTTPConstantTrait {
    fn http_exception_kind(&self) -> &'static str;
}