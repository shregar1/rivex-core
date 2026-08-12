use crate::abstraction::ConstantTrait;

use super::super::abstraction::AlgorithmConstantTrait;
use super::abstraction::CryptoConstantTrait;

pub struct CryptoCode;

impl CryptoCode {
    pub const AES_128_CBC: u8 = 0;
    pub const AES_128_GCM: u8 = 1;
    pub const AES_256_CBC: u8 = 2;
    pub const AES_256_GCM: u8 = 3;
    pub const CHACHA20_POLY1305: u8 = 4;
    pub const RSA_2048: u8 = 5;
    pub const RSA_3072: u8 = 6;
    pub const RSA_4096: u8 = 7;
    pub const ECDSA_P256: u8 = 8;
    pub const ECDSA_P384: u8 = 9;
    pub const ED25519: u8 = 10;
    pub const X25519: u8 = 11;
    pub const RSA_OAEP: u8 = 12;
    pub const RSA_PSS: u8 = 13;
}

impl ConstantTrait for CryptoCode {
    fn kind(&self) -> &'static str {
        "CryptoCode"
    }
}

impl AlgorithmConstantTrait for CryptoCode {
    fn algo_kind(&self) -> &'static str {
        "crypto"
    }
}

impl CryptoConstantTrait for CryptoCode {
    fn crypto_kind(&self) -> &'static str {
        "code"
    }
}
