use super::super::abstraction::AlgorithmConstantTrait;

/// Trait for hashing-algorithm constants.
pub trait HashingConstantTrait: AlgorithmConstantTrait {
    fn hashing_kind(&self) -> &'static str;
}
