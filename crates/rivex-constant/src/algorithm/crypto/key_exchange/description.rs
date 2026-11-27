use crate::abstraction::ConstantTrait;

use super::super::super::abstraction::AlgorithmConstantTrait;
use super::super::abstraction::CryptoConstantTrait;

use super::abstraction::KeyExchangeConstantTrait;

pub struct KeyExchangeDescription;

impl KeyExchangeDescription {
    pub const X25519: &str =
        "X25519 — modern elliptic-curve Diffie–Hellman key-agreement primitive.";
    pub const RSA_OAEP: &str =
        "RSA-OAEP — RSA Optimal Asymmetric Encryption Padding, used for RSA-based encryption and key transport.";
}

impl ConstantTrait for KeyExchangeDescription {
    fn kind(&self) -> &'static str {
        "KeyExchangeDescription"
    }
}

impl AlgorithmConstantTrait for KeyExchangeDescription {
    fn algo_kind(&self) -> &'static str {
        "crypto"
    }
}

impl CryptoConstantTrait for KeyExchangeDescription {
    fn crypto_kind(&self) -> &'static str {
        "key_exchange"
    }
}

impl KeyExchangeConstantTrait for KeyExchangeDescription {
    fn key_exchange_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_key_exchange_descriptions() {
        assert!(!KeyExchangeDescription::X25519.is_empty());
        assert!(!KeyExchangeDescription::RSA_OAEP.is_empty());
    }
}
