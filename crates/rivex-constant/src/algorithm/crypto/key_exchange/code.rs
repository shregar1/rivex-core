use crate::abstraction::ConstantTrait;

use super::super::super::abstraction::AlgorithmConstantTrait;
use super::super::abstraction::CryptoConstantTrait;

use super::abstraction::KeyExchangeConstantTrait;

pub struct KeyExchangeCode;

impl KeyExchangeCode {
    pub const X25519: u8 = 0;
    pub const RSA_OAEP: u8 = 1;
}

impl ConstantTrait for KeyExchangeCode {
    fn kind(&self) -> &'static str {
        "KeyExchangeCode"
    }
}

impl AlgorithmConstantTrait for KeyExchangeCode {
    fn algo_kind(&self) -> &'static str {
        "crypto"
    }
}

impl CryptoConstantTrait for KeyExchangeCode {
    fn crypto_kind(&self) -> &'static str {
        "key_exchange"
    }
}

impl KeyExchangeConstantTrait for KeyExchangeCode {
    fn key_exchange_kind(&self) -> &'static str {
        "code"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_key_exchange_codes() {
        assert_eq!(KeyExchangeCode::X25519, 0);
        assert_eq!(KeyExchangeCode::RSA_OAEP, 1);
    }
}
