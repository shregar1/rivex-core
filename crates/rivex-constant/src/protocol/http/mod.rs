pub mod abstraction;
pub mod auth;
pub mod charset;
pub mod chunk;
pub mod cors;
pub mod disposition;
pub mod idempotency;
pub mod language;
pub mod limits;
pub mod link;
pub mod preference;
pub mod request;
pub mod response;
pub mod retry;
pub mod security;
pub mod server;
pub mod tracing;
pub mod transfer;
pub mod version;

pub use abstraction::HTTPConstantTrait;

use crate::protocol::abstraction::impl_protocol_constant;

impl_protocol_constant!("http";
    auth::AuthHeader,
    auth::AuthScheme,
    charset::Charset,
    chunk::Chunk,
    cors::CORSHeader,
    disposition::ContentDisposition,
    idempotency::Idempotency,
    language::Language,
    limits::RequestLimit,
    link::LinkRelation,
    preference::Preference,
    request::RequestConditional,
    request::RequestContent,
    request::RequestCookie,
    request::RequestDefault,
    request::RequestEntity,
    request::RequestExpect,
    request::RequestHeader,
    request::RequestMethod,
    request::RequestNegotiation,
    request::RequestPagination,
    request::RequestRange,
    request::RequestStatusCode,
    request::RequestStatusDescription,
    request::RequestStatusLabel,
    response::APIStatus,
    response::CookieAttribute,
    response::CookieDefault,
    response::ResponseCookie,
    response::ResponseDefault,
    response::ResponseEntity,
    response::ResponseHeader,
    response::ResponseStatusCode,
    response::ResponseStatusDescription,
    response::ResponseStatusLabel,
    response::SameSite,
    retry::Backoff,
    retry::RetryHeader,
    security::SecurityHeader,
    security::SecurityHeaderValue,
    server::Server,
    tracing::TracingHeader,
    transfer::TransferCoding,
    version::Alpn,
    version::HTTPVersion,
);

use http::{header::HeaderName, Method, StatusCode};

pub fn header_name(s: &str) -> Option<HeaderName> {
    HeaderName::from_bytes(s.as_bytes()).ok()
}

pub fn method_from_str(s: &str) -> Option<Method> {
    match s {
        "GET" => Some(Method::GET),
        "HEAD" => Some(Method::HEAD),
        "POST" => Some(Method::POST),
        "PUT" => Some(Method::PUT),
        "DELETE" => Some(Method::DELETE),
        "CONNECT" => Some(Method::CONNECT),
        "OPTIONS" => Some(Method::OPTIONS),
        "TRACE" => Some(Method::TRACE),
        "PATCH" => Some(Method::PATCH),
        _ => None,
    }
}

/// ``http::StatusCode`` for a well-known numeric code. Unknown codes
/// fall back to ``INTERNAL_SERVER_ERROR`` rather than panicking —
/// this helper exists to translate well-known framework codes into
/// the ``StatusCode`` type the rest of the stack uses, not to
/// validate arbitrary input.
pub fn status_from_code(value: u16) -> StatusCode {
    match value {
        200 => StatusCode::OK,
        201 => StatusCode::CREATED,
        202 => StatusCode::ACCEPTED,
         204 => StatusCode::NO_CONTENT,
         307 => StatusCode::TEMPORARY_REDIRECT,
         400 => StatusCode::BAD_REQUEST,
         401 => StatusCode::UNAUTHORIZED,
         403 => StatusCode::FORBIDDEN,
         404 => StatusCode::NOT_FOUND,
         409 => StatusCode::CONFLICT,
         413 => StatusCode::PAYLOAD_TOO_LARGE,
         415 => StatusCode::UNSUPPORTED_MEDIA_TYPE,
         421 => StatusCode::MISDIRECTED_REQUEST,
         422 => StatusCode::UNPROCESSABLE_ENTITY,
        429 => StatusCode::TOO_MANY_REQUESTS,
        500 => StatusCode::INTERNAL_SERVER_ERROR,
        503 => StatusCode::SERVICE_UNAVAILABLE,
        504 => StatusCode::GATEWAY_TIMEOUT,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_status_from_code_known() {
        assert_eq!(status_from_code(200), StatusCode::OK);
        assert_eq!(status_from_code(307), StatusCode::TEMPORARY_REDIRECT);
        assert_eq!(status_from_code(421), StatusCode::MISDIRECTED_REQUEST);
        assert_eq!(status_from_code(503), StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(status_from_code(429), StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(status_from_code(413), StatusCode::PAYLOAD_TOO_LARGE);
        assert_eq!(status_from_code(504), StatusCode::GATEWAY_TIMEOUT);
    }

    #[test]
    fn test_status_from_code_unknown_falls_back() {
        assert_eq!(status_from_code(999), StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(status_from_code(418), StatusCode::INTERNAL_SERVER_ERROR);
    }
}
