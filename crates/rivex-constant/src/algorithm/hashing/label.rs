use crate::abstraction::ConstantTrait;

use super::super::abstraction::AlgorithmConstantTrait;
use super::abstraction::HashingConstantTrait;

pub struct HashingLabel;

impl HashingLabel {
    pub const MD5: &str = "MD5";
    pub const SHA1: &str = "SHA-1";
    pub const SHA224: &str = "SHA-224";
    pub const SHA256: &str = "SHA-256";
    pub const SHA384: &str = "SHA-384";
    pub const SHA512: &str = "SHA-512";
    pub const SHA3_224: &str = "SHA3-224";
    pub const SHA3_256: &str = "SHA3-256";
    pub const SHA3_384: &str = "SHA3-384";
    pub const SHA3_512: &str = "SHA3-512";
    pub const BLAKE2B: &str = "BLAKE2b";
    pub const BLAKE2S: &str = "BLAKE2s";
    pub const BLAKE3: &str = "BLAKE3";
    pub const CRC32: &str = "CRC-32";
    pub const XXHASH32: &str = "xxHash32";
    pub const XXHASH64: &str = "xxHash64";
    pub const XXHASH3: &str = "xxHash3";
    pub const ARGON2: &str = "Argon2";
    pub const BCRYPT: &str = "bcrypt";
    pub const SCRYPT: &str = "scrypt";
    pub const PBKDF2: &str = "PBKDF2";
    pub const FNV1A_32: &str = "FNV-1a 32";
    pub const FNV1A_64: &str = "FNV-1a 64";
}

impl ConstantTrait for HashingLabel {
    fn kind(&self) -> &'static str {
        "HashingLabel"
    }
}

impl AlgorithmConstantTrait for HashingLabel {
    fn algo_kind(&self) -> &'static str {
        "hashing"
    }
}

impl HashingConstantTrait for HashingLabel {
    fn hashing_kind(&self) -> &'static str {
        "label"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_labels() {
        assert_eq!(HashingLabel::MD5, "MD5");
        assert_eq!(HashingLabel::SHA256, "SHA-256");
        assert_eq!(HashingLabel::BLAKE3, "BLAKE3");
    }
}
