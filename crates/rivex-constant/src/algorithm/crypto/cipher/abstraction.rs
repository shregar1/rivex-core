
use super::super::abstraction::CryptoConstantTrait;

/// Trait for cipher (symmetric encryption) algorithm constants.
pub trait CipherConstantTrait: CryptoConstantTrait {
    fn cipher_kind(&self) -> &'static str;
}
