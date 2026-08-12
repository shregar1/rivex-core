use super::super::abstraction::QuicConstantTrait;

/// Trait for QUIC response constants.
pub trait QuicResponseConstantTrait: QuicConstantTrait {
    fn response_kind(&self) -> &'static str;
}
