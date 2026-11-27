use crate::abstraction::ConstantTrait;

use super::super::super::abstraction::HTTPConstantTrait;
use super::super::abstraction::ResponseConstantTrait;
use super::abstraction::StatusConstantTrait;

pub struct ResponseStatusCode;

impl ResponseStatusCode {
    // 1xx Informational
    pub const CONTINUE: u16 = 100;
    pub const SWITCHING_PROTOCOLS: u16 = 101;
    pub const PROCESSING: u16 = 102;
    pub const EARLY_HINTS: u16 = 103;

    // 2xx Success
    pub const OK: u16 = 200;
    pub const CREATED: u16 = 201;
    pub const ACCEPTED: u16 = 202;
    pub const NON_AUTHORITATIVE_INFORMATION: u16 = 203;
    pub const NO_CONTENT: u16 = 204;
    pub const RESET_CONTENT: u16 = 205;
    pub const PARTIAL_CONTENT: u16 = 206;

    // 3xx Redirection
    pub const MULTIPLE_CHOICES: u16 = 300;
    pub const MOVED_PERMANENTLY: u16 = 301;
    pub const FOUND: u16 = 302;
    pub const SEE_OTHER: u16 = 303;
    pub const NOT_MODIFIED: u16 = 304;
    pub const TEMPORARY_REDIRECT: u16 = 307;
    pub const PERMANENT_REDIRECT: u16 = 308;

    // 4xx Client Error
    pub const BAD_REQUEST: u16 = 400;
    pub const UNAUTHORIZED: u16 = 401;
    pub const PAYMENT_REQUIRED: u16 = 402;
    pub const FORBIDDEN: u16 = 403;
    pub const NOT_FOUND: u16 = 404;
    pub const METHOD_NOT_ALLOWED: u16 = 405;
    pub const NOT_ACCEPTABLE: u16 = 406;
    pub const REQUEST_TIMEOUT: u16 = 408;
    pub const CONFLICT: u16 = 409;
    pub const GONE: u16 = 410;
    pub const LENGTH_REQUIRED: u16 = 411;
    pub const PRECONDITION_FAILED: u16 = 412;
    pub const PAYLOAD_TOO_LARGE: u16 = 413;
    pub const URI_TOO_LONG: u16 = 414;
    pub const UNSUPPORTED_MEDIA_TYPE: u16 = 415;
    pub const RANGE_NOT_SATISFIABLE: u16 = 416;
    pub const EXPECTATION_FAILED: u16 = 417;
    pub const MISDIRECTED_REQUEST: u16 = 421;
    pub const UNPROCESSABLE_ENTITY: u16 = 422;
    pub const TOO_EARLY: u16 = 425;
    pub const UPGRADE_REQUIRED: u16 = 426;
    pub const PRECONDITION_REQUIRED: u16 = 428;
    pub const TOO_MANY_REQUESTS: u16 = 429;
    pub const REQUEST_HEADER_FIELDS_TOO_LARGE: u16 = 431;

    // 5xx Server Error
    pub const INTERNAL_SERVER_ERROR: u16 = 500;
    pub const NOT_IMPLEMENTED: u16 = 501;
    pub const BAD_GATEWAY: u16 = 502;
    pub const SERVICE_UNAVAILABLE: u16 = 503;
    pub const GATEWAY_TIMEOUT: u16 = 504;
    pub const HTTP_VERSION_NOT_SUPPORTED: u16 = 505;
}

impl ConstantTrait for ResponseStatusCode {
    fn kind(&self) -> &'static str {
        "ResponseStatusCode"
    }
}

impl HTTPConstantTrait for ResponseStatusCode {
    fn http_kind(&self) -> &'static str {
        "status"
    }
}

impl ResponseConstantTrait for ResponseStatusCode {
    fn response_kind(&self) -> &'static str {
        "status"
    }
}

impl StatusConstantTrait for ResponseStatusCode {
    fn status_kind(&self) -> &'static str {
        "code"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_success_codes() {
        assert_eq!(ResponseStatusCode::OK, 200);
        assert_eq!(ResponseStatusCode::CREATED, 201);
        assert_eq!(ResponseStatusCode::NO_CONTENT, 204);
    }

    #[test]
    fn test_client_error_codes() {
        assert_eq!(ResponseStatusCode::BAD_REQUEST, 400);
        assert_eq!(ResponseStatusCode::NOT_FOUND, 404);
        assert_eq!(ResponseStatusCode::TOO_MANY_REQUESTS, 429);
    }

    #[test]
    fn test_server_error_codes() {
        assert_eq!(ResponseStatusCode::INTERNAL_SERVER_ERROR, 500);
        assert_eq!(ResponseStatusCode::BAD_GATEWAY, 502);
        assert_eq!(ResponseStatusCode::SERVICE_UNAVAILABLE, 503);
    }
}
