use crate::abstraction::ConstantTrait;

use super::super::abstraction::HTTPConstantTrait;

pub struct ResponseCookie;

impl ResponseCookie {

    pub const SET_COOKIE: &str = "set-cookie";

}

impl ConstantTrait for ResponseCookie {
    fn kind(&self) -> &'static str {
        "ResponseCookie"
    }
}

impl HTTPConstantTrait for ResponseCookie {
    fn http_kind(&self) -> &'static str {
        "cookie"
    }
}

pub struct CookieAttribute;

impl CookieAttribute {
    pub const PATH: &str = "Path";
    pub const DOMAIN: &str = "Domain";
    pub const MAX_AGE: &str = "Max-Age";
    pub const EXPIRES: &str = "Expires";
    pub const SECURE: &str = "Secure";
    pub const HTTP_ONLY: &str = "HTTPOnly";
    pub const SAME_SITE: &str = "SameSite";
    pub const PARTITIONED: &str = "Partitioned";
    pub const PRIORITY: &str = "Priority";
}

impl ConstantTrait for CookieAttribute {
    fn kind(&self) -> &'static str {
        "CookieAttribute"
    }
}

impl HTTPConstantTrait for CookieAttribute {
    fn http_kind(&self) -> &'static str {
        "cookie"
    }
}

pub struct SameSite;

impl SameSite {
    pub const LAX: &str = "Lax";
    pub const STRICT: &str = "Strict";
    pub const NONE: &str = "None";
}

impl ConstantTrait for SameSite {
    fn kind(&self) -> &'static str {
        "SameSite"
    }
}

impl HTTPConstantTrait for SameSite {
    fn http_kind(&self) -> &'static str {
        "cookie"
    }
}

pub struct CookieDefault;

impl CookieDefault {
    pub const DEFAULT_MAX_AGE_SECS: u64 = 86_400;
    pub const SESSION_MAX_AGE_SECS: u64 = 0;
    pub const DEFAULT_PATH: &str = "/";
}

impl ConstantTrait for CookieDefault {
    fn kind(&self) -> &'static str {
        "CookieDefault"
    }
}

impl HTTPConstantTrait for CookieDefault {
    fn http_kind(&self) -> &'static str {
        "cookie"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cookie() {
        assert_eq!(ResponseCookie::SET_COOKIE, "set-cookie");
    }

    #[test]
    fn test_cookie_attributes() {
        assert_eq!(CookieAttribute::SECURE, "Secure");
        assert_eq!(CookieAttribute::HTTP_ONLY, "HTTPOnly");
        assert_eq!(CookieAttribute::SAME_SITE, "SameSite");
        assert_eq!(CookieAttribute::MAX_AGE, "Max-Age");
    }

    #[test]
    fn test_same_site_values() {
        assert_eq!(SameSite::LAX, "Lax");
        assert_eq!(SameSite::STRICT, "Strict");
        assert_eq!(SameSite::NONE, "None");
    }

    #[test]
    fn test_cookie_defaults() {
        assert_eq!(CookieDefault::DEFAULT_MAX_AGE_SECS, 86_400);
        assert_eq!(CookieDefault::DEFAULT_PATH, "/");
    }
}