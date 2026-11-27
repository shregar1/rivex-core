use crate::abstraction::ConstantTrait;

use crate::protocol::http::abstraction::HTTPConstantTrait;

use super::abstraction::HTTPExceptionConstantTrait;
use crate::exception::abstraction::ExceptionConstantTrait;

pub struct HTTPExceptionCode;

impl HTTPExceptionCode {
    pub const INTERNAL: &str = "internal_error";
    pub const INVALID_REQUEST: &str = "invalid_request";
    pub const VALIDATION: &str = "validation_error";
    pub const UNAUTHORIZED: &str = "unauthorized";
    pub const FORBIDDEN: &str = "forbidden";
    pub const NOT_FOUND: &str = "not_found";
    pub const METHOD_NOT_ALLOWED: &str = "method_not_allowed";
    pub const CONFLICT: &str = "conflict";
    pub const GONE: &str = "gone";
    pub const PAYLOAD_TOO_LARGE: &str = "payload_too_large";
    pub const UNSUPPORTED_MEDIA_TYPE: &str = "unsupported_media_type";
    pub const RATE_LIMITED: &str = "rate_limited";
    pub const TIMEOUT: &str = "timeout";
    pub const SERVICE_UNAVAILABLE: &str = "service_unavailable";
    pub const GATEWAY_TIMEOUT: &str = "gateway_timeout";
    pub const NOT_IMPLEMENTED: &str = "not_implemented";
    pub const BAD_GATEWAY: &str = "bad_gateway";
    pub const HTTP_VERSION: &str = "http_version_not_supported";
    pub const PROTOCOL: &str = "protocol_error";
}

impl ConstantTrait for HTTPExceptionCode {
    fn kind(&self) -> &'static str {
        "HTTPExceptionCode"
    }
}

impl HTTPConstantTrait for HTTPExceptionCode {
    fn http_kind(&self) -> &'static str {
        "error"
    }
}

impl ExceptionConstantTrait for HTTPExceptionCode {
    fn exception_kind(&self) -> &'static str {
        "http"
    }
}

impl HTTPExceptionConstantTrait for HTTPExceptionCode {
    fn http_exception_kind(&self) -> &'static str {
        "code"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client_errors() {
        assert_eq!(HTTPExceptionCode::NOT_FOUND, "not_found");
        assert_eq!(HTTPExceptionCode::BAD_GATEWAY, "bad_gateway");
        assert_eq!(HTTPExceptionCode::RATE_LIMITED, "rate_limited");
    }

    #[test]
    fn test_server_errors() {
        assert_eq!(HTTPExceptionCode::INTERNAL, "internal_error");
        assert_eq!(HTTPExceptionCode::SERVICE_UNAVAILABLE, "service_unavailable");
    }
}
