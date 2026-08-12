use bytes::Bytes;
use http::{HeaderMap, HeaderName, HeaderValue, StatusCode};

pub struct RivexResponse {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: Bytes,
}

impl RivexResponse {
    pub fn new(status: StatusCode) -> Self {
        Self {
            status,
            headers: HeaderMap::new(),
            body: Bytes::new(),
        }
    }

    pub fn with_body(mut self, body: impl Into<Bytes>) -> Self {
        self.body = body.into();
        self
    }

    /// Convenience: serialise the value as JSON and set it as the
    /// body. No content-type header is set here — callers that
    /// want the client to parse it as JSON should also set
    /// ``content-type`` via ``headers_mut()``.
    pub fn with_json(mut self, value: &impl serde::Serialize) -> Self {
        let bytes = serde_json::to_vec(value).unwrap_or_else(|_| b"null".to_vec());
        self.body = Bytes::from(bytes);
        self
    }

    pub fn with_header(mut self, name: HeaderName, value: HeaderValue) -> Self {
        self.headers.insert(name, value);
        self
    }

    /// Mutable access to the header map. Useful for middleware
    /// that needs to inject headers after the response is built
    /// (e.g. `x-request-id`).
    pub fn headers_mut(&mut self) -> &mut HeaderMap {
        &mut self.headers
    }

    pub fn json(status: StatusCode, value: &impl serde::Serialize) -> Self {
        let body = serde_json::to_vec(value).unwrap_or_default();
        Self {
            status,
            headers: {
                let mut h = HeaderMap::new();
                h.insert(
                    http::header::CONTENT_TYPE,
                    HeaderValue::from_static("application/json"),
                );
                h
            },
            body: Bytes::from(body),
        }
    }

    pub fn text(status: StatusCode, text: &str) -> Self {
        Self {
            status,
            headers: {
                let mut h = HeaderMap::new();
                h.insert(
                    http::header::CONTENT_TYPE,
                    HeaderValue::from_static("text/plain; charset=utf-8"),
                );
                h
            },
            body: Bytes::copy_from_slice(text.as_bytes()),
        }
    }

    pub fn html(status: StatusCode, html: &str) -> Self {
        Self {
            status,
            headers: {
                let mut h = HeaderMap::new();
                h.insert(
                    http::header::CONTENT_TYPE,
                    HeaderValue::from_static("text/html; charset=utf-8"),
                );
                h
            },
            body: Bytes::copy_from_slice(html.as_bytes()),
        }
    }

    pub fn error(status: StatusCode, detail: &str) -> Self {
        // Escape special characters to produce valid JSON
        let escaped = detail
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
            .replace('\r', "\\r")
            .replace('\t', "\\t");
        let body = format!(r#"{{"detail":"{}"}}"#, escaped);
        Self {
            status,
            headers: {
                let mut h = HeaderMap::new();
                h.insert(
                    http::header::CONTENT_TYPE,
                    HeaderValue::from_static("application/json"),
                );
                h
            },
            body: Bytes::from(body),
        }
    }

    pub fn internal_error() -> Self {
        Self::error(StatusCode::INTERNAL_SERVER_ERROR, "Internal Server Error")
    }

    /// Serve a file from disk. Returns None if the file cannot be read.
    pub fn file(path: &std::path::Path, filename: Option<&str>) -> Option<Self> {
        let (body, mime, size) = crate::staticfile::read_file(path)?;
        let mut headers = HeaderMap::new();
        headers.insert(
            http::header::CONTENT_TYPE,
            HeaderValue::from_str(mime)
                .unwrap_or(HeaderValue::from_static("application/octet-stream")),
        );
        headers.insert(
            http::header::CONTENT_LENGTH,
            HeaderValue::from_str(&size.to_string()).unwrap(),
        );
        if let Some(name) = filename {
            if let Ok(val) = HeaderValue::from_str(&format!("attachment; filename=\"{}\"", name)) {
                headers.insert(http::header::CONTENT_DISPOSITION, val);
            }
        }
        Some(Self {
            status: StatusCode::OK,
            headers,
            body,
        })
    }

    pub fn redirect(status: StatusCode, url: &str) -> Self {
        let mut headers = HeaderMap::new();
        if let Ok(val) = HeaderValue::from_str(url) {
            headers.insert(http::header::LOCATION, val);
        }
        Self {
            status,
            headers,
            body: Bytes::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use http::StatusCode;

    #[test]
    fn test_new_response_status() {
        let resp = RivexResponse::new(StatusCode::OK);
        assert_eq!(resp.status, StatusCode::OK);
        assert!(resp.body.is_empty());
    }

    #[test]
    fn test_with_body() {
        let resp = RivexResponse::new(StatusCode::OK).with_body("hello");
        assert_eq!(resp.body.as_ref(), b"hello");
    }

    #[test]
    fn test_with_header() {
        let resp = RivexResponse::new(StatusCode::OK).with_header(
            HeaderName::from_static("x-request-id"),
            HeaderValue::from_static("abc-123"),
        );
        assert_eq!(resp.headers.get("x-request-id").unwrap(), "abc-123");
    }

    #[test]
    fn test_json_response() {
        let data = serde_json::json!({"key": "value"});
        let resp = RivexResponse::json(StatusCode::OK, &data);
        assert_eq!(resp.status, StatusCode::OK);
        assert_eq!(
            resp.headers.get("content-type").unwrap(),
            "application/json"
        );
        let body: serde_json::Value = serde_json::from_slice(&resp.body).unwrap();
        assert_eq!(body["key"], "value");
    }

    #[test]
    fn test_text_response() {
        let resp = RivexResponse::text(StatusCode::OK, "hello world");
        assert_eq!(resp.status, StatusCode::OK);
        assert_eq!(
            resp.headers.get("content-type").unwrap(),
            "text/plain; charset=utf-8"
        );
        assert_eq!(resp.body.as_ref(), b"hello world");
    }

    #[test]
    fn test_html_response() {
        let resp = RivexResponse::html(StatusCode::OK, "<h1>Hi</h1>");
        assert_eq!(resp.status, StatusCode::OK);
        assert_eq!(
            resp.headers.get("content-type").unwrap(),
            "text/html; charset=utf-8"
        );
        assert_eq!(resp.body.as_ref(), b"<h1>Hi</h1>");
    }

    #[test]
    fn test_error_response() {
        let resp = RivexResponse::error(StatusCode::NOT_FOUND, "Not Found");
        assert_eq!(resp.status, StatusCode::NOT_FOUND);
        let body_str = std::str::from_utf8(&resp.body).unwrap();
        assert_eq!(body_str, r#"{"detail":"Not Found"}"#);
    }

    #[test]
    fn test_error_escapes_quotes() {
        let resp = RivexResponse::error(StatusCode::BAD_REQUEST, r#"bad "input""#);
        let body_str = std::str::from_utf8(&resp.body).unwrap();
        assert_eq!(body_str, r#"{"detail":"bad \"input\""}"#);
    }

    #[test]
    fn test_error_escapes_backslash() {
        let resp = RivexResponse::error(StatusCode::BAD_REQUEST, r"path\to\file");
        let body_str = std::str::from_utf8(&resp.body).unwrap();
        assert_eq!(body_str, r#"{"detail":"path\\to\\file"}"#);
    }

    #[test]
    fn test_error_escapes_newlines() {
        let resp = RivexResponse::error(StatusCode::BAD_REQUEST, "line1\nline2\rline3");
        let body_str = std::str::from_utf8(&resp.body).unwrap();
        assert_eq!(body_str, r#"{"detail":"line1\nline2\rline3"}"#);
    }

    #[test]
    fn test_internal_error() {
        let resp = RivexResponse::internal_error();
        assert_eq!(resp.status, StatusCode::INTERNAL_SERVER_ERROR);
        let body_str = std::str::from_utf8(&resp.body).unwrap();
        assert!(body_str.contains("Internal Server Error"));
    }

    #[test]
    fn test_with_json_round_trip() {
        let resp = RivexResponse::new(StatusCode::OK)
            .with_json(&serde_json::json!({"hello": "world"}));
        let body_str = std::str::from_utf8(&resp.body).unwrap();
        assert!(body_str.contains("\"hello\":\"world\""));
    }
}

// ─── Free helpers ──────────────────────────────────────────────

/// Unix-seconds timestamp formatted as ``"1970-01-01T00:00:{secs}Z"``.
///
/// Used by the standardised response envelope to stamp every
/// outgoing payload with the same shape as lattice's
/// ``BaseResponseEnvelopeDTO.timestamp``. Avoid pulling in chrono;
/// callers that need RFC-3339 with calendar dates should
/// substitute `chrono`/``time`` at the consumer.
pub fn iso8601_now() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("1970-01-01T00:00:{secs}Z")
}
