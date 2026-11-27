//! ULID-based URN ids.
//!
//! ULIDs are 26-character Crockford Base32 strings that sort
//! lexicographically by creation time. Pair with the
//! `ulid::Ulid` crate.

use crate::abstraction::UtilityTrait;
use getrandom::getrandom;

use super::abstraction::URNUtilityTrait;
use super::{UrnId, UrnParseError};

/// ULID wrapper. The inner type is `ulid::Ulid`; the wrapper
/// exists to implement [`UrnId`] and [`UtilityTrait`].
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Ulid(pub ::ulid::Ulid);

impl Ulid {
    /// Generate a fresh ULID with the current timestamp.
    pub fn new() -> Self {
        Self(::ulid::Ulid::new())
    }

    /// Generate a ULID for a specific timestamp (ms since
    /// epoch) and a fresh random suffix.
    pub fn from_timestamp_ms(ts: u64) -> Self {
        let mut bytes = [0u8; 16];
        getrandom::getrandom(&mut bytes).expect("getrandom");
        let random = u128::from_le_bytes(bytes);
        Self(::ulid::Ulid::from_parts(ts, random))
    }

    /// Milliseconds since UNIX epoch encoded in this ULID.
    pub fn timestamp_ms(&self) -> u64 {
        self.0.timestamp_ms()
    }

    /// The 80 bits of randomness encoded in this ULID.
    pub fn randomness(&self) -> u128 {
        self.0.random()
    }

    /// Access the underlying [`::ulid::Ulid`].
    pub fn as_ulid(&self) -> ::ulid::Ulid {
        self.0
    }

    /// Wrap an existing [`::ulid::Ulid`].
    pub fn from_ulid(u: ::ulid::Ulid) -> Self {
        Self(u)
    }
}

impl Default for Ulid {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for Ulid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::fmt::Debug for Ulid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Ulid").field(&self.0.to_string()).finish()
    }
}

impl std::str::FromStr for Ulid {
    type Err = UrnParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_urn_string(s)
    }
}

impl UrnId for Ulid {
    fn to_urn_string(&self) -> String {
        self.0.to_string()
    }
    fn from_urn_string(s: &str) -> Result<Self, UrnParseError> {
        ::ulid::Ulid::from_string(s)
            .map(Self)
            .map_err(|e| UrnParseError::InvalidId(e.to_string()))
    }
}

impl UtilityTrait for Ulid {
    fn utility_kind(&self) -> &'static str {
        "ulid"
    }
}

impl URNUtilityTrait for Ulid {
    fn urn_id_kind(&self) -> &'static str {
        "default"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let u = Ulid::new();
        let s = u.to_urn_string();
        assert_eq!(s.len(), 26);
        let parsed = Ulid::from_urn_string(&s).unwrap();
        assert_eq!(u, parsed);
    }

    #[test]
    fn orders_by_time() {
        let a = Ulid::new();
        std::thread::sleep(std::time::Duration::from_millis(2));
        let b = Ulid::new();
        assert!(a.to_string() < b.to_string());
    }

    #[test]
    fn from_timestamp() {
        let u = Ulid::from_timestamp_ms(1_700_000_000_000);
        assert_eq!(u.timestamp_ms(), 1_700_000_000_000);
    }

    #[test]
    fn rejects_garbage() {
        let err = Ulid::from_urn_string("not-a-ulid").unwrap_err();
        assert!(matches!(err, UrnParseError::InvalidId(_)));
    }

    #[test]
    fn utility_kind() {
        assert_eq!(Ulid::new().utility_kind(), "ulid");
    }

    #[test]
    fn urn_id_kind() {
        assert_eq!(Ulid::new().urn_id_kind(), "default");
    }
}
