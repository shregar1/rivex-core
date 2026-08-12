use super::super::abstraction::AlgorithmConstantTrait;

/// Trait for encoding-algorithm constants.
pub trait EncodingConstantTrait: AlgorithmConstantTrait {
    fn encoding_kind(&self) -> &'static str;
}
