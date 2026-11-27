use crate::abstraction::ConstantTrait;

use super::super::super::abstraction::AlgorithmConstantTrait;
use super::super::abstraction::CryptoConstantTrait;

use super::abstraction::CipherConstantTrait;

pub struct CipherLabel;

impl CipherLabel {
    pub const AES_128_CBC: &str = "AES-128-CBC";
    pub const AES_128_GCM: &str = "AES-128-GCM";
    pub const AES_256_CBC: &str = "AES-256-CBC";
    pub const AES_256_GCM: &str = "AES-256-GCM";
    pub const CHACHA20_POLY1305: &str = "ChaCha20-Poly1305";
    pub const FERNET: &str = "Fernet";
}

impl ConstantTrait for CipherLabel {
    fn kind(&self) -> &'static str {
        "CipherLabel"
    }
}

impl AlgorithmConstantTrait for CipherLabel {
    fn algo_kind(&self) -> &'static str {
        "crypto"
    }
}

impl CryptoConstantTrait for CipherLabel {
    fn crypto_kind(&self) -> &'static str {
        "cipher"
    }
}

impl CipherConstantTrait for CipherLabel {
    fn cipher_kind(&self) -> &'static str {
        "label"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cipher_labels() {
        assert_eq!(CipherLabel::AES_128_CBC, "AES-128-CBC");
        assert_eq!(CipherLabel::CHACHA20_POLY1305, "ChaCha20-Poly1305");
    }
}
