//! QUIC exception constant trait interfaces and abstractions.

use crate::exception::abstraction::ExceptionConstantTrait;
use crate::protocol::quic::abstraction::QuicConstantTrait;

/// Trait for QUIC exception constants.
///
/// Exposes a `quic_exception_kind` identifying the role of the
/// constant (code, label, description, message, ...).
pub trait QuicExceptionConstantTrait: ExceptionConstantTrait + QuicConstantTrait {
    fn quic_exception_kind(&self) -> &'static str;
}