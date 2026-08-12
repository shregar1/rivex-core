use crate::abstraction::ConstantTrait;

use super::super::abstraction::AlgorithmConstantTrait;
use super::abstraction::CryptoConstantTrait;

pub struct CryptoLabel;

impl CryptoLabel {
    pub const AES_128_CBC: &str = "AES-128-CBC";
    pub const AES_128_GCM: &str = "AES-128-GCM";
    pub const AES_256_CBC: &str = "AES-256-CBC";
    pub const AES_256_GCM: &str = "AES-256-GCM";
    pub const CHACHA20_POLY1305: &str = "ChaCha20-Poly1305";
    pub const RSA_2048: &str = "RSA-2048";
    pub const RSA_3072: &str = "RSA-3072";
    pub const RSA_4096: &str = "RSA-4096";
    pub const ECDSA_P256: &str = "ECDSA-P256";
    pub const ECDSA_P384: &str = "ECDSA-P384";
    pub const ED25519: &str = "Ed25519";
    pub const X25519: &str = "X25519";
    pub const RSA_OAEP: &str = "RSA-OAEP";
    pub const RSA_PSS: &str = "RSA-PSS";
}

impl ConstantTrait for CryptoLabel {
    fn kind(&self) -> &'static str {
        "CryptoLabel"
    }
}

impl AlgorithmConstantTrait for CryptoLabel {
    fn algo_kind(&self) -> &'static str {
        "crypto"
    }
}

impl CryptoConstantTrait for CryptoLabel {
    fn crypto_kind(&self) -> &'static str {
        "label"
    }
}
