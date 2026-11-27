use crate::abstraction::MiddlewareTrait;
use super::abstraction::SecurityMiddlewareTrait;
use crate::pipeline::{FutureBox, Middleware, Next};
use bytes::Bytes;
use rivex_constant::{ContentType, RequestHeader};
use rivex_http::{Request, Response};

/// XSS escaping — applies to responses with `Content-Type: text/html`.
///
/// When `auto_escape_html: true` the middleware walks the response
/// body and replaces `<`, `>`, `&`, `"`, `'` with their HTML
/// entity equivalents. JSON responses are **not** affected (they
/// carry `application/json` which is already safe). Set
/// `auto_escape_html: true` in `XSSConfig` to enable.
pub struct XSSEscapingMiddleware;

impl XSSEscapingMiddleware {
    pub fn new() -> Self {
        Self
    }
}

impl Default for XSSEscapingMiddleware {
    fn default() -> Self {
        Self::new()
    }
}

impl MiddlewareTrait for XSSEscapingMiddleware {
    fn middleware_kind(&self) -> &'static str {
        "security_xss"
    }
}

impl SecurityMiddlewareTrait for XSSEscapingMiddleware {
    fn security_kind(&self) -> &'static str {
        "xss"
    }
}

impl Middleware for XSSEscapingMiddleware {
    fn process<'a>(
        &'a self,
        request: Request,
        next: Next<'a>,
    ) -> FutureBox<'a, Response> {
        Box::pin(async move {
            let mut resp = next.run(request).await;
            let is_html = resp
                .headers
                .get(RequestHeader::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .map(|s| s.split(';').next().unwrap_or(s).trim() == ContentType::TEXT_HTML)
                .unwrap_or(false);
            if is_html {
                let escaped: Bytes = HtmlEscaper::escape(&resp.body).into();
                resp.body = escaped;
            }
            resp
        })
    }
}

/// HTML escape helper.
pub struct HtmlEscaper;

impl HtmlEscaper {
    /// Escape `<`, `>`, `&`, `"`, `'` in `input` to their HTML
    /// entity equivalents.
    pub fn escape(input: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(input.len());
        for &b in input {
            match b {
                b'<' => out.extend_from_slice(b"&lt;"),
                b'>' => out.extend_from_slice(b"&gt;"),
                b'&' => out.extend_from_slice(b"&amp;"),
                b'"' => out.extend_from_slice(b"&quot;"),
                b'\'' => out.extend_from_slice(b"&#x27;"),
                _ => out.push(b),
            }
        }
        out
    }
}
