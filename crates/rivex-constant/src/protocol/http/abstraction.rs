//! HTTP-specific constant trait interfaces and abstractions.

use crate::protocol::abstraction::ProtocolConstantTrait;

/// Trait for HTTP-layer constants.
///
/// Extends [`ProtocolConstantTrait`] to mark a type as belonging to
/// the HTTP layer, and exposes an `http_kind` identifying the role
/// of the constant (chunk, mime, server, request, response, ...).
pub trait HTTPConstantTrait: ProtocolConstantTrait {
    fn http_kind(&self) -> &'static str;
}
