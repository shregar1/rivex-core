use crate::abstraction::ConstantTrait;

use super::abstraction::HTTPConstantTrait;

pub struct AuthScheme;

impl AuthScheme {
    pub const BEARER: &str = "Bearer";
    pub const BASIC: &str = "Basic";
    pub const DIGEST: &str = "Digest";
    pub const OAUTH2: &str = "OAuth2";
    pub const API_KEY: &str = "APIKey";
    pub const NEGOTIATE: &str = "Negotiate";
    pub const MUTUAL: &str = "Mutual";
    pub const PRIVATE_TOKEN: &str = "PrivateToken";
}

impl ConstantTrait for AuthScheme {
    fn kind(&self) -> &'static str {
        "AuthScheme"
    }
}

impl HTTPConstantTrait for AuthScheme {
    fn http_kind(&self) -> &'static str {
        "auth"
    }
}

pub struct AuthHeader;

impl AuthHeader {
    pub const WWW_AUTHENTICATE: &str = "www-authenticate";
    pub const PROXY_AUTHENTICATE: &str = "proxy-authenticate";
    pub const AUTHENTICATION_INFO: &str = "authentication-info";
    pub const PROXY_AUTHENTICATION_INFO: &str = "proxy-authentication-info";
    pub const PROXY_AUTHORIZATION: &str = "proxy-authorization";
}

impl ConstantTrait for AuthHeader {
    fn kind(&self) -> &'static str {
        "AuthHeader"
    }
}

impl HTTPConstantTrait for AuthHeader {
    fn http_kind(&self) -> &'static str {
        "auth"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_auth_schemes() {
        assert_eq!(AuthScheme::BEARER, "Bearer");
        assert_eq!(AuthScheme::BASIC, "Basic");
        assert_eq!(AuthScheme::DIGEST, "Digest");
        assert_eq!(AuthScheme::OAUTH2, "OAuth2");
        assert_eq!(AuthScheme::API_KEY, "APIKey");
    }

    #[test]
    fn test_auth_headers() {
        assert_eq!(AuthHeader::WWW_AUTHENTICATE, "www-authenticate");
        assert_eq!(AuthHeader::PROXY_AUTHENTICATE, "proxy-authenticate");
        assert_eq!(AuthHeader::AUTHENTICATION_INFO, "authentication-info");
        assert_eq!(
            AuthHeader::PROXY_AUTHENTICATION_INFO,
            "proxy-authentication-info"
        );
        assert_eq!(AuthHeader::PROXY_AUTHORIZATION, "proxy-authorization");
    }
}
