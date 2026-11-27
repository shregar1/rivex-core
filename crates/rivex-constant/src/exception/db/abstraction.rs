//! Database exception constant trait interfaces and abstractions.

use super::super::abstraction::ExceptionConstantTrait;

/// Trait for database exception constants.
///
/// Exposes a `db_exception_kind` identifying the role of the
/// constant (code, label, description, ...).
pub trait DbExceptionConstantTrait: ExceptionConstantTrait {
    fn db_exception_kind(&self) -> &'static str;
}