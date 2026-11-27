//! HTTP exception abstraction.

use std::fmt;

use http::StatusCode;

use rivex_http::Response;

/// Core exception payload. Each concrete exception type (see
/// the sibling modules) wraps a `BaseException` and may set the
/// `key` / `code` / `api_status` defaults via its `new()`
/// constructor. `BaseException` implements [`HTTPExceptionTrait`]
/// directly so the umbrella trait is satisfied without needing
/// a wrapper type.
#[derive(Clone, Debug)]
pub struct BaseException {
    pub message: String,
    pub key: Option<String>,
    pub code: Option<String>,
    pub api_status: Option<String>,
    pub http_status: u16,
}

impl BaseException {
    /// Build a new base exception with the given HTTP status and
    /// message. `key` / `code` / `api_status` are unset by
    /// default — concrete exception types set them in their
    /// `new()` wrappers.
    pub fn new(http_status: u16, message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            key: None,
            code: None,
            api_status: None,
            http_status,
        }
    }

    pub fn with_key(mut self, k: impl Into<String>) -> Self {
        self.key = Some(k.into());
        self
    }
    pub fn with_code(mut self, c: impl Into<String>) -> Self {
        self.code = Some(c.into());
        self
    }
    pub fn with_api_status(mut self, s: impl Into<String>) -> Self {
        self.api_status = Some(s.into());
        self
    }

    /// Convenience: convert `http_status` back to a `StatusCode`.
    pub fn status_code(&self) -> StatusCode {
        StatusCode::from_u16(self.http_status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR)
    }

    /// Render this exception as a JSON `Response` with the
    /// standard Rivex error envelope.
    pub fn to_response(&self) -> Response {
        use http::header;
        let body = serde_json::json!({
            "transactionUrn": rivex_http::mint_urn(),
            "referenceUrn": "",
            "status": self.api_status.clone().unwrap_or_else(|| "FAILURE".into()),
            "responseMessage": self.message,
            "responseKey": self.key.clone().unwrap_or_default(),
            "timestamp": rivex_http::iso8601_now(),
            "data": serde_json::Value::Null,
        });
        let mut resp = Response::new(self.status_code()).with_json(&body);
        resp.headers.insert(
            header::CONTENT_TYPE,
            http::HeaderValue::from_static("application/json"),
        );
        resp
    }
}

impl fmt::Display for BaseException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {:?}", self.http_status, self.message)
    }
}

impl std::error::Error for BaseException {}

/// Umbrella trait every HTTP exception satisfies. `BaseException`
/// implements it directly, and every typed exception that wraps
/// a `BaseException` satisfies it via the blanket impl below
/// keyed on [`HttpExceptionBase`].
pub trait HTTPExceptionTrait: std::error::Error + Send + Sync {
    fn message(&self) -> &str;
    fn key(&self) -> Option<&str>;
    fn code(&self) -> Option<&str>;
    fn api_status(&self) -> Option<&str>;
    fn http_status(&self) -> u16;
    fn to_response(&self) -> Response;
}

impl HTTPExceptionTrait for BaseException {
    fn message(&self) -> &str { &self.message }
    fn key(&self) -> Option<&str> { self.key.as_deref() }
    fn code(&self) -> Option<&str> { self.code.as_deref() }
    fn api_status(&self) -> Option<&str> { self.api_status.as_deref() }
    fn http_status(&self) -> u16 { self.http_status }
    fn to_response(&self) -> Response { BaseException::to_response(self) }
}

/// Blanket impl: every typed exception that wraps a
/// `BaseException` automatically satisfies `HTTPExceptionTrait`
/// by delegating to the inner payload.
impl<T: HttpExceptionBase> HTTPExceptionTrait for T {
    fn message(&self) -> &str { self.base().message.as_str() }
    fn key(&self) -> Option<&str> { self.base().key.as_deref() }
    fn code(&self) -> Option<&str> { self.base().code.as_deref() }
    fn api_status(&self) -> Option<&str> { self.base().api_status.as_deref() }
    fn http_status(&self) -> u16 { self.base().http_status }
    fn to_response(&self) -> Response { self.base().to_response() }
}

/// Marker trait for the typed exceptions. Each concrete type
/// implements this by exposing the inner `BaseException` via
/// `base()`.
pub trait HttpExceptionBase {
    fn base(&self) -> &BaseException;
}
