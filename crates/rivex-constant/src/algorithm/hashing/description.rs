use crate::abstraction::ConstantTrait;

use super::super::abstraction::AlgorithmConstantTrait;
use super::abstraction::HashingConstantTrait;

pub struct HashingDescription;

impl HashingDescription {
    pub const MD5: &str =
        "MD5 — 128-bit cryptographic hash by Ron Rivest, now broken for collision resistance but still widely used for non-security checksums.";
    pub const SHA1: &str =
        "SHA-1 — 160-bit hash by NIST, deprecated for cryptographic use after practical collision attacks were demonstrated.";
    pub const SHA224: &str =
        "SHA-224 — 224-bit truncation of SHA-256, useful when a shorter digest is desired at higher security margins than SHA-1.";
    pub const SHA256: &str =
        "SHA-256 — 256-bit member of the SHA-2 family, the de facto standard for general-purpose cryptographic hashing.";
    pub const SHA384: &str =
        "SHA-384 — 384-bit SHA-2 variant, often used with AES-256 for matching security strength.";
    pub const SHA512: &str =
        "SHA-512 — 512-bit SHA-2 variant offering the largest digest in the family.";
    pub const SHA3_224: &str =
        "SHA3-224 — 224-bit Keccak-based hash from NIST's SHA-3 standard, structurally different from SHA-2.";
    pub const SHA3_256: &str =
        "SHA3-256 — 256-bit SHA-3 variant, drop-in alternative to SHA-256.";
    pub const SHA3_384: &str =
        "SHA3-384 — 384-bit SHA-3 variant.";
    pub const SHA3_512: &str =
        "SHA3-512 — 512-bit SHA-3 variant.";
    pub const BLAKE2B: &str =
        "BLAKE2b — fast cryptographic hash optimized for 64-bit platforms, faster than MD5 yet secure.";
    pub const BLAKE2S: &str =
        "BLAKE2s — fast cryptographic hash optimized for 8- to 32-bit platforms.";
    pub const BLAKE3: &str =
        "BLAKE3 — fastest general-purpose cryptographic hash, parallelizable and based on BLAKE2.";
    pub const CRC32: &str =
        "CRC-32 — non-cryptographic checksum used to detect accidental corruption in files and network packets.";
    pub const XXHASH32: &str =
        "xxHash32 — extremely fast non-cryptographic 32-bit hash, useful for in-memory hash tables.";
    pub const XXHASH64: &str =
        "xxHash64 — extremely fast non-cryptographic 64-bit hash.";
    pub const XXHASH3: &str =
        "xxHash3 — modern non-cryptographic hash with stronger avalanche and parallel variants.";
    pub const ARGON2: &str =
        "Argon2 — modern memory-hard password-hashing function, winner of the Password Hashing Competition.";
    pub const BCRYPT: &str =
        "bcrypt — adaptive password-hashing function based on Blowfish, with a configurable cost factor.";
    pub const SCRYPT: &str =
        "scrypt — memory-hard password-hashing function designed to be expensive on custom hardware.";
    pub const PBKDF2: &str =
        "PBKDF2 — Password-Based Key Derivation Function 2, applies a pseudorandom function many times to a password and salt.";
    pub const FNV1A_32: &str =
        "FNV-1a 32 — 32-bit non-cryptographic Fowler-Noll-Vo hash function version 1a.";
    pub const FNV1A_64: &str =
        "FNV-1a 64 — 64-bit non-cryptographic Fowler-Noll-Vo hash function version 1a.";
}

impl ConstantTrait for HashingDescription {
    fn kind(&self) -> &'static str {
        "HashingDescription"
    }
}

impl AlgorithmConstantTrait for HashingDescription {
    fn algo_kind(&self) -> &'static str {
        "hashing"
    }
}

impl HashingConstantTrait for HashingDescription {
    fn hashing_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_descriptions_non_empty() {
        assert!(!HashingDescription::MD5.is_empty());
        assert!(!HashingDescription::SHA256.is_empty());
        assert!(!HashingDescription::BLAKE3.is_empty());
    }
}
