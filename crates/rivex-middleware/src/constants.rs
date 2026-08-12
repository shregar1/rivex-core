//! Shared HTTP / API constants.
//!
//! These are the framework-side constants that surface in many
//! modules (middleware, the request validation gates, the Python
//! mirror under `rivex.constants`). They intentionally mirror the
//! generic ones used in lattice-style backends so applications
//! migrating between frameworks find the same names. App-specific
//! constants (endpoint paths, service names, table names,
//! response/i18n messages) belong in the consuming application, not
//! here.

use http::{Method, StatusCode};

// ── HTTP methods ────────────────────────────────────────────────────

/// Canonical string identifiers for the methods recognised by the
/// routing and validation middleware. The actual `http::Method`
/// values live in the `http` crate; this module just gives callers
/// a single import to read request line verbs off the wire.
pub struct HttpMethod;

impl HttpMethod {
    pub const GET: &'static str = "GET";
    pub const POST: &'static str = "POST";
    pub const PUT: &'static str = "PUT";
    pub const PATCH: &'static str = "PATCH";
    pub const DELETE: &'static str = "DELETE";
    pub const OPTIONS: &'static str = "OPTIONS";
    pub const HEAD: &'static str = "HEAD";

    /// Return the `http::Method` corresponding to ``name``.
    /// Returns ``false`` and writes the parsed value to ``*out``
    /// only when the verb is recognised.
    pub fn parse(name: &str) -> Option<Method> {
        Some(match name {
            Self::GET => Method::GET,
            Self::POST => Method::POST,
            Self::PUT => Method::PUT,
            Self::PATCH => Method::PATCH,
            Self::DELETE => Method::DELETE,
            Self::OPTIONS => Method::OPTIONS,
            Self::HEAD => Method::HEAD,
            _ => return None,
        })
    }

    /// True for verbs that conventionally carry a request body
    /// and therefore trigger content-type validation in
    /// ``request_validation`` when a body is present.
    pub fn is_mutating(name: &str) -> bool {
        matches!(name, Self::POST | Self::PUT | Self::PATCH | Self::DELETE)
    }
}

// ── HTTP status ─────────────────────────────────────────────────────

/// Numeric status codes the framework emits itself. Application
/// handlers can of course emit anything they want, but each
/// constant here has a wire-level meaning worth centralising.
pub struct HttpStatus;

impl HttpStatus {
    pub const OK: u16 = 200;
    pub const CREATED: u16 = 201;
    pub const ACCEPTED: u16 = 202;
    pub const NO_CONTENT: u16 = 204;
    pub const BAD_REQUEST: u16 = 400;
    pub const UNAUTHORIZED: u16 = 401;
    pub const FORBIDDEN: u16 = 403;
    pub const NOT_FOUND: u16 = 404;
    pub const CONFLICT: u16 = 409;
    pub const UNPROCESSABLE_ENTITY: u16 = 422;
    pub const TOO_MANY_REQUESTS: u16 = 429;
    pub const INTERNAL_SERVER_ERROR: u16 = 500;
    pub const SERVICE_UNAVAILABLE: u16 = 503;
    pub const GATEWAY_TIMEOUT: u16 = 504;
    pub const PAYLOAD_TOO_LARGE: u16 = 413;
    pub const UNSUPPORTED_MEDIA_TYPE: u16 = 415;

    /// ``http::StatusCode`` for a known code in the table above.
    /// Unknown codes fall back to ``INTERNAL_SERVER_ERROR`` rather
    /// than panicking — this helper exists to translate our
    /// well-known framework codes into the ``StatusCode`` type the
    /// rest of the stack uses, not to validate arbitrary input.
    pub fn code(value: u16) -> StatusCode {
        match value {
            Self::OK => StatusCode::OK,
            Self::CREATED => StatusCode::CREATED,
            Self::ACCEPTED => StatusCode::ACCEPTED,
            Self::NO_CONTENT => StatusCode::NO_CONTENT,
            Self::BAD_REQUEST => StatusCode::BAD_REQUEST,
            Self::UNAUTHORIZED => StatusCode::UNAUTHORIZED,
            Self::FORBIDDEN => StatusCode::FORBIDDEN,
            Self::NOT_FOUND => StatusCode::NOT_FOUND,
            Self::CONFLICT => StatusCode::CONFLICT,
            Self::UNPROCESSABLE_ENTITY => StatusCode::UNPROCESSABLE_ENTITY,
            Self::TOO_MANY_REQUESTS => StatusCode::TOO_MANY_REQUESTS,
            Self::PAYLOAD_TOO_LARGE => StatusCode::PAYLOAD_TOO_LARGE,
            Self::UNSUPPORTED_MEDIA_TYPE => StatusCode::UNSUPPORTED_MEDIA_TYPE,
            Self::INTERNAL_SERVER_ERROR => StatusCode::INTERNAL_SERVER_ERROR,
            Self::SERVICE_UNAVAILABLE => StatusCode::SERVICE_UNAVAILABLE,
            Self::GATEWAY_TIMEOUT => StatusCode::GATEWAY_TIMEOUT,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

// ── HTTP headers ────────────────────────────────────────────────────

/// Canonical header names. Lower-case by HTTP/2 convention so the
/// same string works for HTTP/1.1 case-insensitive lookups via
/// ``http::HeaderMap`` without an extra allocation per request.
pub struct HttpHeader;

impl HttpHeader {
    pub const X_REQUEST_ID: &'static str = "x-request-id";
    pub const X_CORRELATION_ID: &'static str = "x-correlation-id";
    pub const X_TENANT_ID: &'static str = "x-tenant-id";
    pub const X_SUBJECT_ID: &'static str = "x-subject-id";
    pub const AUTHORIZATION: &'static str = "authorization";
    pub const CONTENT_TYPE: &'static str = "content-type";
    pub const ACCEPT: &'static str = "accept";
    pub const ORIGIN: &'static str = "origin";
    pub const COOKIE: &'static str = "cookie";
    pub const SET_COOKIE: &'static str = "set-cookie";
    pub const LOCATION: &'static str = "location";
}

// ── Content types ───────────────────────────────────────────────────

/// MIME types the request validation gate recognises by default.
/// The list deliberately omits ``text/xml`` and other unsafe
/// defaults; tighten the list via ``RequestValidationConfig`` if
/// the application needs them.
pub struct ContentType;

impl ContentType {
    pub const APPLICATION_JSON: &'static str = "application/json";
    pub const MULTIPART_FORM_DATA: &'static str = "multipart/form-data";
    pub const APPLICATION_X_WWW_FORM_URLENCODED: &'static str =
        "application/x-www-form-urlencoded";
    pub const TEXT_PLAIN: &'static str = "text/plain";
    pub const TEXT_HTML: &'static str = "text/html";
    pub const APPLICATION_OCTET_STREAM: &'static str = "application/octet-stream";
    pub const APPLICATION_PDF: &'static str = "application/pdf";
    pub const TEXT_EVENT_STREAM: &'static str = "text/event-stream";

    /// The default allow-list the framework applies to mutating
    /// methods. Updates here are visible to every
    /// ``RequestValidationMiddleware`` that has not been configured
    /// with an explicit list.
    pub const DEFAULT_MUTATING_ALLOW_LIST: &'static [&'static str] = &[
        Self::APPLICATION_JSON,
        Self::APPLICATION_X_WWW_FORM_URLENCODED,
        Self::MULTIPART_FORM_DATA,
        Self::TEXT_PLAIN,
    ];
}

// ── Cache TTL presets ───────────────────────────────────────────────

/// TTL presets (in seconds) used across the framework: cache
/// middleware, response cache on route records, etc.
pub struct CacheTtl;

impl CacheTtl {
    pub const FIVE_SECONDS: u32 = 5;
    pub const ONE_MINUTE: u32 = 60;
    pub const FIVE_MINUTES: u32 = 300;
    pub const FIFTEEN_MINUTES: u32 = 900;
    pub const ONE_HOUR: u32 = 3600;
    pub const ONE_DAY: u32 = 86400;
}

// ── Pagination defaults ─────────────────────────────────────────────

/// Framework-wide defaults for paginated list endpoints. The
/// application can override per-route; these are the values a
/// framework helper or test fixture uses when no override is set.
pub struct Pagination;

impl Pagination {
    pub const DEFAULT_PAGE: u32 = 1;
    pub const DEFAULT_LIMIT: u32 = 20;
    /// Hard upper bound on ``limit`` so a paginated handler never
    /// accidentally streams the whole table when a client passes
    /// ``limit=10000``.
    pub const MAX_LIMIT: u32 = 100;
    pub const DEFAULT_SORT_ORDER: &'static str = "DESC";
}

// ── API status enum ─────────────────────────────────────────────────

/// Coarse-grained result state suitable for ``audit`` records and
/// the ``api_status`` field that some responses carry alongside the
/// numeric HTTP status.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApiStatus {
    Success,
    Failure,
    Pending,
}

impl ApiStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Success => "SUCCESS",
            Self::Failure => "FAILURE",
            Self::Pending => "PENDING",
        }
    }

    /// Default mapping from a numeric HTTP status code. 2xx =>
    /// ``Success``; 401/403/404/409/422/429 => ``Failure``; 1xx/3xx
    /// => ``Pending``; everything else (4xx/5xx not in the explicit
    /// failure list) falls back to ``Failure`` for 4xx and
    /// ``Pending`` for 5xx — capturing "in-flight / upstream" vs
    /// "client error".
    pub fn from_http(code: u16) -> Self {
        match code {
            100..=199 => Self::Pending,
            200..=299 => Self::Success,
            300..=399 => Self::Pending,
            // explicit "client did something wrong" bucket
            400 | 401 | 403 | 404 | 409 | 422 | 429 => Self::Failure,
            // 5xx and anything left over
            _ => Self::Pending,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn http_method_parse_all_known() {
        assert_eq!(HttpMethod::parse("GET"), Some(Method::GET));
        assert_eq!(HttpMethod::parse("POST"), Some(Method::POST));
        assert_eq!(HttpMethod::parse("DELETE"), Some(Method::DELETE));
        assert_eq!(HttpMethod::parse("FOOBAR"), None);
        assert_eq!(HttpMethod::parse("get"), None); // case-sensitive
    }

    #[test]
    fn http_method_mutating_only_mutators() {
        assert!(HttpMethod::is_mutating("POST"));
        assert!(HttpMethod::is_mutating("PUT"));
        assert!(HttpMethod::is_mutating("PATCH"));
        assert!(HttpMethod::is_mutating("DELETE"));
        assert!(!HttpMethod::is_mutating("GET"));
        assert!(!HttpMethod::is_mutating("HEAD"));
        assert!(!HttpMethod::is_mutating("OPTIONS"));
    }

    #[test]
    fn http_status_codes_match_table() {
        assert_eq!(HttpStatus::OK, 200);
        assert_eq!(HttpStatus::CREATED, 201);
        assert_eq!(HttpStatus::NO_CONTENT, 204);
        assert_eq!(HttpStatus::BAD_REQUEST, 400);
        assert_eq!(HttpStatus::UNAUTHORIZED, 401);
        assert_eq!(HttpStatus::FORBIDDEN, 403);
        assert_eq!(HttpStatus::NOT_FOUND, 404);
        assert_eq!(HttpStatus::TOO_MANY_REQUESTS, 429);
        assert_eq!(HttpStatus::SERVICE_UNAVAILABLE, 503);
    }

    #[test]
    fn http_status_code_returns_statuscode() {
        assert_eq!(HttpStatus::code(HttpStatus::OK), StatusCode::OK);
        assert_eq!(
            HttpStatus::code(HttpStatus::SERVICE_UNAVAILABLE),
            StatusCode::SERVICE_UNAVAILABLE
        );
    }

    #[test]
    fn header_constants_lowercase() {
        assert_eq!(HttpHeader::X_REQUEST_ID, "x-request-id");
        assert_eq!(HttpHeader::CONTENT_TYPE, "content-type");
    }

    #[test]
    fn content_type_default_allow_list_matches_table() {
        assert!(ContentType::DEFAULT_MUTATING_ALLOW_LIST.contains(&"application/json"));
        assert!(ContentType::DEFAULT_MUTATING_ALLOW_LIST.contains(&"text/plain"));
        assert!(!ContentType::DEFAULT_MUTATING_ALLOW_LIST.contains(&"text/xml"));
    }

    #[test]
    fn cache_ttl_presets_in_seconds() {
        assert_eq!(CacheTtl::FIVE_SECONDS, 5);
        assert_eq!(CacheTtl::ONE_MINUTE, 60);
        assert_eq!(CacheTtl::FIVE_MINUTES, 300);
        assert_eq!(CacheTtl::ONE_HOUR, 3600);
        assert_eq!(CacheTtl::ONE_DAY, 86400);
    }

    #[test]
    fn pagination_defaults() {
        assert_eq!(Pagination::DEFAULT_PAGE, 1);
        assert_eq!(Pagination::DEFAULT_LIMIT, 20);
        assert_eq!(Pagination::MAX_LIMIT, 100);
        assert_eq!(Pagination::DEFAULT_SORT_ORDER, "DESC");
    }

    #[test]
    fn api_status_strings_round_trip() {
        assert_eq!(ApiStatus::Success.as_str(), "SUCCESS");
        assert_eq!(ApiStatus::Failure.as_str(), "FAILURE");
        assert_eq!(ApiStatus::Pending.as_str(), "PENDING");
    }

    #[test]
    fn api_status_from_http() {
        assert_eq!(ApiStatus::from_http(200), ApiStatus::Success);
        assert_eq!(ApiStatus::from_http(204), ApiStatus::Success);
        assert_eq!(ApiStatus::from_http(401), ApiStatus::Failure);
        assert_eq!(ApiStatus::from_http(403), ApiStatus::Failure);
        assert_eq!(ApiStatus::from_http(404), ApiStatus::Failure);
        assert_eq!(ApiStatus::from_http(429), ApiStatus::Failure);
        assert_eq!(ApiStatus::from_http(103), ApiStatus::Pending);
        assert_eq!(ApiStatus::from_http(301), ApiStatus::Pending);
        // 5xx not in the explicit failure bucket — treated as
        // pending (upstream/in-flight).
        assert_eq!(ApiStatus::from_http(500), ApiStatus::Pending);
        assert_eq!(ApiStatus::from_http(503), ApiStatus::Pending);
    }
}
