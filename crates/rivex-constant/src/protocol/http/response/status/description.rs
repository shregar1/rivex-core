//! Verbose, human-readable descriptions of HTTP response status codes.

use crate::abstraction::ConstantTrait;

use super::abstraction::StatusConstantTrait;
use super::super::super::abstraction::HTTPConstantTrait;
use super::super::abstraction::ResponseConstantTrait;

pub struct ResponseStatusDescription;

impl ResponseStatusDescription {
    // 1xx Informational
    pub const CONTINUE: &str =
        "The server has received the request headers and the client should proceed to send the request body.";
    pub const SWITCHING_PROTOCOLS: &str =
        "The requester has asked the server to switch protocols and the server has agreed to do so.";
    pub const PROCESSING: &str =
        "The server has received and is processing the request, but no response is available yet.";
    pub const EARLY_HINTS: &str =
        "The server is sending preliminary headers before the final response so the client can begin preloading resources.";

    // 2xx Success
    pub const OK: &str = "The request has succeeded.";
    pub const CREATED: &str = "The request has been fulfilled and resulted in a new resource being created.";
    pub const ACCEPTED: &str = "The request has been accepted for processing, but the processing has not been completed.";
    pub const NO_CONTENT: &str = "The server successfully processed the request and is not returning any content.";
    pub const PARTIAL_CONTENT: &str =
        "The server is delivering only part of the resource due to a Range header sent by the client.";

    // 3xx Redirection
    pub const MOVED_PERMANENTLY: &str =
        "The resource has been moved permanently to a new URI provided in the Location header.";
    pub const FOUND: &str = "The resource resides temporarily under a different URI.";
    pub const SEE_OTHER: &str =
        "The response to the request can be found under another URI using a GET method.";
    pub const NOT_MODIFIED: &str =
        "The resource has not been modified since the version specified by the request headers.";
    pub const TEMPORARY_REDIRECT: &str =
        "The request should be repeated with another URI, but future requests should still use the original URI.";
    pub const PERMANENT_REDIRECT: &str =
        "The request and all future requests should be repeated using another URI and must not be changed.";

    // 4xx Client Error
    pub const BAD_REQUEST: &str = "The server cannot or will not process the request due to a client error.";
    pub const UNAUTHORIZED: &str = "Authentication is required and has failed or has not yet been provided.";
    pub const FORBIDDEN: &str = "The server understood the request but refuses to authorize it.";
    pub const NOT_FOUND: &str = "The requested resource could not be found on the server.";
    pub const METHOD_NOT_ALLOWED: &str =
        "The request method is not supported for the requested resource.";
    pub const CONFLICT: &str =
        "The request could not be completed due to a conflict with the current state of the resource.";
    pub const GONE: &str = "The resource is no longer available and will not be available again.";
    pub const PAYLOAD_TOO_LARGE: &str = "The request entity is larger than limits defined by the server.";
    pub const URI_TOO_LONG: &str = "The URI provided was too long for the server to process.";
    pub const UNSUPPORTED_MEDIA_TYPE: &str =
        "The request entity has a media type that the server does not support.";
    pub const TOO_MANY_REQUESTS: &str = "The user has sent too many requests in a given amount of time.";
    pub const UNPROCESSABLE_ENTITY: &str =
        "The request was well-formed but contained semantic errors.";

    // 5xx Server Error
    pub const INTERNAL_SERVER_ERROR: &str =
        "The server encountered an unexpected condition that prevented it from fulfilling the request.";
    pub const NOT_IMPLEMENTED: &str =
        "The server does not support the functionality required to fulfill the request.";
    pub const BAD_GATEWAY: &str =
        "The server, while acting as a gateway or proxy, received an invalid response from the upstream server.";
    pub const SERVICE_UNAVAILABLE: &str =
        "The server is currently unable to handle the request due to a temporary overload or scheduled maintenance.";
    pub const GATEWAY_TIMEOUT: &str =
        "The server, while acting as a gateway or proxy, did not receive a timely response from the upstream.";
    pub const HTTP_VERSION_NOT_SUPPORTED: &str =
        "The server does not support the HTTP protocol version used in the request.";
}

impl ConstantTrait for ResponseStatusDescription {
    fn kind(&self) -> &'static str {
        "ResponseStatusDescription"
    }
}

impl HTTPConstantTrait for ResponseStatusDescription {
    fn http_kind(&self) -> &'static str {
        "status"
    }
}

impl ResponseConstantTrait for ResponseStatusDescription {
    fn response_kind(&self) -> &'static str {
        "status"
    }
}

impl StatusConstantTrait for ResponseStatusDescription {
    fn status_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_descriptions_non_empty() {
        assert!(!ResponseStatusDescription::OK.is_empty());
        assert!(!ResponseStatusDescription::NOT_FOUND.is_empty());
        assert!(!ResponseStatusDescription::INTERNAL_SERVER_ERROR.is_empty());
    }
}
