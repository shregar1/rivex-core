//! Uniform Resource Name (URN) types: UUID, ULID, NanoID, and a
//! generic `Urn<S>` wrapper that produces canonical
//! `urn:<scheme>:<id>` strings.

pub mod abstraction;
pub mod nanoid;
pub mod ulid;
pub mod uuid;

pub use abstraction::URNUtilityTrait;
pub use nanoid::NanoId;
pub use ulid::Ulid;
pub use uuid::Uuid;

use std::fmt;

/// Error returned when parsing a URN string fails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UrnParseError {
    /// The string did not start with the `urn:` scheme.
    BadScheme,
    /// The string did not contain a `:` separator between the
    /// scheme and the id.
    MissingId,
    /// The scheme segment was empty.
    EmptyScheme,
    /// The id segment could not be parsed as the expected type.
    InvalidId(String),
}

impl std::fmt::Display for UrnParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UrnParseError::BadScheme => f.write_str("expected `urn:` scheme"),
            UrnParseError::MissingId => f.write_str("missing `:id` segment"),
            UrnParseError::EmptyScheme => f.write_str("empty scheme segment"),
            UrnParseError::InvalidId(detail) => write!(f, "invalid id: {detail}"),
        }
    }
}

impl std::error::Error for UrnParseError {}

/// Trait for id types that can be embedded in a URN.
pub trait UrnId: Sized {
    /// Render the canonical string form of this id (no scheme
    /// prefix).
    fn to_urn_string(&self) -> String;

    /// Parse the canonical string form of this id.
    fn from_urn_string(s: &str) -> Result<Self, UrnParseError>;
}

/// Generic URN: `urn:<scheme>:<id>` where `<id>` is rendered by
/// the `UrnId` type.
pub struct Urn<S: UrnId> {
    scheme: String,
    id: S,
}

impl<S: UrnId> Urn<S> {
    /// Build a URN from a scheme and an id.
    pub fn new(scheme: impl Into<String>, id: S) -> Self {
        Self { scheme: scheme.into(), id }
    }

    /// The scheme segment (e.g. `user`, `order`, `tenant`).
    pub fn scheme(&self) -> &str {
        &self.scheme
    }

    /// The id payload.
    pub fn id(&self) -> &S {
        &self.id
    }

    /// Consume the URN and return the id.
    pub fn into_id(self) -> S {
        self.id
    }

    /// Parse a `urn:<scheme>:<id>` string into a URN of the
    /// expected id type.
    pub fn parse(s: &str) -> Result<Self, UrnParseError> {
        let rest = s.strip_prefix("urn:").ok_or(UrnParseError::BadScheme)?;
        let (scheme, id_str) = rest
            .split_once(':')
            .ok_or(UrnParseError::MissingId)?;
        if scheme.is_empty() {
            return Err(UrnParseError::EmptyScheme);
        }
        let id = S::from_urn_string(id_str)?;
        Ok(Self { scheme: scheme.to_string(), id })
    }
}

impl<S: UrnId> fmt::Display for Urn<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "urn:{}:{}", self.scheme, self.id.to_urn_string())
    }
}

impl<S: UrnId + Clone> Clone for Urn<S> {
    fn clone(&self) -> Self {
        Self { scheme: self.scheme.clone(), id: self.id.clone() }
    }
}

impl<S: UrnId + std::fmt::Debug> std::fmt::Debug for Urn<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Urn")
            .field("scheme", &self.scheme)
            .field("id", &self.id)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Simple ID type for testing: a string.
    #[derive(Debug, Clone, PartialEq, Eq)]
    struct StringId(String);
    impl UrnId for StringId {
        fn to_urn_string(&self) -> String { self.0.clone() }
        fn from_urn_string(s: &str) -> Result<Self, UrnParseError> {
            Ok(Self(s.to_string()))
        }
    }

    #[test]
    fn formats_and_parses_canonical() {
        let urn = Urn::new("user", StringId("abc".into()));
        assert_eq!(urn.to_string(), "urn:user:abc");
        let parsed: Urn<StringId> = Urn::parse("urn:user:abc").unwrap();
        assert_eq!(parsed.scheme(), "user");
        assert_eq!(parsed.id().0, "abc");
    }

    #[test]
    fn rejects_bad_scheme() {
        let err = Urn::<StringId>::parse("http:user:abc").unwrap_err();
        assert_eq!(err, UrnParseError::BadScheme);
    }

    #[test]
    fn rejects_missing_id() {
        let err = Urn::<StringId>::parse("urn:user").unwrap_err();
        assert_eq!(err, UrnParseError::MissingId);
    }
}
