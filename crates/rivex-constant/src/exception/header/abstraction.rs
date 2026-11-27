//! Header exception constant trait interfaces and abstractions.

use super::super::abstraction::ExceptionConstantTrait;

/// Trait for header exception constants.
///
/// Exposes a `header_exception_kind` identifying the role of the
/// constant (code, label, description, ...).
pub trait HeaderExceptionConstantTrait: ExceptionConstantTrait {
    fn header_exception_kind(&self) -> &'static str;
}