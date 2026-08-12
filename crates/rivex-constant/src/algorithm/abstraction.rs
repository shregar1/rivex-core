//! Algorithm-specific constant trait interfaces and abstractions.

use crate::abstraction::ConstantTrait;

/// Trait for algorithm-layer constants.
///
/// Exposes an `algo_kind` identifying the role of the constant
/// (code, label, description, default, ...).
pub trait AlgorithmConstantTrait: ConstantTrait {
    fn algo_kind(&self) -> &'static str;
}
