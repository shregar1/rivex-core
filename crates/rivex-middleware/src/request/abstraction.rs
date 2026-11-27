//! Request-scoped middleware trait interfaces and abstractions.

use crate::abstraction::MiddlewareTrait;

/// Trait for request-scoped middleware components.
///
/// Every middleware in this module (identifiers, header stamping,
/// started/ended stamps, timeout, validation) implements it as a
/// common identity marker. The folder-local traits
/// ([`RequestIdMiddlewareTrait`](super::id::RequestIdMiddlewareTrait),
/// [`HeaderMiddlewareTrait`](super::header::HeaderMiddlewareTrait))
/// extend this trait.
pub trait RequestMiddlewareTrait: MiddlewareTrait {}