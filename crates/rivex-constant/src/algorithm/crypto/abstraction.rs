use super::super::abstraction::AlgorithmConstantTrait;

/// Trait for cryptographic-algorithm constants.
pub trait CryptoConstantTrait: AlgorithmConstantTrait {
    fn crypto_kind(&self) -> &'static str;
}
