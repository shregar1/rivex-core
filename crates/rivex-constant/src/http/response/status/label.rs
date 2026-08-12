use crate::abstraction::ConstantTrait;

use super::abstraction::StatusConstantTrait;
use super::super::super::abstraction::HTTPConstantTrait;
use super::super::abstraction::ResponseConstantTrait;

pub struct ResponseStatusLabel;

impl ResponseStatusLabel {
    pub const REASON_CONTINUE: &str = "Continue";
    pub const REASON_SWITCHING_PROTOCOLS: &str = "Switching Protocols";
    pub const REASON_OK: &str = "OK";
    pub const REASON_CREATED: &str = "Created";
    pub const REASON_ACCEPTED: &str = "Accepted";
    pub const REASON_NO_CONTENT: &str = "No Content";
    pub const REASON_MOVED_PERMANENTLY: &str = "Moved Permanently";
    pub const REASON_FOUND: &str = "Found";
    pub const REASON_SEE_OTHER: &str = "See Other";
    pub const REASON_NOT_MODIFIED: &str = "Not Modified";
    pub const REASON_TEMPORARY_REDIRECT: &str = "Temporary Redirect";
    pub const REASON_PERMANENT_REDIRECT: &str = "Permanent Redirect";
    pub const REASON_BAD_REQUEST: &str = "Bad Request";
    pub const REASON_UNAUTHORIZED: &str = "Unauthorized";
    pub const REASON_FORBIDDEN: &str = "Forbidden";
    pub const REASON_NOT_FOUND: &str = "Not Found";
    pub const REASON_METHOD_NOT_ALLOWED: &str = "Method Not Allowed";
    pub const REASON_CONFLICT: &str = "Conflict";
    pub const REASON_GONE: &str = "Gone";
    pub const REASON_LENGTH_REQUIRED: &str = "Length Required";
    pub const REASON_PRECONDITION_FAILED: &str = "Precondition Failed";
    pub const REASON_PAYLOAD_TOO_LARGE: &str = "Payload Too Large";
    pub const REASON_URI_TOO_LONG: &str = "URI Too Long";
    pub const REASON_UNSUPPORTED_MEDIA_TYPE: &str = "Unsupported Media Type";
    pub const REASON_TOO_MANY_REQUESTS: &str = "Too Many Requests";
    pub const REASON_INTERNAL_SERVER_ERROR: &str = "Internal Server Error";
    pub const REASON_NOT_IMPLEMENTED: &str = "Not Implemented";
    pub const REASON_BAD_GATEWAY: &str = "Bad Gateway";
    pub const REASON_SERVICE_UNAVAILABLE: &str = "Service Unavailable";
    pub const REASON_GATEWAY_TIMEOUT: &str = "Gateway Timeout";
    pub const REASON_HTTP_VERSION_NOT_SUPPORTED: &str = "HTTP Version Not Supported";
}

pub fn reason_for_status(code: u16) -> &'static str {
    match code {
        100 => ResponseStatusLabel::REASON_CONTINUE,
        101 => ResponseStatusLabel::REASON_SWITCHING_PROTOCOLS,
        200 => ResponseStatusLabel::REASON_OK,
        201 => ResponseStatusLabel::REASON_CREATED,
        202 => ResponseStatusLabel::REASON_ACCEPTED,
        204 => ResponseStatusLabel::REASON_NO_CONTENT,
        301 => ResponseStatusLabel::REASON_MOVED_PERMANENTLY,
        302 => ResponseStatusLabel::REASON_FOUND,
        303 => ResponseStatusLabel::REASON_SEE_OTHER,
        304 => ResponseStatusLabel::REASON_NOT_MODIFIED,
        307 => ResponseStatusLabel::REASON_TEMPORARY_REDIRECT,
        308 => ResponseStatusLabel::REASON_PERMANENT_REDIRECT,
        400 => ResponseStatusLabel::REASON_BAD_REQUEST,
        401 => ResponseStatusLabel::REASON_UNAUTHORIZED,
        403 => ResponseStatusLabel::REASON_FORBIDDEN,
        404 => ResponseStatusLabel::REASON_NOT_FOUND,
        405 => ResponseStatusLabel::REASON_METHOD_NOT_ALLOWED,
        409 => ResponseStatusLabel::REASON_CONFLICT,
        410 => ResponseStatusLabel::REASON_GONE,
        411 => ResponseStatusLabel::REASON_LENGTH_REQUIRED,
        412 => ResponseStatusLabel::REASON_PRECONDITION_FAILED,
        413 => ResponseStatusLabel::REASON_PAYLOAD_TOO_LARGE,
        414 => ResponseStatusLabel::REASON_URI_TOO_LONG,
        415 => ResponseStatusLabel::REASON_UNSUPPORTED_MEDIA_TYPE,
        429 => ResponseStatusLabel::REASON_TOO_MANY_REQUESTS,
        500 => ResponseStatusLabel::REASON_INTERNAL_SERVER_ERROR,
        501 => ResponseStatusLabel::REASON_NOT_IMPLEMENTED,
        502 => ResponseStatusLabel::REASON_BAD_GATEWAY,
        503 => ResponseStatusLabel::REASON_SERVICE_UNAVAILABLE,
        504 => ResponseStatusLabel::REASON_GATEWAY_TIMEOUT,
        505 => ResponseStatusLabel::REASON_HTTP_VERSION_NOT_SUPPORTED,
        _ => "",
    }
}

impl ConstantTrait for ResponseStatusLabel {
    fn kind(&self) -> &'static str {
        "ResponseStatusLabel"
    }
}

impl HTTPConstantTrait for ResponseStatusLabel {
    fn http_kind(&self) -> &'static str {
        "status"
    }
}

impl ResponseConstantTrait for ResponseStatusLabel {
    fn response_kind(&self) -> &'static str {
        "status"
    }
}

impl StatusConstantTrait for ResponseStatusLabel {
    fn status_kind(&self) -> &'static str {
        "label"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reason_known() {
        assert_eq!(reason_for_status(200), "OK");
        assert_eq!(reason_for_status(404), "Not Found");
        assert_eq!(reason_for_status(500), "Internal Server Error");
    }

    #[test]
    fn test_reason_unknown() {
        assert_eq!(reason_for_status(999), "");
        assert_eq!(reason_for_status(0), "");
    }
}
