use crate::abstraction::ConstantTrait;

use crate::protocol::http::abstraction::HTTPConstantTrait;

use super::abstraction::HTTPExceptionConstantTrait;
use crate::exception::abstraction::ExceptionConstantTrait;

pub struct HTTPExceptionLabel;

impl HTTPExceptionLabel {
    pub const INTERNAL: &str = "Internal Server Error";
    pub const INVALID_REQUEST: &str = "Invalid Request";
    pub const VALIDATION: &str = "Validation Error";
    pub const UNAUTHORIZED: &str = "Unauthorized";
    pub const FORBIDDEN: &str = "Forbidden";
    pub const NOT_FOUND: &str = "Not Found";
    pub const METHOD_NOT_ALLOWED: &str = "Method Not Allowed";
    pub const CONFLICT: &str = "Conflict";
    pub const GONE: &str = "Gone";
    pub const PAYLOAD_TOO_LARGE: &str = "Payload Too Large";
    pub const UNSUPPORTED_MEDIA_TYPE: &str = "Unsupported Media Type";
    pub const RATE_LIMITED: &str = "Too Many Requests";
    pub const TIMEOUT: &str = "Request Timeout";
    pub const SERVICE_UNAVAILABLE: &str = "Service Unavailable";
    pub const GATEWAY_TIMEOUT: &str = "Gateway Timeout";
    pub const NOT_IMPLEMENTED: &str = "Not Implemented";
    pub const BAD_GATEWAY: &str = "Bad Gateway";
    pub const HTTP_VERSION: &str = "HTTP Version Not Supported";
    pub const PROTOCOL: &str = "Protocol Error";
}

impl ConstantTrait for HTTPExceptionLabel {
    fn kind(&self) -> &'static str {
        "HTTPExceptionLabel"
    }
}

impl HTTPConstantTrait for HTTPExceptionLabel {
    fn http_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for HTTPExceptionLabel {
    fn exception_kind(&self) -> &'static str {
        "http"
    }
}

impl HTTPExceptionConstantTrait for HTTPExceptionLabel {
    fn http_exception_kind(&self) -> &'static str {
        "label"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client_labels() {
        assert_eq!(HTTPExceptionLabel::NOT_FOUND, "Not Found");
        assert_eq!(HTTPExceptionLabel::RATE_LIMITED, "Too Many Requests");
    }

    #[test]
    fn test_server_labels() {
        assert_eq!(HTTPExceptionLabel::INTERNAL, "Internal Server Error");
        assert_eq!(HTTPExceptionLabel::SERVICE_UNAVAILABLE, "Service Unavailable");
    }
}
