use super::super::abstraction::AlgorithmConstantTrait;

/// Trait for compression-algorithm constants.
pub trait CompressionConstantTrait: AlgorithmConstantTrait {
    fn compression_kind(&self) -> &'static str;
}
