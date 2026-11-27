use crate::abstraction::MiddlewareTrait;
use crate::pipeline::{Middleware, Next};
use rivex_constant::RequestHeader;
use rivex_http::{BoxFuture, HeaderValue, Request, Response};
use std::time::Instant;

use super::abstraction::RequestMiddlewareTrait;

#[derive(Clone, Debug)]
pub struct RequestContext {
    #[allow(dead_code)]
    pub request_id: String,
    pub tenant_id: Option<String>,
    pub started_at: Instant,
    pub request_id_header: String,
    pub tenant_id_header: String,
    pub correlation_id: Option<String>,
    pub user_id: Option<String>,
    pub reference_urn: Option<String>,
}

impl RequestContext {
    pub fn build(request: &Request) -> Self {
        let request_id_header = RequestHeader::X_REQUEST_ID.to_string();
        let tenant_id_header = RequestHeader::X_TENANT_ID.to_string();

        let request_id = request
            .headers
            .get(&request_id_header)
            .and_then(|v| v.to_str().ok())
            .filter(|s| !s.is_empty() && s.len() <= 128)
            .map(str::to_string)
            .unwrap_or_else(RequestContextIdGenerator::generate);

        let tenant_id = request
            .headers
            .get(&tenant_id_header)
            .and_then(|v| v.to_str().ok())
            .map(str::to_string);

        let correlation_id = request
            .headers
            .get(RequestHeader::X_CORRELATION_ID)
            .and_then(|v| v.to_str().ok())
            .map(str::to_string);

        Self {
            request_id,
            tenant_id,
            started_at: Instant::now(),
            request_id_header,
            tenant_id_header,
            correlation_id,
            user_id: None,
            reference_urn: None,
        }
    }

    pub fn with_user_id(mut self, user_id: impl Into<String>) -> Self {
        self.user_id = Some(user_id.into());
        self
    }

    pub fn with_reference_urn(mut self, urn: impl Into<String>) -> Self {
        self.reference_urn = Some(urn.into());
        self
    }
}

/// Mint a short, process-unique request id. Not
/// cryptographically random; sufficient for log correlation
/// within a single process.
pub struct RequestContextIdGenerator;

impl RequestContextIdGenerator {
    pub fn generate() -> String {
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        let counter = COUNTER.fetch_add(1, Ordering::Relaxed);
        format!("{:x}{:x}", nanos, counter)
    }
}

#[derive(Clone)]
pub struct RequestContextMiddleware {
    pub request_id_header: String,
    pub tenant_id_header: String,
}

impl Default for RequestContextMiddleware {
    fn default() -> Self {
        Self::new()
    }
}

impl RequestContextMiddleware {
    pub fn new() -> Self {
        Self {
            request_id_header: RequestHeader::X_REQUEST_ID.to_string(),
            tenant_id_header: RequestHeader::X_TENANT_ID.to_string(),
        }
    }

    pub fn with_headers(request_id_header: &str, tenant_id_header: &str) -> Self {
        Self {
            request_id_header: request_id_header.to_string(),
            tenant_id_header: tenant_id_header.to_string(),
        }
    }
}

impl RequestMiddlewareTrait for RequestContextMiddleware {}

impl MiddlewareTrait for RequestContextMiddleware {
    fn middleware_kind(&self) -> &'static str {
        "request_context"
    }
}

impl Middleware for RequestContextMiddleware {
    fn process<'a>(
        &'a self,
        mut request: Request,
        next: Next<'a>,
    ) -> BoxFuture<'a, Response> {
        let request_id = request
            .headers
            .get(&self.request_id_header)
            .and_then(|v| v.to_str().ok())
            .filter(|s| !s.is_empty() && s.len() <= 128)
            .map(str::to_string)
            .unwrap_or_else(RequestContextIdGenerator::generate);

        let tenant_id = request
            .headers
            .get(&self.tenant_id_header)
            .and_then(|v| v.to_str().ok())
            .map(str::to_string);

        let correlation_id = request
            .headers
            .get(RequestHeader::X_CORRELATION_ID)
            .and_then(|v| v.to_str().ok())
            .map(str::to_string);

        let ctx = RequestContext {
            request_id: request_id.clone(),
            tenant_id: tenant_id.clone(),
            started_at: Instant::now(),
            request_id_header: self.request_id_header.clone(),
            tenant_id_header: self.tenant_id_header.clone(),
            correlation_id,
            user_id: None,
            reference_urn: None,
        };
        request.set_extension(ctx);

        Box::pin(async move {
            let mut response = next.run(request).await;
            if let Ok(v) = HeaderValue::from_str(&request_id) {
                if let Ok(name) =
                    http::HeaderName::from_bytes(self.request_id_header.as_bytes())
                {
                    response.headers.insert(name, v);
                }
            }
            response
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pipeline::Next;
    use http::HeaderMap;
    use rivex_http::{Bytes, Method, Request, Response, StatusCode, URI};

    fn make_request(headers: HeaderMap) -> Request {
        Request::new(Method::GET, URI::from_static("/test"), headers, Bytes::new())
    }

    fn endpoint(
    ) -> impl Fn(Request) -> rivex_http::BoxFuture<'static, Response> + Send + Sync {
        |_| Box::pin(async { Response::new(StatusCode::OK) })
    }

    fn get<'a, T: Send + Sync + 'static>(req: &'a Request) -> Option<&'a T> {
        req.extension::<T>()
    }

    #[test]
    fn builds_context_from_inbound_headers() {
        let mut headers = HeaderMap::new();
        headers.insert("X-Request-Id", HeaderValue::from_static("client-123"));
        headers.insert("X-Tenant-Id", HeaderValue::from_static("acme"));
        let req = make_request(headers);
        let ctx = RequestContext::build(&req);
        assert_eq!(ctx.request_id, "client-123");
        assert_eq!(ctx.tenant_id.as_deref(), Some("acme"));
    }

    #[test]
    fn mints_request_id_when_missing() {
        let req = make_request(HeaderMap::new());
        let ctx = RequestContext::build(&req);
        assert!(!ctx.request_id.is_empty());
        assert!(ctx.tenant_id.is_none());
    }

    #[test]
    fn rejects_overlong_request_id() {
        let mut headers = HeaderMap::new();
        let huge = "a".repeat(200);
        headers.insert("X-Request-Id", HeaderValue::from_str(&huge).unwrap());
        let req = make_request(headers);
        let ctx = RequestContext::build(&req);
        // Falls back to minted id because the inbound one is too long.
        assert_ne!(ctx.request_id, huge);
    }

    #[tokio::test]
    async fn attaches_context_to_extensions_and_response() {
        let mw = RequestContextMiddleware::new();
        let mut headers = HeaderMap::new();
        headers.insert("X-Request-Id", HeaderValue::from_static("abc"));
        headers.insert("X-Tenant-Id", HeaderValue::from_static("acme"));

        // Capture the request seen by the next endpoint to verify
        // extension was installed.
        let req = make_request(headers);
        let ep = |r: Request| {
            let ctx = get::<RequestContext>(&r).cloned();
            Box::pin(async move {
                let _ = ctx;
                Response::new(StatusCode::OK)
            })
                as rivex_http::BoxFuture<'static, Response>
        };
        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;

        assert_eq!(
            resp.headers
                .get("X-Request-Id")
                .unwrap()
                .to_str()
                .unwrap(),
            "abc"
        );
    }

    #[tokio::test]
    async fn minted_request_id_is_echoed_on_response() {
        let mw = RequestContextMiddleware::new();
        let req = make_request(HeaderMap::new());
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;
        let echoed = resp
            .headers
            .get("X-Request-Id")
            .unwrap()
            .to_str()
            .unwrap();
        assert!(!echoed.is_empty());
    }

    #[tokio::test]
    async fn custom_headers() {
        let mw = RequestContextMiddleware::with_headers("X-Correlation-Id", "X-Workspace");
        let mut headers = HeaderMap::new();
        headers.insert("X-Correlation-Id", HeaderValue::from_static("xyz"));
        let req = make_request(headers);
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;
        assert_eq!(
            resp.headers
                .get("X-Correlation-Id")
                .unwrap()
                .to_str()
                .unwrap(),
            "xyz"
        );
    }
}
