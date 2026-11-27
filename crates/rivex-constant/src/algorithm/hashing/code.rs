use crate::abstraction::ConstantTrait;

use super::super::abstraction::AlgorithmConstantTrait;
use super::abstraction::HashingConstantTrait;

pub struct HashingCode;

impl HashingCode {
    pub const MD5: u8 = 0;
    pub const SHA1: u8 = 1;
    pub const SHA224: u8 = 2;
    pub const SHA256: u8 = 3;
    pub const SHA384: u8 = 4;
    pub const SHA512: u8 = 5;
    pub const SHA3_224: u8 = 6;
    pub const SHA3_256: u8 = 7;
    pub const SHA3_384: u8 = 8;
    pub const SHA3_512: u8 = 9;
    pub const BLAKE2B: u8 = 10;
    pub const BLAKE2S: u8 = 11;
    pub const BLAKE3: u8 = 12;
    pub const CRC32: u8 = 13;
    pub const XXHASH32: u8 = 14;
    pub const XXHASH64: u8 = 15;
    pub const XXHASH3: u8 = 16;
    pub const ARGON2: u8 = 17;
    pub const BCRYPT: u8 = 18;
    pub const SCRYPT: u8 = 19;
    pub const PBKDF2: u8 = 20;
    pub const FNV1A_32: u8 = 21;
    pub const FNV1A_64: u8 = 22;
}

impl ConstantTrait for HashingCode {
    fn kind(&self) -> &'static str {
        "HashingCode"
    }
}

impl AlgorithmConstantTrait for HashingCode {
    fn algo_kind(&self) -> &'static str {
        "hashing"
    }
}

impl HashingConstantTrait for HashingCode {
    fn hashing_kind(&self) -> &'static str {
        "code"
    }
}
