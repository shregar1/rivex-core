//! Framework constants exposed as PyO3 classes.
//!
//! Provides native-Rust constant classes that mirror the Python
//! `rivex.constants` hierarchy:
//!
//! - [`RivexHTTPMethod`]  — HTTP verb strings
//! - [`RivexMediaType`]   — MIME type strings
//! - [`RivexHeader`]      — canonical lowercase header names
//! - [`RivexErrorCode`]   — error code strings + HTTP status ints
//! - [`RivexIRegexConstant`] — base regex utility (compile_patterns)
//! - [`RivexSecurityKeyRegex`] — API-key / secret pattern matcher
//! - [`RivexPiiRegex`]    — SSN / credit-card pattern matcher
//! - [`RivexInjectionRegex`] — XSS / SQL-injection pattern matcher
//!
//! All classes are registered in [`register`] and added to the
//! `rivex_core` Python module by `lib.rs`.

pub mod abstraction;
pub mod hashing;

pub use abstraction::ConstantTrait;
pub use hashing::HashAlgorithm;

use pyo3::prelude::*;
use pyo3::types::PyList;
use regex::{Regex, RegexSet};
use std::sync::LazyLock;

// ---------------------------------------------------------------------------
// Compiled regex sets (built once at first use)
// ---------------------------------------------------------------------------

/// Patterns that identify parameter *names* likely to carry a secret.
static SECURITY_KEY_NAMES: LazyLock<RegexSet> = LazyLock::new(|| {
    RegexSet::new([
        r"(?i)^.*(api_key|apikey|secret|secret_key|access_token|auth_token|private_key|password|bearer_token).*$",
    ])
    .expect("security key-name regex must compile")
});

/// Patterns that identify parameter *values* that look like real secrets.
static SECURITY_VALUE_PATTERNS: LazyLock<RegexSet> = LazyLock::new(|| {
    RegexSet::new([
        r"^sk_live_[a-zA-Z0-9]{16,}$",
        r"^sk_test_[a-zA-Z0-9]{16,}$",
        r"^vx_secret_[a-zA-Z0-9]{16,}$",
        r"^ghp_[a-zA-Z0-9]{20,}$",
        // JWT: three base64url segments separated by dots
        r"^eyJ[a-zA-Z0-9_-]{10,}\.[a-zA-Z0-9_-]{10,}\.[a-zA-Z0-9_-]{10,}$",
    ])
    .expect("security value regex must compile")
});

/// US Social Security Number: NNN-NN-NNNN
static SSN_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\d{3}-\d{2}-\d{4}$").expect("SSN regex must compile")
});

/// Generic card number: 13–19 digits
static CARD_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\d{13,19}$").expect("card regex must compile")
});

/// XSS injection markers (case-insensitive)
static XSS_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^.*(<script|javascript:|onload=|onerror=|<iframe|<img).*$")
        .expect("XSS regex must compile")
});

/// SQL injection markers (case-insensitive)
static SQLI_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^.*(UNION\s+SELECT|DROP\s+TABLE|ALTER\s+TABLE|DELETE\s+FROM|--|/\*).*$")
        .expect("SQLI regex must compile")
});

// ---------------------------------------------------------------------------
// RivexHTTPMethod
// ---------------------------------------------------------------------------

/// Canonical HTTP verb strings.
///
/// All values are uppercase ASCII, matching the wire format.
///
/// Example::
///
///     from rivex_core import RivexHTTPMethod
///     print(RivexHTTPMethod.GET)   # "GET"
#[pyclass(name = "RivexHTTPMethod")]
pub struct RivexHTTPMethod;

#[pymethods]
impl RivexHTTPMethod {
    #[classattr]
    const GET: &'static str = "GET";
    #[classattr]
    const POST: &'static str = "POST";
    #[classattr]
    const PUT: &'static str = "PUT";
    #[classattr]
    const PATCH: &'static str = "PATCH";
    #[classattr]
    const DELETE: &'static str = "DELETE";
    #[classattr]
    const HEAD: &'static str = "HEAD";
    #[classattr]
    const OPTIONS: &'static str = "OPTIONS";
    /// HTTP QUERY method — RFC 9110 §8.1 (introduced June 2026).
    /// Safe and cacheable; carries a structured query body similar to
    /// a GET request. Supported from Rivex ≥ 0.2.5.
    #[classattr]
    const QUERY: &'static str = "QUERY";
    /// HTTP TRACE method — diagnostic echo (RFC 9110 §8.8).
    #[classattr]
    const TRACE: &'static str = "TRACE";
    /// HTTP CONNECT method — tunnel proxying (RFC 9110 §8.9).
    #[classattr]
    const CONNECT: &'static str = "CONNECT";

    /// Return all supported verb strings.
    #[staticmethod]
    fn all_methods() -> Vec<&'static str> {
        vec![
            "GET", "POST", "PUT", "PATCH", "DELETE",
            "HEAD", "OPTIONS", "QUERY", "TRACE", "CONNECT",
        ]
    }

    /// True if `verb` is a mutating method (POST / PUT / PATCH / DELETE).
    /// QUERY is **not** mutating — it is safe and idempotent.
    #[staticmethod]
    fn is_mutating(verb: &str) -> bool {
        matches!(verb, "POST" | "PUT" | "PATCH" | "DELETE")
    }

    /// Validate and return the uppercase verb, or None if unknown.
    #[staticmethod]
    fn parse(verb: &str) -> Option<&'static str> {
        match verb.to_uppercase().as_str() {
            "GET"     => Some("GET"),
            "POST"    => Some("POST"),
            "PUT"     => Some("PUT"),
            "PATCH"   => Some("PATCH"),
            "DELETE"  => Some("DELETE"),
            "HEAD"    => Some("HEAD"),
            "OPTIONS" => Some("OPTIONS"),
            "QUERY"   => Some("QUERY"),
            "TRACE"   => Some("TRACE"),
            "CONNECT" => Some("CONNECT"),
            _ => None,
        }
    }

    fn __repr__(&self) -> &'static str {
        "RivexHTTPMethod"
    }
}

impl ConstantTrait for RivexHTTPMethod {
    fn kind(&self) -> &'static str {
        "RivexHTTPMethod"
    }
}

// ---------------------------------------------------------------------------
// RivexMediaType
// ---------------------------------------------------------------------------

/// MIME type string constants.
///
/// Example::
///
///     from rivex_core import RivexMediaType
///     print(RivexMediaType.APPLICATION_JSON)  # "application/json"
#[pyclass(name = "RivexMediaType")]
pub struct RivexMediaType;

#[pymethods]
impl RivexMediaType {
    #[classattr]
    const APPLICATION_JSON: &'static str = "application/json";
    #[classattr]
    const TEXT_PLAIN: &'static str = "text/plain";
    #[classattr]
    const MULTIPART_FORM_DATA: &'static str = "multipart/form-data";
    #[classattr]
    const APPLICATION_OCTET_STREAM: &'static str = "application/octet-stream";
    #[classattr]
    const TEXT_HTML: &'static str = "text/html";
    #[classattr]
    const APPLICATION_X_WWW_FORM_URLENCODED: &'static str =
        "application/x-www-form-urlencoded";
    #[classattr]
    const APPLICATION_PDF: &'static str = "application/pdf";
    #[classattr]
    const TEXT_EVENT_STREAM: &'static str = "text/event-stream";

    /// MIME type for XML documents.
    #[classattr]
    const APPLICATION_XML: &'static str = "application/xml";
    /// Plain text with explicit UTF-8 charset — used by timeout / validation error responses.
    #[classattr]
    const TEXT_PLAIN_UTF8: &'static str = "text/plain; charset=utf-8";
    /// MessagePack binary format.
    #[classattr]
    const APPLICATION_MSGPACK: &'static str = "application/msgpack";
    /// CBOR binary format.
    #[classattr]
    const APPLICATION_CBOR: &'static str = "application/cbor";
    /// NDJSON (newline-delimited JSON) streaming format.
    #[classattr]
    const APPLICATION_X_NDJSON: &'static str = "application/x-ndjson";

    /// True if this MIME type conventionally carries a request body.
    #[staticmethod]
    fn is_body_type(mime: &str) -> bool {
        matches!(
            mime,
            "application/json"
                | "application/x-www-form-urlencoded"
                | "multipart/form-data"
                | "text/plain"
        )
    }

    fn __repr__(&self) -> &'static str {
        "RivexMediaType"
    }
}

impl ConstantTrait for RivexMediaType {
    fn kind(&self) -> &'static str {
        "RivexMediaType"
    }
}

// ---------------------------------------------------------------------------
// RivexHeader
// ---------------------------------------------------------------------------

/// Canonical lowercase HTTP header name constants.
///
/// Header names are lowercase per HTTP/2 and the WHATWG Fetch spec.
///
/// Example::
///
///     from rivex_core import RivexHeader
///     print(RivexHeader.AUTHORIZATION)  # "authorization"
#[pyclass(name = "RivexHeader")]
pub struct RivexHeader;

#[pymethods]
impl RivexHeader {
    // ── Request / response standard headers ──────────────────────
    #[classattr]
    const CONTENT_TYPE: &'static str = "content-type";
    #[classattr]
    const CONTENT_LENGTH: &'static str = "content-length";
    #[classattr]
    const ACCEPT: &'static str = "accept";
    #[classattr]
    const AUTHORIZATION: &'static str = "authorization";
    #[classattr]
    const ORIGIN: &'static str = "origin";
    #[classattr]
    const COOKIE: &'static str = "cookie";
    #[classattr]
    const SET_COOKIE: &'static str = "set-cookie";
    #[classattr]
    const LOCATION: &'static str = "location";
    #[classattr]
    const CACHE_CONTROL: &'static str = "cache-control";
    #[classattr]
    const ETAG: &'static str = "etag";
    #[classattr]
    const IF_NONE_MATCH: &'static str = "if-none-match";
    #[classattr]
    const HOST: &'static str = "host";
    #[classattr]
    const USER_AGENT: &'static str = "user-agent";
    #[classattr]
    const REFERER: &'static str = "referer";

    // ── Rivex-specific / tracing headers ─────────────────────────
    #[classattr]
    const X_REQUEST_ID: &'static str = "x-request-id";
    #[classattr]
    const X_CORRELATION_ID: &'static str = "x-correlation-id";
    #[classattr]
    const X_TENANT_ID: &'static str = "x-tenant-id";
    #[classattr]
    const X_SUBJECT_ID: &'static str = "x-subject-id";
    #[classattr]
    const X_FORWARDED_FOR: &'static str = "x-forwarded-for";
    #[classattr]
    const X_REAL_IP: &'static str = "x-real-ip";
    #[classattr]
    const X_API_KEY: &'static str = "x-api-key";
    // ── Observability / tracing (W3C TraceContext + B3) ──────────
    #[classattr]
    const TRACEPARENT: &'static str = "traceparent";
    #[classattr]
    const TRACESTATE: &'static str = "tracestate";
    #[classattr]
    const X_B3_TRACEID: &'static str = "x-b3-traceid";
    #[classattr]
    const X_B3_SPANID: &'static str = "x-b3-spanid";
    #[classattr]
    const X_B3_SAMPLED: &'static str = "x-b3-sampled";
    // ── Transfer / encoding ───────────────────────────────────────
    #[classattr]
    const CONTENT_ENCODING: &'static str = "content-encoding";
    #[classattr]
    const TRANSFER_ENCODING: &'static str = "transfer-encoding";
    #[classattr]
    const ACCEPT_ENCODING: &'static str = "accept-encoding";
    #[classattr]
    const ACCEPT_LANGUAGE: &'static str = "accept-language";
    // ── Security ─────────────────────────────────────────────────
    #[classattr]
    const STRICT_TRANSPORT_SECURITY: &'static str = "strict-transport-security";
    #[classattr]
    const X_FRAME_OPTIONS: &'static str = "x-frame-options";
    #[classattr]
    const X_CONTENT_TYPE_OPTIONS: &'static str = "x-content-type-options";
    #[classattr]
    const CONTENT_SECURITY_POLICY: &'static str = "content-security-policy";
    #[classattr]
    const REFERRER_POLICY: &'static str = "referrer-policy";
    // ── CORS ─────────────────────────────────────────────────────
    #[classattr]
    const ACCESS_CONTROL_ALLOW_ORIGIN: &'static str = "access-control-allow-origin";
    #[classattr]
    const ACCESS_CONTROL_ALLOW_METHODS: &'static str = "access-control-allow-methods";
    #[classattr]
    const ACCESS_CONTROL_ALLOW_HEADERS: &'static str = "access-control-allow-headers";
    #[classattr]
    const ACCESS_CONTROL_EXPOSE_HEADERS: &'static str = "access-control-expose-headers";
    #[classattr]
    const ACCESS_CONTROL_MAX_AGE: &'static str = "access-control-max-age";
    #[classattr]
    const ACCESS_CONTROL_ALLOW_CREDENTIALS: &'static str = "access-control-allow-credentials";
    #[classattr]
    const ACCESS_CONTROL_REQUEST_METHOD: &'static str = "access-control-request-method";
    #[classattr]
    const ACCESS_CONTROL_REQUEST_HEADERS: &'static str = "access-control-request-headers";
    #[classattr]
    const VARY: &'static str = "vary";

    fn __repr__(&self) -> &'static str {
        "RivexHeader"
    }
}

impl ConstantTrait for RivexHeader {
    fn kind(&self) -> &'static str {
        "RivexHeader"
    }
}

// ---------------------------------------------------------------------------
// RivexErrorCode
// ---------------------------------------------------------------------------

/// Machine-readable error code strings and their associated HTTP status codes.
///
/// Codes are uppercase snake-case strings. Status codes are integers.
///
/// Example::
///
///     from rivex_core import RivexErrorCode
///     raise MyException(code=RivexErrorCode.CODE_UNSUPPORTED_MEDIA_TYPE,
///                       status=RivexErrorCode.STATUS_UNSUPPORTED_MEDIA_TYPE)
#[pyclass(name = "RivexErrorCode")]
pub struct RivexErrorCode;

#[pymethods]
impl RivexErrorCode {
    // ── Error code strings ────────────────────────────────────────
    #[classattr]
    const CODE_BAD_REQUEST: &'static str = "BAD_REQUEST";
    #[classattr]
    const CODE_UNAUTHORIZED: &'static str = "UNAUTHORIZED";
    #[classattr]
    const CODE_UNAUTHENTICATED: &'static str = "UNAUTHENTICATED";
    #[classattr]
    const CODE_FORBIDDEN: &'static str = "FORBIDDEN";
    #[classattr]
    const CODE_RESOURCE_NOT_FOUND: &'static str = "RESOURCE_NOT_FOUND";
    #[classattr]
    const CODE_CONFLICT: &'static str = "CONFLICT";
    #[classattr]
    const CODE_CONCURRENCY_CONFLICT: &'static str = "CONCURRENCY_CONFLICT";
    #[classattr]
    const CODE_UNPROCESSABLE_ENTITY: &'static str = "UNPROCESSABLE_ENTITY";
    #[classattr]
    const CODE_UNSUPPORTED_MEDIA_TYPE: &'static str = "UNSUPPORTED_MEDIA_TYPE";
    #[classattr]
    const CODE_PAYLOAD_TOO_LARGE: &'static str = "PAYLOAD_TOO_LARGE";
    #[classattr]
    const CODE_PROHIBITED_ID_PARAMETER: &'static str = "PROHIBITED_ID_PARAMETER";
    #[classattr]
    const CODE_MALICIOUS_INPUT_DETECTED: &'static str = "MALICIOUS_INPUT_DETECTED";
    #[classattr]
    const CODE_TOO_MANY_REQUESTS: &'static str = "TOO_MANY_REQUESTS";
    #[classattr]
    const CODE_INTERNAL_ERROR: &'static str = "INTERNAL_ERROR";
    #[classattr]
    const CODE_SERVICE_UNAVAILABLE: &'static str = "SERVICE_UNAVAILABLE";
    #[classattr]
    const CODE_DATABASE_TIMEOUT: &'static str = "DATABASE_TIMEOUT";
    #[classattr]
    const CODE_CONNECTION_FAILURE: &'static str = "CONNECTION_FAILURE";
    #[classattr]
    const CODE_DUPLICATE_KEY: &'static str = "DUPLICATE_KEY";
    #[classattr]
    const CODE_CONSTRAINT_VIOLATION: &'static str = "CONSTRAINT_VIOLATION";

    // ── HTTP status integers ──────────────────────────────────────
    #[classattr]
    const STATUS_OK: u16 = 200;
    #[classattr]
    const STATUS_CREATED: u16 = 201;
    #[classattr]
    const STATUS_ACCEPTED: u16 = 202;
    #[classattr]
    const STATUS_NO_CONTENT: u16 = 204;
    #[classattr]
    const STATUS_BAD_REQUEST: u16 = 400;
    #[classattr]
    const STATUS_UNAUTHORIZED: u16 = 401;
    #[classattr]
    const STATUS_FORBIDDEN: u16 = 403;
    #[classattr]
    const STATUS_NOT_FOUND: u16 = 404;
    #[classattr]
    const STATUS_METHOD_NOT_ALLOWED: u16 = 405;
    #[classattr]
    const STATUS_CONFLICT: u16 = 409;
    #[classattr]
    const STATUS_PAYLOAD_TOO_LARGE: u16 = 413;
    #[classattr]
    const STATUS_UNSUPPORTED_MEDIA_TYPE: u16 = 415;
    #[classattr]
    const STATUS_UNPROCESSABLE_ENTITY: u16 = 422;
    #[classattr]
    const STATUS_TOO_MANY_REQUESTS: u16 = 429;
    #[classattr]
    const STATUS_INTERNAL_SERVER_ERROR: u16 = 500;
    #[classattr]
    const STATUS_BAD_GATEWAY: u16 = 502;
    #[classattr]
    const STATUS_SERVICE_UNAVAILABLE: u16 = 503;
    #[classattr]
    const STATUS_GATEWAY_TIMEOUT: u16 = 504;

    fn __repr__(&self) -> &'static str {
        "RivexErrorCode"
    }
}

impl ConstantTrait for RivexErrorCode {
    fn kind(&self) -> &'static str {
        "RivexErrorCode"
    }
}

// ---------------------------------------------------------------------------
// RivexIRegexConstant — base utility
// ---------------------------------------------------------------------------

/// Base regex utility class.
///
/// Provides `compile_patterns` — turns a list of pattern strings into a list
/// of `RustRegex` instances, pre-compiled in Rust for reuse.
///
/// Example::
///
///     from rivex_core import RivexIRegexConstant, RustRegex
///     patterns = RivexIRegexConstant.compile_patterns([r"\d+", r"[a-z]+"])
///     print(patterns[0].is_match("123"))  # True
#[pyclass(name = "RivexIRegexConstant")]
pub struct RivexIRegexConstant;

#[pymethods]
impl RivexIRegexConstant {
    /// Compile a list of regex pattern strings into `RustRegex` objects.
    ///
    /// Args:
    ///     patterns: List of regex pattern strings.
    ///
    /// Returns:
    ///     list[RustRegex]: Pre-compiled regex objects ready for `is_match` / `find`.
    ///
    /// Raises:
    ///     ValueError: If any pattern is invalid.
    #[staticmethod]
    fn compile_patterns(py: Python<'_>, patterns: Vec<String>) -> PyResult<PyObject> {
        use crate::re::RustRegex as PyRustRegex;
        let list = PyList::empty_bound(py);
        for p in patterns {
            let inner = Regex::new(&p)
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
            let obj = PyRustRegex { inner, pattern: p };
            list.append(Py::new(py, obj)?)?;
        }
        Ok(list.into())
    }

    fn __repr__(&self) -> &'static str {
        "RivexIRegexConstant"
    }
}

impl ConstantTrait for RivexIRegexConstant {
    fn kind(&self) -> &'static str {
        "RivexIRegexConstant"
    }
}

// ---------------------------------------------------------------------------
// RivexSecurityKeyRegex
// ---------------------------------------------------------------------------

/// Regex patterns for detecting API keys, secrets, and tokens.
///
/// Uses `RegexSet` internally — all patterns are matched in a single pass
/// for maximum throughput.
///
/// Example::
///
///     from rivex_core import RivexSecurityKeyRegex
///     print(RivexSecurityKeyRegex.is_sensitive_key("api_key"))   # True
///     print(RivexSecurityKeyRegex.matches_value("sk_live_abc123xyz789abc456"))  # True
///     print(RivexSecurityKeyRegex.default_key_names())           # [r"^.*(api_key|…"]
#[pyclass(name = "RivexSecurityKeyRegex")]
pub struct RivexSecurityKeyRegex;

#[pymethods]
impl RivexSecurityKeyRegex {
    /// True if `name` looks like a parameter that carries a secret.
    #[staticmethod]
    fn is_sensitive_key(name: &str) -> bool {
        SECURITY_KEY_NAMES.is_match(name)
    }

    /// True if `value` matches one of the known secret value patterns.
    #[staticmethod]
    fn matches_value(value: &str) -> bool {
        SECURITY_VALUE_PATTERNS.is_match(value)
    }

    /// Return the raw key-name pattern strings.
    #[staticmethod]
    fn default_key_names() -> Vec<&'static str> {
        vec![
            r"(?i)^.*(api_key|apikey|secret|secret_key|access_token|auth_token|private_key|password|bearer_token).*$",
        ]
    }

    /// Return the raw value pattern strings.
    #[staticmethod]
    fn default_value_patterns() -> Vec<&'static str> {
        vec![
            r"^sk_live_[a-zA-Z0-9]{16,}$",
            r"^sk_test_[a-zA-Z0-9]{16,}$",
            r"^vx_secret_[a-zA-Z0-9]{16,}$",
            r"^ghp_[a-zA-Z0-9]{20,}$",
            r"^eyJ[a-zA-Z0-9_-]{10,}\.[a-zA-Z0-9_-]{10,}\.[a-zA-Z0-9_-]{10,}$",
        ]
    }

    fn __repr__(&self) -> &'static str {
        "RivexSecurityKeyRegex"
    }
}

impl ConstantTrait for RivexSecurityKeyRegex {
    fn kind(&self) -> &'static str {
        "RivexSecurityKeyRegex"
    }
}

// ---------------------------------------------------------------------------
// RivexPiiRegex
// ---------------------------------------------------------------------------

/// Regex patterns for detecting personally identifiable information (PII).
///
/// Example::
///
///     from rivex_core import RivexPiiRegex
///     print(RivexPiiRegex.is_ssn("123-45-6789"))   # True
///     print(RivexPiiRegex.is_card("4111111111111111"))  # True (16 digits)
#[pyclass(name = "RivexPiiRegex")]
pub struct RivexPiiRegex;

#[pymethods]
impl RivexPiiRegex {
    /// Raw SSN pattern string.
    #[classattr]
    const SSN_PATTERN: &'static str = r"^\d{3}-\d{2}-\d{4}$";

    /// Raw credit/debit card number pattern string.
    #[classattr]
    const CARD_PATTERN: &'static str = r"^\d{13,19}$";

    /// True if `value` matches the US SSN format (NNN-NN-NNNN).
    #[staticmethod]
    fn is_ssn(value: &str) -> bool {
        SSN_RE.is_match(value)
    }

    /// True if `value` looks like a card number (13–19 consecutive digits).
    #[staticmethod]
    fn is_card(value: &str) -> bool {
        CARD_RE.is_match(value)
    }

    fn __repr__(&self) -> &'static str {
        "RivexPiiRegex"
    }
}

impl ConstantTrait for RivexPiiRegex {
    fn kind(&self) -> &'static str {
        "RivexPiiRegex"
    }
}

// ---------------------------------------------------------------------------
// RivexInjectionRegex
// ---------------------------------------------------------------------------

/// Regex patterns for detecting XSS and SQL injection attempts.
///
/// Patterns are case-insensitive and anchored to the full string.
///
/// Example::
///
///     from rivex_core import RivexInjectionRegex
///     print(RivexInjectionRegex.has_xss("<script>alert(1)</script>"))  # True
///     print(RivexInjectionRegex.has_sqli("1; DROP TABLE users--"))     # True
#[pyclass(name = "RivexInjectionRegex")]
pub struct RivexInjectionRegex;

#[pymethods]
impl RivexInjectionRegex {
    /// Raw XSS detection pattern string.
    #[classattr]
    const XSS_PATTERN: &'static str =
        r"(?i)^.*(<script|javascript:|onload=|onerror=|<iframe|<img).*$";

    /// Raw SQL injection detection pattern string.
    #[classattr]
    const SQLI_PATTERN: &'static str =
        r"(?i)^.*(UNION\s+SELECT|DROP\s+TABLE|ALTER\s+TABLE|DELETE\s+FROM|--|/\*).*$";

    /// True if `value` contains an XSS marker.
    #[staticmethod]
    fn has_xss(value: &str) -> bool {
        XSS_RE.is_match(value)
    }

    /// True if `value` contains a SQL injection marker.
    #[staticmethod]
    fn has_sqli(value: &str) -> bool {
        SQLI_RE.is_match(value)
    }

    fn __repr__(&self) -> &'static str {
        "RivexInjectionRegex"
    }
}

impl ConstantTrait for RivexInjectionRegex {
    fn kind(&self) -> &'static str {
        "RivexInjectionRegex"
    }
}

// ---------------------------------------------------------------------------
// Module registration
// ---------------------------------------------------------------------------

/// Register all constant classes with the `rivex_core` Python module.
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<RivexHTTPMethod>()?;
    m.add_class::<RivexMediaType>()?;
    m.add_class::<RivexHeader>()?;
    m.add_class::<RivexErrorCode>()?;
    m.add_class::<RivexIRegexConstant>()?;
    m.add_class::<RivexSecurityKeyRegex>()?;
    m.add_class::<RivexPiiRegex>()?;
    m.add_class::<RivexInjectionRegex>()?;
    m.add_class::<HashAlgorithm>()?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Unit tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_http_method_parse() {
        assert_eq!(RivexHTTPMethod::parse("get"), Some("GET"));
        assert_eq!(RivexHTTPMethod::parse("DELETE"), Some("DELETE"));
        assert_eq!(RivexHTTPMethod::parse("query"), Some("QUERY"));
        assert_eq!(RivexHTTPMethod::parse("TRACE"), Some("TRACE"));
        assert_eq!(RivexHTTPMethod::parse("CONNECT"), Some("CONNECT"));
        assert_eq!(RivexHTTPMethod::parse("UNKNOWN"), None);
    }

    #[test]
    fn test_http_method_is_mutating() {
        assert!(RivexHTTPMethod::is_mutating("POST"));
        assert!(RivexHTTPMethod::is_mutating("DELETE"));
        assert!(!RivexHTTPMethod::is_mutating("GET"));
        assert!(!RivexHTTPMethod::is_mutating("HEAD"));
        // QUERY is safe/idempotent — must NOT be mutating
        assert!(!RivexHTTPMethod::is_mutating("QUERY"));
        // TRACE and CONNECT are not body-carrying in normal usage
        assert!(!RivexHTTPMethod::is_mutating("TRACE"));
        assert!(!RivexHTTPMethod::is_mutating("CONNECT"));
    }

    #[test]
    fn test_media_type_is_body() {
        assert!(RivexMediaType::is_body_type("application/json"));
        assert!(RivexMediaType::is_body_type("multipart/form-data"));
        assert!(!RivexMediaType::is_body_type("text/event-stream"));
    }

    #[test]
    fn test_security_key_names() {
        assert!(RivexSecurityKeyRegex::is_sensitive_key("api_key"));
        assert!(RivexSecurityKeyRegex::is_sensitive_key("user_password"));
        assert!(RivexSecurityKeyRegex::is_sensitive_key("bearer_token"));
        assert!(!RivexSecurityKeyRegex::is_sensitive_key("user_name"));
        assert!(!RivexSecurityKeyRegex::is_sensitive_key("email"));
    }

    #[test]
    fn test_security_value_patterns() {
        assert!(RivexSecurityKeyRegex::matches_value("sk_live_abcdefghijklmnop"));
        assert!(RivexSecurityKeyRegex::matches_value("sk_test_abcdefghijklmnop"));
        assert!(RivexSecurityKeyRegex::matches_value("vx_secret_abcdefghijklmnop"));
        assert!(RivexSecurityKeyRegex::matches_value(
            "ghp_abcdefghijklmnopqrstu"
        ));
        // JWT-shaped value (three base64url segments)
        assert!(RivexSecurityKeyRegex::matches_value(
            "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiJ1c2VyMSJ9.abcdefghijklmnopqrstuvwx"
        ));
        assert!(!RivexSecurityKeyRegex::matches_value("hello_world"));
    }

    #[test]
    fn test_pii_ssn() {
        assert!(RivexPiiRegex::is_ssn("123-45-6789"));
        assert!(!RivexPiiRegex::is_ssn("123456789"));
        assert!(!RivexPiiRegex::is_ssn("12-345-6789"));
    }

    #[test]
    fn test_pii_card() {
        assert!(RivexPiiRegex::is_card("4111111111111111")); // 16 digits
        assert!(RivexPiiRegex::is_card("4111111111111")); // 13 digits
        assert!(!RivexPiiRegex::is_card("411111111111")); // 12 digits — too short
        assert!(!RivexPiiRegex::is_card("41111111111111111111")); // 20 digits — too long
        assert!(!RivexPiiRegex::is_card("4111-1111-1111-1111")); // dashes not allowed
    }

    #[test]
    fn test_xss() {
        assert!(RivexInjectionRegex::has_xss("<script>alert(1)</script>"));
        assert!(RivexInjectionRegex::has_xss("javascript:alert(1)"));
        assert!(RivexInjectionRegex::has_xss("<img src=x onerror=alert(1)>"));
        assert!(!RivexInjectionRegex::has_xss("hello world"));
    }

    #[test]
    fn test_sqli() {
        assert!(RivexInjectionRegex::has_sqli("1 UNION SELECT * FROM users"));
        assert!(RivexInjectionRegex::has_sqli("'; DROP TABLE orders--"));
        assert!(RivexInjectionRegex::has_sqli("/* comment */ SELECT 1"));
        assert!(!RivexInjectionRegex::has_sqli("hello world"));
    }

    #[test]
    fn test_error_code_values() {
        assert_eq!(RivexErrorCode::CODE_UNSUPPORTED_MEDIA_TYPE, "UNSUPPORTED_MEDIA_TYPE");
        assert_eq!(RivexErrorCode::CODE_PAYLOAD_TOO_LARGE, "PAYLOAD_TOO_LARGE");
        assert_eq!(RivexErrorCode::CODE_PROHIBITED_ID_PARAMETER, "PROHIBITED_ID_PARAMETER");
        assert_eq!(RivexErrorCode::CODE_MALICIOUS_INPUT_DETECTED, "MALICIOUS_INPUT_DETECTED");
        assert_eq!(RivexErrorCode::STATUS_PAYLOAD_TOO_LARGE, 413);
        assert_eq!(RivexErrorCode::STATUS_UNSUPPORTED_MEDIA_TYPE, 415);
    }
}
