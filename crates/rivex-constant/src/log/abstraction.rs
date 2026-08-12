//! Log-specific constant trait interfaces and abstractions.

use crate::abstraction::ConstantTrait;

/// Trait for log-related constants.
///
/// Extends [`ConstantTrait`] to mark a type as belonging to the
/// logging subsystem, and exposes a `log_kind` identifying the
/// role of the constant (level, description, default, ...).
pub trait LogConstantTrait: ConstantTrait {
    fn log_kind(&self) -> &'static str;
}
