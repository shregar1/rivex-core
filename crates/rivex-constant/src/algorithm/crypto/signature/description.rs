use crate::abstraction::ConstantTrait;

use super::super::super::abstraction::AlgorithmConstantTrait;
use super::super::abstraction::CryptoConstantTrait;

use super::abstraction::SignatureConstantTrait;

pub struct SignatureDescription;

impl SignatureDescription {
    pub const RSA_2048: &str =
        "RSA with 2048-bit modulus — minimum key size considered acceptable for new deployments.";
    pub const RSA_3072: &str =
        "RSA with 3072-bit modulus — recommended for data protected beyond 2030.";
    pub const RSA_4096: &str =
        "RSA with 4096-bit modulus — highest commonly used RSA key size.";
    pub const ECDSA_P256: &str =
        "ECDSA on the NIST P-256 curve — widely supported elliptic-curve signature scheme.";
    pub const ECDSA_P384: &str =
        "ECDSA on the NIST P-384 curve — higher-security variant for long-lived signatures.";
    pub const ED25519: &str =
        "Ed25519 — modern Edwards-curve signature scheme offering high speed and small signatures.";
    pub const RSA_PSS: &str =
        "RSA-PSS — Probabilistic Signature Scheme, recommended padding for RSA signatures.";
}

impl ConstantTrait for SignatureDescription {
    fn kind(&self) -> &'static str {
        "SignatureDescription"
    }
}

impl AlgorithmConstantTrait for SignatureDescription {
    fn algo_kind(&self) -> &'static str {
        "crypto"
    }
}

impl CryptoConstantTrait for SignatureDescription {
    fn crypto_kind(&self) -> &'static str {
        "signature"
    }
}

impl SignatureConstantTrait for SignatureDescription {
    fn signature_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_signature_descriptions() {
        assert!(!SignatureDescription::RSA_2048.is_empty());
        assert!(!SignatureDescription::ED25519.is_empty());
    }
}
