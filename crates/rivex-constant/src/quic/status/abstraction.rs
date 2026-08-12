use super::super::abstraction::QuicConstantTrait;

/// Trait for QUIC status constants.
pub trait QuicStatusConstantTrait: QuicConstantTrait {
    fn status_kind(&self) -> &'static str;
}
