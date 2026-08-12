//! HTTP-specific constant trait interfaces and abstractions.

use crate::abstraction::ConstantTrait;

/// Trait for HTTP-layer constants.
///
/// Extends [`ConstantTrait`] to mark a type as belonging to the
/// HTTP layer, and exposes an `http_kind` identifying the role of
/// the constant (chunk, mime, server, request, response, ...).
pub trait HTTPConstantTrait: ConstantTrait {
    fn http_kind(&self) -> &'static str;
}
