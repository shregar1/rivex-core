//! QUIC-specific constant trait interfaces and abstractions.

use crate::abstraction::ConstantTrait;

/// Trait for QUIC-layer constants.
///
/// Exposes a `quic_kind` identifying the role of the constant
/// (default, description, method, status, request, response, ...).
pub trait QuicConstantTrait: ConstantTrait {
    fn quic_kind(&self) -> &'static str;
}
