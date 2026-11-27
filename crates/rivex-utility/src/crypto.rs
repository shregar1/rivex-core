//! Cryptographic utilities.
//!
//! High-level conveniences over the algorithm implementations
//! exposed by `algox`. Operations live as inherent
//! methods on `CryptoUtil`; the underlying `Algorithm` types are
//! re-exported so callers can use them directly when the
//! high-level facade is too coarse.

use crate::abstraction::UtilityTrait;

pub use algox::crypto::cipher::{
    CipherAlgorithmTrait, Aes128Cbc, Aes128Gcm, Aes256Cbc, Aes256Gcm, ChaCha20Poly1305, Fernet,
};
pub use algox::crypto::key_exchange::{KeyExchangeAlgorithmTrait, X25519};
pub use algox::crypto::signature::{
    SignatureAlgorithmTrait, EcdsaP256, EcdsaP384, Ed25519, Rsa2048, Rsa3072, Rsa4096, RsaOaep,
    RsaPss,
};

/// Cryptographic utility facade.
pub struct CryptoUtil;

impl CryptoUtil {
    /// SHA-256 of `data` (hex-encoded).
    pub fn sha256_hex(data: &[u8]) -> String {
        use sha2::{Digest, Sha256};
        let mut h = Sha256::new();
        h.update(data);
        let digest = h.finalize();
        let mut out = String::with_capacity(digest.len() * 2);
        for b in digest {
            out.push_str(&format!("{b:02x}"));
        }
        out
    }

    /// MD5 of `data` (hex-encoded).
    pub fn md5_hex(data: &[u8]) -> String {
        use md5::{Digest, Md5};
        let mut hasher = Md5::new();
        hasher.update(data);
        let digest = hasher.finalize();
        let mut out = String::with_capacity(digest.len() * 2);
        for b in digest {
            out.push_str(&format!("{b:02x}"));
        }
        out
    }

    /// HMAC-SHA-256 keyed tag (hex-encoded).
    pub fn hmac_sha256_hex(key: &[u8], data: &[u8]) -> String {
        use hmac::{Hmac, Mac};
        use sha2::Sha256;
        type HmacSha256 = Hmac<Sha256>;
        let mut mac = HmacSha256::new_from_slice(key).expect("hmac key");
        mac.update(data);
        let result = mac.finalize().into_bytes();
        let mut out = String::with_capacity(result.len() * 2);
        for b in result {
            out.push_str(&format!("{b:02x}"));
        }
        out
    }

    /// HMAC-SHA-256 raw digest (binary).
    pub fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; 32] {
        use hmac::{Hmac, Mac};
        use sha2::Sha256;
        type HmacSha256 = Hmac<Sha256>;
        let mut mac = HmacSha256::new_from_slice(key).expect("hmac key");
        mac.update(data);
        mac.finalize().into_bytes().into()
    }

    /// Verify a HMAC-SHA-256 tag in constant time.
    pub fn hmac_sha256_verify(key: &[u8], data: &[u8], tag: &[u8]) -> bool {
        use hmac::{Hmac, Mac};
        use sha2::Sha256;
        type HmacSha256 = Hmac<Sha256>;
        let mut mac = HmacSha256::new_from_slice(key).expect("hmac key");
        mac.update(data);
        mac.verify_slice(tag).is_ok()
    }

    /// Constant-time byte comparison (returns `true` if equal).
    pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
        if a.len() != b.len() {
            return false;
        }
        let mut diff = 0u8;
        for (x, y) in a.iter().zip(b.iter()) {
            diff |= x ^ y;
        }
        diff == 0
    }

    /// Constant-time string comparison.
    pub fn constant_time_str_eq(a: &str, b: &str) -> bool {
        if a.len() != b.len() {
            return false;
        }
        let mut result: u8 = 0;
        for (x, y) in a.bytes().zip(b.bytes()) {
            result |= x ^ y;
        }
        result == 0
    }

    /// Random bytes from the OS entropy source.
    pub fn random_bytes(len: usize) -> Vec<u8> {
        let mut buf = vec![0u8; len];
        getrandom::getrandom(&mut buf).expect("getrandom");
        buf
    }
}

impl UtilityTrait for CryptoUtil {
    fn utility_kind(&self) -> &'static str {
        "crypto"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_known_vector() {
        // sha256("abc")
        assert_eq!(
            CryptoUtil::sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn md5_known_vector() {
        // md5("abc")
        assert_eq!(
            CryptoUtil::md5_hex(b"abc"),
            "900150983cd24fb0d6963f7d28e17f72"
        );
    }

    #[test]
    fn hmac_sha256_known_vector() {
        // rfc4231 test case 1
        let key = [0x0b; 20];
        let data = b"Hi There";
        assert_eq!(
            CryptoUtil::hmac_sha256_hex(&key, data),
            "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"
        );
    }

    #[test]
    fn constant_time_eq_matches() {
        assert!(CryptoUtil::constant_time_eq(b"abc", b"abc"));
        assert!(!CryptoUtil::constant_time_eq(b"abc", b"abd"));
        assert!(!CryptoUtil::constant_time_eq(b"abc", b"abcd"));
    }

    #[test]
    fn constant_time_str_eq_matches() {
        assert!(CryptoUtil::constant_time_str_eq("abc", "abc"));
        assert!(!CryptoUtil::constant_time_str_eq("abc", "abd"));
        assert!(!CryptoUtil::constant_time_str_eq("abc", "ab"));
    }

    #[test]
    fn hmac_sha256_raw_round_trip() {
        let key = b"secret";
        let data = b"hello";
        let sig = CryptoUtil::hmac_sha256(key, data);
        assert_eq!(sig.len(), 32);
        assert!(CryptoUtil::hmac_sha256_verify(key, data, &sig));
        assert!(!CryptoUtil::hmac_sha256_verify(b"wrong", data, &sig));
    }

    #[test]
    fn random_bytes_length() {
        assert_eq!(CryptoUtil::random_bytes(32).len(), 32);
        assert_eq!(CryptoUtil::random_bytes(0).len(), 0);
    }

    #[test]
    fn utility_kind() {
        assert_eq!(CryptoUtil.utility_kind(), "crypto");
    }
}
