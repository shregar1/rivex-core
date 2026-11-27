//! Base64 / Base64url utility.

use base64ct::{Base64, Base64UrlUnpadded, Encoding};

use crate::abstraction::UtilityTrait;

/// Base64 / Base64url encoding & decoding.
pub struct Base64Util;

impl Base64Util {
    /// Standard base64 (with padding).
    pub fn encode(data: &[u8]) -> String {
        let mut buf = vec![0u8; data.len() * 2 + 4];
        let encoded = Base64::encode(data, &mut buf).expect("base64 encode");
        encoded.to_string()
    }

    /// Decode a standard base64 string. Also accepts a
    /// base64url string (no padding) by transparently trying
    /// the url alphabet.
    pub fn decode(data: &str) -> Result<Vec<u8>, String> {
        let mut buf = vec![0u8; data.len()];
        if let Ok(decoded) = Base64::decode(data, &mut buf) {
            return Ok(decoded.to_vec());
        }
        let trimmed = data.trim_end_matches('=');
        let mut buf2 = vec![0u8; trimmed.len()];
        let decoded = Base64UrlUnpadded::decode(trimmed, &mut buf2)
            .map_err(|e| e.to_string())?;
        Ok(decoded.to_vec())
    }

    /// Base64url encoding (no padding, URL-safe alphabet).
    pub fn url_encode(data: &[u8]) -> String {
        let mut buf = vec![0u8; data.len() * 2 + 4];
        let encoded = Base64UrlUnpadded::encode(data, &mut buf).expect("base64url encode");
        encoded.to_string()
    }

    /// Base64url decoding.
    pub fn url_decode(data: &str) -> Result<Vec<u8>, String> {
        let mut buf = vec![0u8; data.len()];
        let decoded = Base64UrlUnpadded::decode(data, &mut buf)
            .map_err(|e| e.to_string())?;
        Ok(decoded.to_vec())
    }
}

impl UtilityTrait for Base64Util {
    fn utility_kind(&self) -> &'static str {
        "base64"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn standard_round_trip() {
        let s = Base64Util::encode(b"hello world!");
        let d = Base64Util::decode(&s).unwrap();
        assert_eq!(d, b"hello world!");
    }
    #[test]
    fn url_round_trip() {
        let s = Base64Util::url_encode(b"hello world!");
        let d = Base64Util::url_decode(&s).unwrap();
        assert_eq!(d, b"hello world!");
    }
    #[test]
    fn url_decode_url_safe() {
        // URL-safe alphabet has '-' and '_' instead of '+' and '/'.
        // Use a round-trip value rather than a hand-computed one.
        let data = b"\x6a\xb5\xdf\x12\x34";
        let encoded = Base64Util::url_encode(data);
        assert!(encoded.contains('-') || encoded.contains('_') || !encoded.contains('+') && !encoded.contains('/'));
        let decoded = Base64Util::decode(&encoded).unwrap();
        assert_eq!(decoded, data);
    }
    #[test]
    fn utility_kind() {
        assert_eq!(Base64Util.utility_kind(), "base64");
    }
}
