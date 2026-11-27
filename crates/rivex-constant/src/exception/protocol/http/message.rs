use crate::abstraction::ConstantTrait;

use crate::protocol::http::abstraction::HTTPConstantTrait;

use super::abstraction::HTTPExceptionConstantTrait;
use crate::exception::abstraction::ExceptionConstantTrait;

pub struct HTTPExceptionMessage;

impl HTTPExceptionMessage {
    pub const INTERNAL: &str = "An internal server exception occurred.";
    pub const INVALID_REQUEST: &str = "The request is malformed or invalid.";
    pub const VALIDATION: &str = "The request failed validation checks.";
    pub const UNAUTHORIZED: &str = "Authentication is required.";
    pub const FORBIDDEN: &str = "Access to this resource is forbidden.";
    pub const NOT_FOUND: &str = "The requested resource was not found.";
    pub const METHOD_NOT_ALLOWED: &str = "The HTTP method is not allowed for this resource.";
    pub const CONFLICT: &str = "The request conflicts with the current state of the resource.";
    pub const GONE: &str = "The requested resource is no longer available.";
    pub const PAYLOAD_TOO_LARGE: &str = "The request body exceeds the maximum allowed size.";
    pub const UNSUPPORTED_MEDIA_TYPE: &str = "The request media type is not supported.";
    pub const RATE_LIMITED: &str = "Too many requests. Please try again later.";
    pub const TIMEOUT: &str = "The request timed out.";
    pub const SERVICE_UNAVAILABLE: &str = "The service is temporarily unavailable.";
    pub const GATEWAY_TIMEOUT: &str = "The upstream gateway timed out.";
    pub const NOT_IMPLEMENTED: &str = "This functionality is not implemented.";
    pub const BAD_GATEWAY: &str = "The upstream returned an invalid response.";
    pub const HTTP_VERSION: &str = "The HTTP protocol version is not supported.";
    pub const PROTOCOL: &str = "A protocol exception occurred.";
}

impl ConstantTrait for HTTPExceptionMessage {
    fn kind(&self) -> &'static str {
        "HTTPExceptionMessage"
    }
}

impl HTTPConstantTrait for HTTPExceptionMessage {
    fn http_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for HTTPExceptionMessage {
    fn exception_kind(&self) -> &'static str {
        "http"
    }
}

impl HTTPExceptionConstantTrait for HTTPExceptionMessage {
    fn http_exception_kind(&self) -> &'static str {
        "message"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_http_messages() {
        assert!(!HTTPExceptionMessage::INTERNAL.is_empty());
        assert!(!HTTPExceptionMessage::NOT_FOUND.is_empty());
        assert!(!HTTPExceptionMessage::RATE_LIMITED.is_empty());
    }
}
