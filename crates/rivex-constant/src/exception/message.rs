use crate::abstraction::ConstantTrait;

use crate::http::abstraction::HTTPConstantTrait;

use super::abstraction::ExceptionConstantTrait;

pub struct ExceptionMessage;

impl ExceptionMessage {
    // HTTP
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

    // Database
    pub const DB_CONNECTION: &str = "Could not connect to the database.";
    pub const DB_QUERY: &str = "A database query failed.";
    pub const DB_TIMEOUT: &str = "The database operation timed out.";
    pub const DB_INTEGRITY: &str = "A database integrity constraint was violated.";
    pub const DB_DUPLICATE: &str = "A duplicate key was supplied.";

    // Miscellaneous
    pub const ROUTING: &str = "A routing exception occurred.";
    pub const PARSE: &str = "The input could not be parsed.";
    pub const SERIALIZATION: &str = "A value could not be serialized.";
    pub const DESERIALIZATION: &str = "A value could not be deserialized.";
    pub const CONFIG: &str = "The configuration is invalid.";
    pub const IO: &str = "An I/O exception occurred.";
    pub const CRYPTO: &str = "A cryptographic operation failed.";

    // Header
    pub const HEADER_CODE: &str = "The HTTP header that carries the machine-readable exception code.";
    pub const HEADER_REQUEST_ID: &str = "The HTTP header that carries the request ID for tracing.";
}

impl ConstantTrait for ExceptionMessage {
    fn kind(&self) -> &'static str {
        "ExceptionMessage"
    }
}

impl HTTPConstantTrait for ExceptionMessage {
    fn http_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for ExceptionMessage {
    fn exception_kind(&self) -> &'static str {
        "message"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_http_messages() {
        assert!(!ExceptionMessage::INTERNAL.is_empty());
        assert!(!ExceptionMessage::NOT_FOUND.is_empty());
        assert!(!ExceptionMessage::RATE_LIMITED.is_empty());
    }

    #[test]
    fn test_db_messages() {
        assert!(!ExceptionMessage::DB_CONNECTION.is_empty());
        assert!(!ExceptionMessage::DB_QUERY.is_empty());
    }

    #[test]
    fn test_misc_messages() {
        assert!(!ExceptionMessage::ROUTING.is_empty());
        assert!(!ExceptionMessage::CRYPTO.is_empty());
    }

    #[test]
    fn test_header_messages() {
        assert!(!ExceptionMessage::HEADER_CODE.is_empty());
        assert!(!ExceptionMessage::HEADER_REQUEST_ID.is_empty());
    }
}
