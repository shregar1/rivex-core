use crate::abstraction::ConstantTrait;

use crate::protocol::http::abstraction::HTTPConstantTrait;

use super::abstraction::HTTPExceptionConstantTrait;
use crate::exception::abstraction::ExceptionConstantTrait;

pub struct HTTPExceptionDescription;

impl HTTPExceptionDescription {
    pub const INTERNAL: &str =
        "A generic exception raised by the server when an unexpected condition prevents it from fulfilling the request.";
    pub const INVALID_REQUEST: &str =
        "The server cannot or will not process the request due to a client-side formatting problem.";
    pub const VALIDATION: &str =
        "The request payload failed semantic or structural validation rules.";
    pub const UNAUTHORIZED: &str =
        "Authentication credentials are missing or invalid; the request cannot be processed until valid credentials are supplied.";
    pub const FORBIDDEN: &str =
        "The server understood the request but refuses to authorize it; the client should not retry.";
    pub const NOT_FOUND: &str =
        "The origin server did not find a current representation for the targeted resource.";
    pub const METHOD_NOT_ALLOWED: &str =
        "The method received in the request line is known by the origin server but not supported by the targeted resource.";
    pub const CONFLICT: &str =
        "The request could not be completed due to a conflict with the current state of the target resource.";
    pub const GONE: &str =
        "Access to the target resource is no longer available at the origin server and will not be available again.";
    pub const PAYLOAD_TOO_LARGE: &str =
        "The request entity is larger than limits defined by the server.";
    pub const UNSUPPORTED_MEDIA_TYPE: &str =
        "The request entity has a media type that the origin server does not support.";
    pub const RATE_LIMITED: &str =
        "The user has sent too many requests in a given amount of time and is being throttled.";
    pub const TIMEOUT: &str =
        "The client did not produce a request within the time the server was prepared to wait.";
    pub const SERVICE_UNAVAILABLE: &str =
        "The server is currently unable to handle the request due to a temporary overload or scheduled maintenance.";
    pub const GATEWAY_TIMEOUT: &str =
        "The server, while acting as a gateway or proxy, did not receive a timely response from an upstream server.";
    pub const NOT_IMPLEMENTED: &str =
        "The server does not support the functionality required to fulfill the request.";
    pub const BAD_GATEWAY: &str =
        "The server, while acting as a gateway or proxy, received an invalid response from an upstream server.";
    pub const HTTP_VERSION: &str =
        "The server does not support, or refuses to support, the HTTP protocol version used in the request.";
    pub const PROTOCOL: &str =
        "A generic protocol exception indicating a failure in the protocol exchange.";
}

impl ConstantTrait for HTTPExceptionDescription {
    fn kind(&self) -> &'static str {
        "HTTPExceptionDescription"
    }
}

impl HTTPConstantTrait for HTTPExceptionDescription {
    fn http_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for HTTPExceptionDescription {
    fn exception_kind(&self) -> &'static str {
        "http"
    }
}

impl HTTPExceptionConstantTrait for HTTPExceptionDescription {
    fn http_exception_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_http_descriptions() {
        assert!(!HTTPExceptionDescription::INTERNAL.is_empty());
        assert!(!HTTPExceptionDescription::NOT_FOUND.is_empty());
        assert!(!HTTPExceptionDescription::RATE_LIMITED.is_empty());
    }
}
