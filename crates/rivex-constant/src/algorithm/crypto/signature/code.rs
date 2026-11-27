use crate::abstraction::ConstantTrait;

use super::super::super::abstraction::AlgorithmConstantTrait;
use super::super::abstraction::CryptoConstantTrait;

use super::abstraction::SignatureConstantTrait;

pub struct SignatureCode;

impl SignatureCode {
    pub const RSA_2048: u8 = 0;
    pub const RSA_3072: u8 = 1;
    pub const RSA_4096: u8 = 2;
    pub const ECDSA_P256: u8 = 3;
    pub const ECDSA_P384: u8 = 4;
    pub const ED25519: u8 = 5;
    pub const RSA_PSS: u8 = 6;
}

impl ConstantTrait for SignatureCode {
    fn kind(&self) -> &'static str {
        "SignatureCode"
    }
}

impl AlgorithmConstantTrait for SignatureCode {
    fn algo_kind(&self) -> &'static str {
        "crypto"
    }
}

impl CryptoConstantTrait for SignatureCode {
    fn crypto_kind(&self) -> &'static str {
        "signature"
    }
}

impl SignatureConstantTrait for SignatureCode {
    fn signature_kind(&self) -> &'static str {
        "code"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_signature_codes() {
        assert_eq!(SignatureCode::RSA_2048, 0);
        assert_eq!(SignatureCode::ED25519, 5);
        assert_eq!(SignatureCode::RSA_PSS, 6);
    }
}
