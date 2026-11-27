//! Request validation middleware.
//!
//! Enforces request-shape invariants that are usually wrong rather
//! than application-specific:
//!
//! - **Content-Type allow-list** for mutating methods (POST/PUT/PATCH
//!   /DELETE). An empty body bypasses the check; non-empty bodies
//!   whose Content-Type is missing or outside the allow-list are
//!   rejected with `415 Unsupported Media Type`.
//! - **Required headers** — every request must carry every header
//!   the user declared as required. Missing headers => `400`.
//! - **Body size limit** — request bodies larger than `max_body_size`
//!   are rejected with `413 Payload Too Large`. This complements
//!   the more granular Tier 1 `security::BodyLimitMiddleware`:
//!   the difference is that this middleware emits a `415`/`400`/
//!   `413` directly without per-handler opt-in, while the Tier 1
//!   one is part of the broader security bundle.

use crate::abstraction::MiddlewareTrait;
use crate::pipeline::{Middleware, Next};
use crate::request::RequestMiddlewareTrait;
use rivex_constant::{
    status_from_code, ContentType, RequestHeader, RequestMethod, ResponseStatusCode,
};
use rivex_http::{BoxFuture, HeaderValue, Request, Response, StatusCode};
use std::collections::HashSet;

#[derive(Clone, Debug)]
pub struct RequestValidationConfig {
    /// Content-Type values accepted on mutating requests
    /// (case-insensitive). Empty set means allow any.
    pub allowed_content_types: HashSet<String>,
    /// Methods considered mutating for the Content-Type gate.
    pub mutating_methods: HashSet<http::Method>,
    /// Headers every request MUST carry (case-insensitive name).
    pub required_headers: HashSet<String>,
    /// Maximum request body size in bytes. `None` => no limit.
    pub max_body_size: Option<usize>,
}

impl Default for RequestValidationConfig {
    fn default() -> Self {
        let mut mutating: HashSet<http::Method> = HashSet::new();
        for m in [
            RequestMethod::POST,
            RequestMethod::PUT,
            RequestMethod::PATCH,
            RequestMethod::DELETE,
        ] {
            if let Some(method) = RequestMethod::parse(m) {
                mutating.insert(method);
            }
        }
        let mut content_types: HashSet<String> = HashSet::new();
        for c in ContentType::DEFAULT_MUTATING_ALLOW_LIST {
            content_types.insert((*c).to_string());
        }
        Self {
            allowed_content_types: content_types,
            mutating_methods: mutating,
            required_headers: HashSet::new(),
            max_body_size: None,
        }
    }
}

#[derive(Clone)]
pub struct RequestValidationMiddleware {
    config: RequestValidationConfig,
}

impl RequestValidationMiddleware {
    pub fn new() -> Self {
        Self {
            config: RequestValidationConfig::default(),
        }
    }

    pub fn with_config(config: RequestValidationConfig) -> Self {
        Self { config }
    }

    fn violation(&self, status: StatusCode, detail: &str) -> Response {
        let mut resp = Response::new(status);
        resp.body = detail.as_bytes().to_vec().into();
        resp.headers.insert(
            RequestHeader::CONTENT_TYPE,
            HeaderValue::from_static("text/plain; charset=utf-8"),
        );
        resp
    }
}

impl Default for RequestValidationMiddleware {
    fn default() -> Self {
        Self::new()
    }
}

impl RequestMiddlewareTrait for RequestValidationMiddleware {}

impl MiddlewareTrait for RequestValidationMiddleware {
    fn middleware_kind(&self) -> &'static str {
        "request_validation"
    }
}

impl Middleware for RequestValidationMiddleware {
    fn process<'a>(
        &'a self,
        request: Request,
        next: Next<'a>,
    ) -> BoxFuture<'a, Response> {
        // Run all three gates eagerly (synchronously) so the only
        // `async` work we hand back is either the inner chain or a
        // ready-made short-circuit response. This keeps the middleware
        // cheap for the common case while keeping error paths
        // allocation-free beyond the response itself.

        // 1. Required headers
        for name in &self.config.required_headers {
            if !request
                .headers
                .iter()
                .any(|(k, _)| k.as_str().eq_ignore_ascii_case(name))
            {
                let detail = format!("Missing required header: {name}");
                let resp = self.violation(status_from_code(ResponseStatusCode::BAD_REQUEST), &detail);
                return Box::pin(async move { resp });
            }
        }

        // 2. Body size
        if let Some(limit) = self.config.max_body_size {
            if request.body.len() > limit {
                let detail = format!(
                    "Request body too large: {} > {} bytes",
                    request.body.len(),
                    limit
                );
                let resp =
                    self.violation(status_from_code(ResponseStatusCode::PAYLOAD_TOO_LARGE), &detail);
                return Box::pin(async move { resp });
            }
        }

        // 3. Content-Type on mutating methods with non-empty body
        let is_mutating = self.config.mutating_methods.contains(&request.method);
        let has_body = !request.body.is_empty();
        if is_mutating && has_body && !self.config.allowed_content_types.is_empty() {
            let ct = request
                .headers
                .get(RequestHeader::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .unwrap_or("");
            // Strip parameters (e.g. "; charset=utf-8").
            let ct_bare = ct.split(';').next().unwrap_or("").trim();
            let ct_bare_lower = ct_bare.to_ascii_lowercase();
            let allowed = self
                .config
                .allowed_content_types
                .iter()
                .any(|allowed| allowed.eq_ignore_ascii_case(&ct_bare_lower));
            if !allowed {
                let detail = format!(
                    "Unsupported media type: {ct_bare} (allowed: {})",
                    self.config
                        .allowed_content_types
                        .iter()
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(", ")
                );
                let resp = self.violation(
                    status_from_code(ResponseStatusCode::UNSUPPORTED_MEDIA_TYPE),
                    &detail,
                );
                return Box::pin(async move { resp });
            }
        }

        Box::pin(async move { next.run(request).await })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pipeline::Next;
    use http::HeaderMap;
    use rivex_http::{Bytes, Method, Request, Response, StatusCode, URI};

    fn make_request(method: Method, body: Bytes, headers: HeaderMap) -> Request {
        Request::new(method, URI::from_static("/test"), headers, body)
    }

    fn endpoint(
    ) -> impl Fn(Request) -> rivex_http::BoxFuture<'static, Response> + Send + Sync {
        |_| Box::pin(async { Response::new(StatusCode::OK) })
    }

    #[test]
    fn default_config_mutating_methods_match() {
        let c = RequestValidationConfig::default();
        assert!(c.mutating_methods.contains(&http::Method::POST));
        assert!(c.mutating_methods.contains(&http::Method::PUT));
        assert!(c.mutating_methods.contains(&http::Method::PATCH));
        assert!(c.mutating_methods.contains(&http::Method::DELETE));
        assert!(!c.mutating_methods.contains(&http::Method::GET));
    }

    #[tokio::test]
    async fn allows_get_without_content_type() {
        let mw = RequestValidationMiddleware::new();
        let req = make_request(Method::GET, Bytes::new(), HeaderMap::new());
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;
        assert_eq!(resp.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn rejects_post_with_disallowed_content_type() {
        let mw = RequestValidationMiddleware::new();
        let mut h = HeaderMap::new();
        h.insert(
            RequestHeader::CONTENT_TYPE,
            HeaderValue::from_static("text/xml"),
        );
        let req = make_request(Method::POST, Bytes::from_static(b"<x/>"), h);
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;
        assert_eq!(resp.status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
    }

    #[tokio::test]
    async fn accepts_post_with_charset_suffix() {
        let mw = RequestValidationMiddleware::new();
        let mut h = HeaderMap::new();
        h.insert(
            RequestHeader::CONTENT_TYPE,
            HeaderValue::from_static("application/json; charset=utf-8"),
        );
        let req = make_request(Method::POST, Bytes::from_static(b"{}"), h);
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;
        assert_eq!(resp.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn post_with_empty_body_skips_content_type_check() {
        let mw = RequestValidationMiddleware::new();
        let req = make_request(Method::POST, Bytes::new(), HeaderMap::new());
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;
        assert_eq!(resp.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn body_size_limit_enforced() {
        let mut cfg = RequestValidationConfig::default();
        cfg.max_body_size = Some(4);
        let mw = RequestValidationMiddleware::with_config(cfg);
        let req = make_request(
            Method::POST,
            Bytes::from_static(b"{\"too\":\"big\"}"),
            HeaderMap::new(),
        );
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;
        assert_eq!(resp.status, StatusCode::PAYLOAD_TOO_LARGE);
    }

    #[tokio::test]
    async fn required_headers_enforced() {
        let mut cfg = RequestValidationConfig::default();
        cfg.required_headers.insert("X-API-Key".to_string());
        let mw = RequestValidationMiddleware::with_config(cfg);
        let req = make_request(Method::GET, Bytes::new(), HeaderMap::new());
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;
        assert_eq!(resp.status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn required_headers_pass_when_present() {
        let mut cfg = RequestValidationConfig::default();
        cfg.required_headers.insert("X-API-Key".to_string());
        let mw = RequestValidationMiddleware::with_config(cfg);
        let mut h = HeaderMap::new();
        h.insert("X-API-Key", HeaderValue::from_static("k"));
        let req = make_request(Method::GET, Bytes::new(), h);
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;
        assert_eq!(resp.status, StatusCode::OK);
    }
}
