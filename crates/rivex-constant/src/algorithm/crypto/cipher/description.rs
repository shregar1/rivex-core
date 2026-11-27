use crate::abstraction::ConstantTrait;

use super::super::super::abstraction::AlgorithmConstantTrait;
use super::super::abstraction::CryptoConstantTrait;

use super::abstraction::CipherConstantTrait;

pub struct CipherDescription;

impl CipherDescription {
    pub const AES_128_CBC: &str =
        "AES-128 in CBC mode — 128-bit key, block cipher with cipher-block-chaining. Requires random IVs.";
    pub const AES_128_GCM: &str =
        "AES-128 in GCM mode — authenticated encryption with associated data (AEAD). Recommended for new code.";
    pub const AES_256_CBC: &str =
        "AES-256 in CBC mode — 256-bit key, CBC mode. Stronger key but same mode caveats as 128-bit variant.";
    pub const AES_256_GCM: &str =
        "AES-256 in GCM mode — 256-bit key AEAD. Highest security level commonly used with TLS 1.3.";
    pub const CHACHA20_POLY1305: &str =
        "ChaCha20-Poly1305 — modern AEAD cipher that does not rely on hardware AES-NI instructions.";
    pub const FERNET: &str =
        "Fernet — symmetric encryption specification using AES-128-CBC and HMAC-SHA256 with timestamp verification.";
}

impl ConstantTrait for CipherDescription {
    fn kind(&self) -> &'static str {
        "CipherDescription"
    }
}

impl AlgorithmConstantTrait for CipherDescription {
    fn algo_kind(&self) -> &'static str {
        "crypto"
    }
}

impl CryptoConstantTrait for CipherDescription {
    fn crypto_kind(&self) -> &'static str {
        "cipher"
    }
}

impl CipherConstantTrait for CipherDescription {
    fn cipher_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cipher_descriptions() {
        assert!(!CipherDescription::AES_128_GCM.is_empty());
        assert!(!CipherDescription::FERNET.is_empty());
    }
}
