use crate::abstraction::ConstantTrait;

use super::super::super::abstraction::AlgorithmConstantTrait;
use super::super::abstraction::CryptoConstantTrait;

use super::abstraction::CipherConstantTrait;

pub struct CipherCode;

impl CipherCode {
    pub const AES_128_CBC: u8 = 0;
    pub const AES_128_GCM: u8 = 1;
    pub const AES_256_CBC: u8 = 2;
    pub const AES_256_GCM: u8 = 3;
    pub const CHACHA20_POLY1305: u8 = 4;
    pub const FERNET: u8 = 5;
}

impl ConstantTrait for CipherCode {
    fn kind(&self) -> &'static str {
        "CipherCode"
    }
}

impl AlgorithmConstantTrait for CipherCode {
    fn algo_kind(&self) -> &'static str {
        "crypto"
    }
}

impl CryptoConstantTrait for CipherCode {
    fn crypto_kind(&self) -> &'static str {
        "cipher"
    }
}

impl CipherConstantTrait for CipherCode {
    fn cipher_kind(&self) -> &'static str {
        "code"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cipher_codes() {
        assert_eq!(CipherCode::AES_128_CBC, 0);
        assert_eq!(CipherCode::AES_256_GCM, 3);
        assert_eq!(CipherCode::FERNET, 5);
    }
}
