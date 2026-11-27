//! Authorization-header parsing utility.

use crate::abstraction::UtilityTrait;
use crate::base64::Base64Util;

/// Parsed HTTP Basic credentials.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BasicCredentials {
    pub username: String,
    pub password: String,
}

/// Authorization-header parsing utility (Bearer + Basic).
pub struct AuthHeader;

impl AuthHeader {
    /// Parse an `Authorization: Bearer <token>` header value.
    /// Returns the trimmed token on success.
    pub fn parse_bearer(authorization: &str) -> Option<String> {
        let trimmed = authorization.trim();
        let (scheme, rest) = trimmed.split_once(' ')?;
        if !scheme.eq_ignore_ascii_case("bearer") || rest.is_empty() {
            return None;
        }
        Some(rest.trim().to_string())
    }

    /// Parse an `Authorization: Basic <base64(user:pass)>` header
    /// value. Returns the username and password on success.
    pub fn parse_basic(authorization: &str) -> Option<BasicCredentials> {
        let trimmed = authorization.trim();
        let (scheme, encoded) = trimmed.split_once(' ')?;
        if !scheme.eq_ignore_ascii_case("basic") || encoded.is_empty() {
            return None;
        }
        let decoded_bytes = Base64Util::decode(encoded.trim()).ok()?;
        let decoded = String::from_utf8(decoded_bytes).ok()?;
        let (username, password) = match decoded.find(':') {
            Some(pos) => (decoded[..pos].to_string(), decoded[pos + 1..].to_string()),
            None => (decoded, String::new()),
        };
        Some(BasicCredentials { username, password })
    }
}

impl UtilityTrait for AuthHeader {
    fn utility_kind(&self) -> &'static str {
        "auth_header"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bearer_ok() {
        assert_eq!(AuthHeader::parse_bearer("Bearer abc123"), Some("abc123".into()));
        assert_eq!(AuthHeader::parse_bearer("bearer xyz"), Some("xyz".into()));
    }
    #[test]
    fn bearer_reject() {
        assert_eq!(AuthHeader::parse_bearer("Basic abc"), None);
        assert_eq!(AuthHeader::parse_bearer("Bearer "), None);
    }
    #[test]
    fn basic_ok() {
        let c = AuthHeader::parse_basic("Basic dXNlcjpwYXNz").unwrap();
        assert_eq!(c.username, "user");
        assert_eq!(c.password, "pass");
    }
    #[test]
    fn basic_no_password() {
        let c = AuthHeader::parse_basic("Basic dXNlcg==").unwrap();
        assert_eq!(c.username, "user");
        assert_eq!(c.password, "");
    }
    #[test]
    fn basic_invalid() {
        assert!(AuthHeader::parse_basic("Bearer token").is_none());
        assert!(AuthHeader::parse_basic("Basic !!!").is_none());
    }
    #[test]
    fn utility_kind() {
        assert_eq!(AuthHeader.utility_kind(), "auth_header");
    }
}
