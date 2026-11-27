//! ETag middleware.
//!
//! Computes a weak (or strong) ETag from the response body and
//! returns `304 Not Modified` when the request's `If-None-Match`
//! matches. Always emits the ETag header so subsequent requests
//! can use the conditional path.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use crate::abstraction::MiddlewareTrait;
use crate::pipeline::{Middleware, Next};
use rivex_http::{BoxFuture, Bytes, HeaderValue, Request, Response, StatusCode};

/// Trait for ETag middleware components.
pub trait EtagMiddlewareTrait: MiddlewareTrait {
    /// Identifies the ETag strength (`weak`, `strong`).
    fn etag_kind(&self) -> &'static str;
}

/// Middleware that stamps the response with a hash-based ETag
/// and short-circuits with `304 Not Modified` when the client's
/// `If-None-Match` matches.
pub struct EtagMiddleware {
    /// `true` (default) ⇒ weak ETags (`W/"<hash>"`). Use `strong`
    /// for byte-for-byte content equality.
    weak: bool,
}

impl Default for EtagMiddleware {
    fn default() -> Self {
        Self::new()
    }
}

impl EtagMiddleware {
    /// Build a weak-ETag middleware.
    pub fn new() -> Self {
        Self { weak: true }
    }

    /// Build a strong-ETag middleware.
    pub fn strong() -> Self {
        Self { weak: false }
    }
}

impl MiddlewareTrait for EtagMiddleware {
    fn middleware_kind(&self) -> &'static str {
        "etag"
    }
}

impl EtagMiddlewareTrait for EtagMiddleware {
    fn etag_kind(&self) -> &'static str {
        if self.weak { "weak" } else { "strong" }
    }
}

impl Middleware for EtagMiddleware {
    fn process<'a>(
        &'a self,
        request: Request,
        next: Next<'a>,
    ) -> BoxFuture<'a, Response> {
        let if_none_match = request.header("if-none-match").map(str::to_string);
        Box::pin(async move {
            let mut response = next.run(request).await;
            let status = response.status.as_u16();
            // ETag is meaningful for cacheable 2xx bodies.
            if !(200..300).contains(&status) || status == 204 || status == 206 {
                return response;
            }
            let etag = compute_etag(&response.body, self.weak);
            if let Some(prev) = &if_none_match {
                if if_none_match_matches(prev, &etag) {
                    response.status = StatusCode::NOT_MODIFIED;
                    response.body = Bytes::new();
                    response.headers.remove(http::header::CONTENT_LENGTH);
                }
            }
            if let Ok(v) = HeaderValue::from_str(&etag) {
                response.headers.insert(http::header::ETAG, v);
            }
            response
        })
    }
}

fn compute_etag(body: &Bytes, weak: bool) -> String {
    let mut hasher = DefaultHasher::new();
    body.hash(&mut hasher);
    let digest = hasher.finish();
    if weak {
        format!("W/\"{:x}\"", digest)
    } else {
        format!("\"{:x}\"", digest)
    }
}

/// Compare an `If-None-Match` header value (RFC 7232 §3.2) to the
/// freshly-computed ETag. The wildcard `*` matches any current
/// representation.
fn if_none_match_matches(header: &str, current: &str) -> bool {
    for tag in header.split(',').map(str::trim) {
        if tag == "*" {
            return true;
        }
        if tag.eq_ignore_ascii_case(current) {
            return true;
        }
        // Weak comparison: a weak ETag matches any weak ETag with
        // the same opaque-tag value (RFC 7232 §2.3.2).
        if let (Some(cur), Some(other)) = (strip_w(tag), strip_w(current)) {
            if cur.eq_ignore_ascii_case(&other) {
                return true;
            }
        }
    }
    false
}

fn strip_w(tag: &str) -> Option<&str> {
    tag.strip_prefix("W/").or_else(|| tag.strip_prefix("w/"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pipeline::Next;
    use rivex_http::{Bytes, Method, Request, Response, StatusCode, URI};

    fn make_request(inm: Option<&str>) -> Request {
        let mut req = Request::new(
            Method::GET,
            URI::from_static("/test"),
            Default::default(),
            Bytes::new(),
        );
        if let Some(v) = inm {
            req.headers.insert("if-none-match", v.parse().unwrap());
        }
        req
    }

    fn endpoint() -> impl Fn(Request) -> BoxFuture<'static, Response> + Send + Sync {
        |_| Box::pin(async { Response::new(StatusCode::OK).with_body("hello") })
    }

    #[tokio::test]
    async fn stamps_etag_on_response() {
        let mw = EtagMiddleware::new();
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(make_request(None), next).await;
        let etag = resp.headers.get(http::header::ETAG).unwrap().to_str().unwrap();
        assert!(etag.starts_with("W/\"") && etag.ends_with("\""));
    }

    #[tokio::test]
    async fn returns_304_when_if_none_match_matches() {
        let mw = EtagMiddleware::new();
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(make_request(None), next).await;
        let etag = resp
            .headers
            .get(http::header::ETAG)
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();

        let next2 = Next::new(&[], &ep);
        let resp2 = mw.process(make_request(Some(&etag)), next2).await;
        assert_eq!(resp2.status, StatusCode::NOT_MODIFIED);
        assert!(resp2.body.is_empty());
    }

    #[tokio::test]
    async fn passes_through_when_if_none_match_misses() {
        let mw = EtagMiddleware::new();
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(make_request(Some("\"deadbeef\"")), next).await;
        assert_eq!(resp.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn wildcard_if_none_match_short_circuits() {
        let mw = EtagMiddleware::new();
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(make_request(Some("*")), next).await;
        assert_eq!(resp.status, StatusCode::NOT_MODIFIED);
    }

    #[test]
    fn strong_vs_weak_have_distinct_prefixes() {
        let body = Bytes::from_static(b"x");
        let weak = compute_etag(&body, true);
        let strong = compute_etag(&body, false);
        assert!(weak.starts_with("W/\""));
        assert!(strong.starts_with('"'));
        assert!(!strong.starts_with("W/\""));
    }
}
