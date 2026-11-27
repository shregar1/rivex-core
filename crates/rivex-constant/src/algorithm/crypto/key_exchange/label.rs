use crate::abstraction::ConstantTrait;

use super::super::super::abstraction::AlgorithmConstantTrait;
use super::super::abstraction::CryptoConstantTrait;

use super::abstraction::KeyExchangeConstantTrait;

pub struct KeyExchangeLabel;

impl KeyExchangeLabel {
    pub const X25519: &str = "X25519";
    pub const RSA_OAEP: &str = "RSA-OAEP";
}

impl ConstantTrait for KeyExchangeLabel {
    fn kind(&self) -> &'static str {
        "KeyExchangeLabel"
    }
}

impl AlgorithmConstantTrait for KeyExchangeLabel {
    fn algo_kind(&self) -> &'static str {
        "crypto"
    }
}

impl CryptoConstantTrait for KeyExchangeLabel {
    fn crypto_kind(&self) -> &'static str {
        "key_exchange"
    }
}

impl KeyExchangeConstantTrait for KeyExchangeLabel {
    fn key_exchange_kind(&self) -> &'static str {
        "label"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_key_exchange_labels() {
        assert_eq!(KeyExchangeLabel::X25519, "X25519");
        assert_eq!(KeyExchangeLabel::RSA_OAEP, "RSA-OAEP");
    }
}
