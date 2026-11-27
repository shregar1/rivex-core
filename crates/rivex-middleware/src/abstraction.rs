//! Middleware-specific trait interfaces and abstractions.

/// Trait for middleware constants and abstractions.
///
/// Exposes a `middleware_kind` identifying the role or category of a
/// middleware type (logging, security, compression, ...).
pub trait MiddlewareTrait {
    fn middleware_kind(&self) -> &'static str;
}
