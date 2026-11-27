//! UUID-based URN ids.

use crate::abstraction::UtilityTrait;

use super::abstraction::URNUtilityTrait;
use super::{UrnId, UrnParseError};

/// UUID wrapper. The inner type is `uuid::Uuid`; the wrapper
/// exists to implement [`UrnId`] and [`UtilityTrait`].
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Uuid(pub ::uuid::Uuid);

impl Uuid {
    /// Generate a random (v4) UUID.
    pub fn v4() -> Self {
        Self(::uuid::Uuid::new_v4())
    }

    /// Generate a timestamp-ordered (v7) UUID. Useful when you
    /// need IDs to sort lexicographically by creation time
    /// (RFC 9562).
    pub fn v7() -> Self {
        Self(::uuid::Uuid::now_v7())
    }

    /// The all-zero UUID (`00000000-0000-0000-0000-000000000000`).
    pub fn nil() -> Self {
        Self(::uuid::Uuid::nil())
    }

    /// The maximum UUID (`ffffffff-ffff-ffff-ffff-ffffffffffff`).
    pub fn max() -> Self {
        Self(::uuid::Uuid::max())
    }

    /// Access the underlying [`::uuid::Uuid`].
    pub fn as_uuid(&self) -> ::uuid::Uuid {
        self.0
    }

    /// Wrap an existing [`::uuid::Uuid`].
    pub fn from_uuid(u: ::uuid::Uuid) -> Self {
        Self(u)
    }
}

impl std::fmt::Display for Uuid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0.hyphenated())
    }
}

impl std::fmt::Debug for Uuid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Uuid").field(&self.0.hyphenated().to_string()).finish()
    }
}

impl std::str::FromStr for Uuid {
    type Err = UrnParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_urn_string(s)
    }
}

impl UrnId for Uuid {
    fn to_urn_string(&self) -> String {
        self.0.hyphenated().to_string()
    }
    fn from_urn_string(s: &str) -> Result<Self, UrnParseError> {
        ::uuid::Uuid::parse_str(s)
            .map(Self)
            .map_err(|e| UrnParseError::InvalidId(e.to_string()))
    }
}

impl UtilityTrait for Uuid {
    fn utility_kind(&self) -> &'static str {
        "uuid"
    }
}

impl URNUtilityTrait for Uuid {
    fn urn_id_kind(&self) -> &'static str {
        match self.0.get_version() {
            Some(::uuid::Version::Nil) => "nil",
            Some(::uuid::Version::Mac) => "v1",
            Some(::uuid::Version::Dce) => "v2",
            Some(::uuid::Version::Md5) => "v3",
            Some(::uuid::Version::Random) => "v4",
            Some(::uuid::Version::Sha1) => "v5",
            Some(::uuid::Version::SortMac) => "v6",
            Some(::uuid::Version::SortRand) => "v7",
            Some(::uuid::Version::Custom) => "custom",
            Some(_) | None => "max",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v4_round_trip() {
        let u = Uuid::v4();
        let s = u.to_urn_string();
        let parsed = Uuid::from_urn_string(&s).unwrap();
        assert_eq!(u, parsed);
    }

    #[test]
    fn v7_round_trip() {
        let u = Uuid::v7();
        let s = u.to_urn_string();
        let parsed = Uuid::from_urn_string(&s).unwrap();
        assert_eq!(u, parsed);
    }

    #[test]
    fn v7_orders_by_time() {
        let a = Uuid::v7();
        std::thread::sleep(std::time::Duration::from_millis(2));
        let b = Uuid::v7();
        assert!(
            a.to_urn_string() < b.to_urn_string(),
            "v7 IDs must sort lexicographically by creation time"
        );
    }

    #[test]
    fn rejects_garbage() {
        let err = Uuid::from_urn_string("not-a-uuid").unwrap_err();
        assert!(matches!(err, UrnParseError::InvalidId(_)));
    }

    #[test]
    fn utility_kind() {
        assert_eq!(Uuid::v4().utility_kind(), "uuid");
    }

    #[test]
    fn urn_id_kind_matches_version() {
        assert_eq!(Uuid::v4().urn_id_kind(), "v4");
        assert_eq!(Uuid::v7().urn_id_kind(), "v7");
        assert_eq!(Uuid::nil().urn_id_kind(), "nil");
        assert_eq!(Uuid::max().urn_id_kind(), "max");
    }
}
