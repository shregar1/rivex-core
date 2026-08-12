//! Request-side constant trait interfaces and abstractions.

use crate::abstraction::ConstantTrait;

use super::super::abstraction::HTTPConstantTrait;

/// Trait for HTTP request-direction constants.
///
/// Extends [`HTTPConstantTrait`] to mark a type as belonging to the
/// request side of an HTTP exchange, and exposes a `request_kind`
/// that identifies the role of the constant (status, header, entity, ...).
pub trait RequestConstantTrait: HTTPConstantTrait {
    fn request_kind(&self) -> &'static str;
}
