//! Rate-limit-specific constant trait interfaces and abstractions.

use crate::abstraction::ConstantTrait;

/// Trait for rate-limit constants.
///
/// Exposes a `rl_kind` identifying the role of the constant
/// (code, label, description, default, ...).
pub trait RateLimitConstantTrait: ConstantTrait {
    fn rl_kind(&self) -> &'static str;
}
