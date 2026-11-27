use crate::abstraction::ConstantTrait;

use super::super::abstraction::HTTPConstantTrait;
use super::abstraction::ResponseConstantTrait;

pub struct ResponseHeader;

impl ResponseHeader {
    pub const LOCATION: &str = "location";
    pub const SET_COOKIE: &str = "set-cookie";
    pub const VARY: &str = "vary";
    pub const WARNING: &str = "warning";
    pub const ALLOW: &str = "allow";
    pub const CACHE_CONTROL: &str = "cache-control";
    pub const DATE: &str = "date";
    pub const ETAG: &str = "etag";
    pub const LAST_MODIFIED: &str = "last-modified";
    pub const SERVER: &str = "server";
    pub const UPGRADE: &str = "upgrade";
    pub const SEC_WEBSOCKET_KEY: &str = "sec-websocket-key";
    pub const SEC_WEBSOCKET_VERSION: &str = "sec-websocket-version";
    pub const SEC_WEBSOCKET_ACCEPT: &str = "sec-websocket-accept";
    pub const STRICT_TRANSPORT_SECURITY: &str = "strict-transport-security";
    pub const ACCESS_CONTROL_ALLOW_ORIGIN: &str = "access-control-allow-origin";
    pub const ACCESS_CONTROL_ALLOW_METHODS: &str = "access-control-allow-methods";
    pub const ACCESS_CONTROL_ALLOW_HEADERS: &str = "access-control-allow-headers";
    pub const ACCESS_CONTROL_ALLOW_CREDENTIALS: &str = "access-control-allow-credentials";
    pub const ACCESS_CONTROL_MAX_AGE: &str = "access-control-max-age";
    pub const ACCESS_CONTROL_EXPOSE_HEADERS: &str = "access-control-expose-headers";
    pub const RATE_LIMIT_LIMIT: &str = "x-ratelimit-limit";
    pub const RATE_LIMIT_REMAINING: &str = "x-ratelimit-remaining";
}

impl ConstantTrait for ResponseHeader {
    fn kind(&self) -> &'static str {
        "ResponseHeader"
    }
}

impl HTTPConstantTrait for ResponseHeader {
    fn http_kind(&self) -> &'static str {
        "header"
    }
}

impl ResponseConstantTrait for ResponseHeader {
    fn response_kind(&self) -> &'static str {
        "header"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_response_headers() {
        assert_eq!(ResponseHeader::LOCATION, "location");
        assert_eq!(ResponseHeader::SET_COOKIE, "set-cookie");
        assert_eq!(ResponseHeader::VARY, "vary");
        assert_eq!(ResponseHeader::WARNING, "warning");
        assert_eq!(ResponseHeader::CACHE_CONTROL, "cache-control");
    }

    #[test]
    fn test_cors_headers() {
        assert_eq!(
            ResponseHeader::ACCESS_CONTROL_ALLOW_ORIGIN,
            "access-control-allow-origin"
        );
        assert_eq!(ResponseHeader::RATE_LIMIT_LIMIT, "x-ratelimit-limit");
        assert_eq!(ResponseHeader::RATE_LIMIT_REMAINING, "x-ratelimit-remaining");
    }
}
