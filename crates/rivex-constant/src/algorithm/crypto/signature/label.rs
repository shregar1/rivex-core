use crate::abstraction::ConstantTrait;

use super::super::super::abstraction::AlgorithmConstantTrait;
use super::super::abstraction::CryptoConstantTrait;

use super::abstraction::SignatureConstantTrait;

pub struct SignatureLabel;

impl SignatureLabel {
    pub const RSA_2048: &str = "RSA-2048";
    pub const RSA_3072: &str = "RSA-3072";
    pub const RSA_4096: &str = "RSA-4096";
    pub const ECDSA_P256: &str = "ECDSA-P256";
    pub const ECDSA_P384: &str = "ECDSA-P384";
    pub const ED25519: &str = "Ed25519";
    pub const RSA_PSS: &str = "RSA-PSS";
}

impl ConstantTrait for SignatureLabel {
    fn kind(&self) -> &'static str {
        "SignatureLabel"
    }
}

impl AlgorithmConstantTrait for SignatureLabel {
    fn algo_kind(&self) -> &'static str {
        "crypto"
    }
}

impl CryptoConstantTrait for SignatureLabel {
    fn crypto_kind(&self) -> &'static str {
        "signature"
    }
}

impl SignatureConstantTrait for SignatureLabel {
    fn signature_kind(&self) -> &'static str {
        "label"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_signature_labels() {
        assert_eq!(SignatureLabel::RSA_2048, "RSA-2048");
        assert_eq!(SignatureLabel::ED25519, "Ed25519");
    }
}
