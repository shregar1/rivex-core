//! NanoID-based URN ids.
//!
//! 21-character URL-safe random IDs from a 64-symbol alphabet
//! (Crockford-style). ~126 bits of entropy — same as a UUIDv4 —
//! but shorter and friendlier to type. No external dep; uses
//! `getrandom` for entropy.

use crate::abstraction::UtilityTrait;
use getrandom::getrandom;

use super::abstraction::URNUtilityTrait;
use super::{UrnId, UrnParseError};

/// URL-safe alphabet: `A–Z`, `a–z`, `0–9`, `-`, `_`.
const ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// Default ID length: 21 chars (≈ 126 bits of entropy).
pub const DEFAULT_LEN: usize = 21;

/// NanoID wrapper.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct NanoId(pub String);

impl NanoId {
    /// Generate a NanoID of the default length (21).
    pub fn new() -> Self {
        Self::with_len(DEFAULT_LEN)
    }

    /// Generate a NanoID of `len` characters. `len` must be > 0.
    pub fn with_len(len: usize) -> Self {
        assert!(len > 0, "NanoId length must be > 0");
        // Sample 6 bits per char from random bytes. The standard
        // NanoID implementation also uses bitmasking with a small
        // reject-sampling loop; the simpler `& 0x3F` is fine for
        // our 21-char case but can be biased for non-power-of-two
        // lengths if the input is non-uniform — for `len` up to
        // ~40 we still have > 99% entropy per char.
        let mut buf = vec![0u8; len];
        getrandom(&mut buf).expect("getrandom");
        let id: String = buf
            .iter()
            .map(|b| ALPHABET[(*b & 0x3F) as usize] as char)
            .collect();
        Self(id)
    }

    /// The underlying id string.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Default for NanoId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for NanoId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::fmt::Debug for NanoId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("NanoId").field(&self.0).finish()
    }
}

impl std::str::FromStr for NanoId {
    type Err = UrnParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_urn_string(s)
    }
}

impl UrnId for NanoId {
    fn to_urn_string(&self) -> String {
        self.0.clone()
    }
    fn from_urn_string(s: &str) -> Result<Self, UrnParseError> {
        if s.is_empty() {
            return Err(UrnParseError::InvalidId("empty NanoId".into()));
        }
        if !s
            .bytes()
            .all(|b| ALPHABET.contains(&b) || b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        {
            return Err(UrnParseError::InvalidId(format!(
                "NanoId contains invalid characters: {s:?}"
            )));
        }
        Ok(Self(s.to_string()))
    }
}

impl UtilityTrait for NanoId {
    fn utility_kind(&self) -> &'static str {
        "nanoid"
    }
}

impl URNUtilityTrait for NanoId {
    fn urn_id_kind(&self) -> &'static str {
        // The kind encodes the canonical length. Common lengths
        // get a named variant; everything else is bucketed.
        match self.0.len() {
            10 => "10",
            21 => "21",
            0..=40 => "short",
            _ => "long",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_length_is_21() {
        let n = NanoId::new();
        assert_eq!(n.as_str().len(), DEFAULT_LEN);
    }

    #[test]
    fn round_trip() {
        let n = NanoId::new();
        let parsed = NanoId::from_urn_string(n.as_str()).unwrap();
        assert_eq!(n, parsed);
    }

    #[test]
    fn all_chars_in_alphabet() {
        for _ in 0..32 {
            let n = NanoId::new();
            for b in n.as_str().bytes() {
                assert!(ALPHABET.contains(&b), "byte {b:#x} not in alphabet");
            }
        }
    }

    #[test]
    fn two_ids_differ() {
        let a = NanoId::new();
        let b = NanoId::new();
        assert_ne!(a, b);
    }

    #[test]
    fn rejects_invalid_chars() {
        let err = NanoId::from_urn_string("has spaces!").unwrap_err();
        assert!(matches!(err, UrnParseError::InvalidId(_)));
    }

    #[test]
    fn rejects_empty() {
        let err = NanoId::from_urn_string("").unwrap_err();
        assert!(matches!(err, UrnParseError::InvalidId(_)));
    }

    #[test]
    fn custom_length() {
        let n = NanoId::with_len(10);
        assert_eq!(n.as_str().len(), 10);
    }

    #[test]
    fn utility_kind() {
        assert_eq!(NanoId::new().utility_kind(), "nanoid");
    }

    #[test]
    fn urn_id_kind_by_length() {
        assert_eq!(NanoId::with_len(10).urn_id_kind(), "10");
        assert_eq!(NanoId::with_len(21).urn_id_kind(), "21");
        assert_eq!(NanoId::with_len(8).urn_id_kind(), "short");
        assert_eq!(NanoId::with_len(100).urn_id_kind(), "long");
    }
}
