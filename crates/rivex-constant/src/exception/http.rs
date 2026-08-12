use crate::abstraction::ConstantTrait;

use crate::http::abstraction::HTTPConstantTrait;

use super::abstraction::ExceptionConstantTrait;

pub struct HTTPException;

impl HTTPException {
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

impl ConstantTrait for HTTPException {
    fn kind(&self) -> &'static str {
        "HTTPException"
    }
}

impl HTTPConstantTrait for HTTPException {
    fn http_kind(&self) -> &'static str {
        "error"
    }
}

impl ExceptionConstantTrait for HTTPException {
    fn exception_kind(&self) -> &'static str {
        "http"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client_errors() {
        assert_eq!(HTTPException::NOT_FOUND, "not_found");
        assert_eq!(HTTPException::BAD_GATEWAY, "bad_gateway");
        assert_eq!(HTTPException::RATE_LIMITED, "rate_limited");
    }

    #[test]
    fn test_server_errors() {
        assert_eq!(HTTPException::INTERNAL, "internal_error");
        assert_eq!(HTTPException::SERVICE_UNAVAILABLE, "service_unavailable");
    }
}
