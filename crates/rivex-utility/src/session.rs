//! Session signing and CSRF token generation.

use crate::abstraction::UtilityTrait;
use crate::base64::Base64Util;
use crate::crypto::CryptoUtil;

/// Session / CSRF utility.
pub struct SessionUtil;

impl SessionUtil {
    /// Sign `data` with `secret`: `<base64(data)>.<hmac_sha256_hex(data, secret)>`.
    pub fn sign(data: &[u8], secret: &[u8]) -> String {
        let encoded = Base64Util::encode(data);
        let sig = CryptoUtil::hmac_sha256_hex(secret, data);
        format!("{}.{}", encoded, sig)
    }

    /// Verify a token produced by [`sign`]. Returns the raw
    /// data on success.
    pub fn verify(token: &str, secret: &[u8]) -> Option<Vec<u8>> {
        let dot = token.rfind('.')?;
        let encoded = &token[..dot];
        let sig = &token[dot + 1..];
        let data = Base64Util::decode(encoded).ok()?;
        let expected = CryptoUtil::hmac_sha256_hex(secret, &data);
        if CryptoUtil::constant_time_str_eq(sig, &expected) {
            Some(data)
        } else {
            None
        }
    }

    /// Generate a CSRF token (32 random bytes HMAC-SHA-256'd with `secret`).
    pub fn csrf_token(secret: &[u8]) -> String {
        let raw = CryptoUtil::random_bytes(32);
        CryptoUtil::hmac_sha256_hex(secret, &raw)
    }
}

impl UtilityTrait for SessionUtil {
    fn utility_kind(&self) -> &'static str {
        "session"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sign_verify() {
        let d = b"test data";
        let s = b"secret";
        let signed = SessionUtil::sign(d, s);
        assert_eq!(SessionUtil::verify(&signed, s).unwrap(), d);
    }
    #[test]
    fn verify_tampered() {
        let signed = SessionUtil::sign(b"test", b"secret");
        assert!(SessionUtil::verify(&signed, b"wrong-secret").is_none());
    }
    #[test]
    fn csrf_unique_and_64chars() {
        let s = b"secret";
        let t1 = SessionUtil::csrf_token(s);
        let t2 = SessionUtil::csrf_token(s);
        assert_ne!(t1, t2);
        assert_eq!(t1.len(), 64);
    }
    #[test]
    fn utility_kind() {
        assert_eq!(SessionUtil.utility_kind(), "session");
    }
}
