
use super::super::abstraction::CryptoConstantTrait;

/// Trait for signature (asymmetric authentication) algorithm constants.
pub trait SignatureConstantTrait: CryptoConstantTrait {
    fn signature_kind(&self) -> &'static str;
}
