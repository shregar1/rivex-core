use crate::abstraction::ConstantTrait;

use super::super::abstraction::HTTPConstantTrait;
use super::abstraction::RequestConstantTrait;

pub struct RequestHeader;

impl RequestHeader {
    pub const HOST: &str = "host";
    pub const USER_AGENT: &str = "user-agent";
    pub const AUTHORIZATION: &str = "authorization";
    pub const REFERER: &str = "referer";
    pub const ORIGIN: &str = "origin";
    pub const CONNECTION: &str = "connection";
    pub const X_FORWARDED_FOR: &str = "x-forwarded-for";
    pub const X_FORWARDED_PROTO: &str = "x-forwarded-proto";
    pub const X_FORWARDED_HOST: &str = "x-forwarded-host";
    pub const X_REAL_IP: &str = "x-real-ip";
    pub const X_REQUEST_ID: &str = "x-request-id";
    pub const X_CORRELATION_ID: &str = "x-correlation-id";
    pub const X_REFERENCE_URN: &str = "x-reference-urn";
    pub const X_TENANT_ID: &str = "x-tenant-id";
    pub const X_SUBJECT_ID: &str = "x-subject-id";
    pub const X_API_KEY: &str = "x-api-key";
    pub const CONTENT_TYPE: &str = "content-type";
    pub const ACCEPT: &str = "accept";
    pub const ACCEPT_ENCODING: &str = "accept-encoding";
    pub const COOKIE: &str = "cookie";
    pub const ACCESS_CONTROL_REQUEST_METHOD: &str = "access-control-request-method";
    pub const ACCESS_CONTROL_REQUEST_HEADERS: &str = "access-control-request-headers";
}

impl ConstantTrait for RequestHeader {
    fn kind(&self) -> &'static str {
        "RequestHeader"
    }
}

impl HTTPConstantTrait for RequestHeader {
    fn http_kind(&self) -> &'static str {
        "header"
    }
}

impl RequestConstantTrait for RequestHeader {
    fn request_kind(&self) -> &'static str {
        "header"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_header_values() {
        assert_eq!(RequestHeader::HOST, "host");
        assert_eq!(RequestHeader::AUTHORIZATION, "authorization");
        assert_eq!(RequestHeader::X_REQUEST_ID, "x-request-id");
        assert_eq!(RequestHeader::X_TENANT_ID, "x-tenant-id");
        assert_eq!(RequestHeader::CONTENT_TYPE, "content-type");
        assert_eq!(RequestHeader::ACCEPT, "accept");
        assert_eq!(RequestHeader::ACCEPT_ENCODING, "accept-encoding");
        assert_eq!(RequestHeader::COOKIE, "cookie");
        assert_eq!(RequestHeader::X_REFERENCE_URN, "x-reference-urn");
    }
}
