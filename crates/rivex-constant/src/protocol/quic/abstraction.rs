//! QUIC-specific constant trait interfaces and abstractions.

use crate::protocol::abstraction::ProtocolConstantTrait;

/// Trait for QUIC-layer constants.
///
/// Exposes a `quic_kind` identifying the role of the constant
/// (default, description, method, status, request, response, ...).
pub trait QuicConstantTrait: ProtocolConstantTrait {
    fn quic_kind(&self) -> &'static str;
}
