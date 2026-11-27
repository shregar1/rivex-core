use crate::abstraction::ConstantTrait;

use super::abstraction::HTTPConstantTrait;
use super::request::header::RequestHeader;
use super::response::header::ResponseHeader;

pub struct CORSHeader;

impl CORSHeader {
    pub const ALLOW_ORIGIN: &str = ResponseHeader::ACCESS_CONTROL_ALLOW_ORIGIN;
    pub const ALLOW_METHODS: &str = ResponseHeader::ACCESS_CONTROL_ALLOW_METHODS;
    pub const ALLOW_HEADERS: &str = ResponseHeader::ACCESS_CONTROL_ALLOW_HEADERS;
    pub const ALLOW_CREDENTIALS: &str = ResponseHeader::ACCESS_CONTROL_ALLOW_CREDENTIALS;
    pub const MAX_AGE: &str = ResponseHeader::ACCESS_CONTROL_MAX_AGE;
    pub const EXPOSE_HEADERS: &str = ResponseHeader::ACCESS_CONTROL_EXPOSE_HEADERS;
    pub const REQUEST_METHOD: &str = RequestHeader::ACCESS_CONTROL_REQUEST_METHOD;
    pub const REQUEST_HEADERS: &str = RequestHeader::ACCESS_CONTROL_REQUEST_HEADERS;

    pub const WILDCARD: &str = "*";
    pub const CREDENTIALS_TRUE: &str = "true";
    pub const DEFAULT_MAX_AGE_SECS: u32 = 600;
}

impl ConstantTrait for CORSHeader {
    fn kind(&self) -> &'static str {
        "CORSHeader"
    }
}

impl HTTPConstantTrait for CORSHeader {
    fn http_kind(&self) -> &'static str {
        "cors"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cors_headers() {
        assert_eq!(CORSHeader::ALLOW_ORIGIN, "access-control-allow-origin");
        assert_eq!(CORSHeader::ALLOW_METHODS, "access-control-allow-methods");
        assert_eq!(CORSHeader::ALLOW_HEADERS, "access-control-allow-headers");
        assert_eq!(
            CORSHeader::ALLOW_CREDENTIALS,
            "access-control-allow-credentials"
        );
        assert_eq!(CORSHeader::MAX_AGE, "access-control-max-age");
        assert_eq!(CORSHeader::REQUEST_METHOD, "access-control-request-method");
        assert_eq!(CORSHeader::REQUEST_HEADERS, "access-control-request-headers");
    }

    #[test]
    fn test_cors_values() {
        assert_eq!(CORSHeader::WILDCARD, "*");
        assert_eq!(CORSHeader::CREDENTIALS_TRUE, "true");
    }
}
