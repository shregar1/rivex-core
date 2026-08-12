use super::super::abstraction::QuicConstantTrait;

/// Trait for QUIC request constants.
pub trait QuicRequestConstantTrait: QuicConstantTrait {
    fn request_kind(&self) -> &'static str;
}
