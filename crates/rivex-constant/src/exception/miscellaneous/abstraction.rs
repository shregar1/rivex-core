//! Miscellaneous exception constant trait interfaces and abstractions.

use super::super::abstraction::ExceptionConstantTrait;

/// Trait for miscellaneous exception constants.
///
/// Exposes a `misc_exception_kind` identifying the role of the
/// constant (code, label, description, ...).
pub trait MiscellaneousExceptionConstantTrait: ExceptionConstantTrait {
    fn misc_exception_kind(&self) -> &'static str;
}