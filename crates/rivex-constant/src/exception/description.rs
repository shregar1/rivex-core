use crate::abstraction::ConstantTrait;

use crate::http::abstraction::HTTPConstantTrait;

use super::abstraction::ExceptionConstantTrait;

pub struct ExceptionDescription;

impl ExceptionDescription {
    // HTTP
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

    // Database
    pub const DB_CONNECTION: &str =
        "The database driver could not establish a connection to the database server.";
    pub const DB_QUERY: &str =
        "The database server reported an error while executing a query.";
    pub const DB_TIMEOUT: &str =
        "A database operation did not complete within the configured timeout.";
    pub const DB_INTEGRITY: &str =
        "An INSERT, UPDATE, or DELETE violated an integrity constraint such as a foreign key.";
    pub const DB_DUPLICATE: &str =
        "An INSERT or UPDATE attempted to create a row that duplicates an existing unique key.";

    // Miscellaneous
    pub const ROUTING: &str =
        "The URL could not be matched to a registered handler or failed internal route resolution.";
    pub const PARSE: &str =
        "A parser failed to transform the input into the expected structured form.";
    pub const SERIALIZATION: &str =
        "A value could not be converted to its serialized representation.";
    pub const DESERIALIZATION: &str =
        "A serialized payload could not be converted back to its in-memory representation.";
    pub const CONFIG: &str =
        "A configuration value is missing, malformed, or otherwise invalid.";
    pub const IO: &str =
        "A low-level I/O operation (file, socket, pipe) failed.";
    pub const CRYPTO: &str =
        "A cryptographic primitive (hash, signature, cipher) failed or returned an invalid result.";

    // Header
    pub const HEADER_CODE: &str =
        "Header that carries the machine-readable exception code (typically a short, snake-cased identifier).";
    pub const HEADER_REQUEST_ID: &str =
        "Header that carries the per-request correlation ID, used to trace the exception across services.";
}

impl ConstantTrait for ExceptionDescription {
    fn kind(&self) -> &'static str {
        "ExceptionDescription"
    }
}

impl HTTPConstantTrait for ExceptionDescription {
    fn http_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for ExceptionDescription {
    fn exception_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_http_descriptions() {
        assert!(!ExceptionDescription::INTERNAL.is_empty());
        assert!(!ExceptionDescription::NOT_FOUND.is_empty());
        assert!(!ExceptionDescription::RATE_LIMITED.is_empty());
    }

    #[test]
    fn test_db_descriptions() {
        assert!(!ExceptionDescription::DB_CONNECTION.is_empty());
        assert!(!ExceptionDescription::DB_INTEGRITY.is_empty());
    }

    #[test]
    fn test_misc_descriptions() {
        assert!(!ExceptionDescription::ROUTING.is_empty());
        assert!(!ExceptionDescription::CRYPTO.is_empty());
    }

    #[test]
    fn test_header_descriptions() {
        assert!(!ExceptionDescription::HEADER_CODE.is_empty());
        assert!(!ExceptionDescription::HEADER_REQUEST_ID.is_empty());
    }
}
