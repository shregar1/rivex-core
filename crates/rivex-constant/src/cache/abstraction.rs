//! Cache-specific constant trait interfaces and abstractions.

use crate::abstraction::ConstantTrait;

/// Trait for cache-related constants.
///
/// Extends [`ConstantTrait`] to mark a type as belonging to the
/// caching subsystem, and exposes a `cache_kind` identifying the
/// role of the constant (method, description, default, ...).
pub trait CacheConstantTrait: ConstantTrait {
    fn cache_kind(&self) -> &'static str;
}
