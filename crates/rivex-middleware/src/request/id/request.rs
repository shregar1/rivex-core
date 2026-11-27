use super::abstraction::RequestIdMiddlewareTrait;
use crate::abstraction::MiddlewareTrait;
use crate::pipeline::{Middleware, Next};
use crate::request::RequestMiddlewareTrait;
use rivex_constant::RequestHeader;
use rivex_http::{BoxFuture, Request, Response};

/// Request identifier, read from the inbound ``X-Request-Id``
/// header or minted locally when it is missing / invalid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestId(pub String);

/// Mint a short, process-unique request id. Not
/// cryptographically random; sufficient for log correlation
/// within a single process.
pub struct RequestIdGenerator;

impl RequestIdGenerator {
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

/// Installs the ``RequestId`` extension. Inbound values longer
/// than 128 chars or empty are rejected in favour of a minted id.
pub struct RequestIdMiddleware {
    header: String,
}

impl Default for RequestIdMiddleware {
    fn default() -> Self {
        Self::new()
    }
}

impl RequestIdMiddleware {
    pub fn new() -> Self {
        Self {
            header: RequestHeader::X_REQUEST_ID.to_string(),
        }
    }

    pub fn with_header(name: &str) -> Self {
        Self {
            header: name.to_string(),
        }
    }
}

impl RequestMiddlewareTrait for RequestIdMiddleware {}

impl MiddlewareTrait for RequestIdMiddleware {
    fn middleware_kind(&self) -> &'static str {
        "request_id"
    }
}

impl RequestIdMiddlewareTrait for RequestIdMiddleware {
    fn inbound_header(&self) -> &str {
        &self.header
    }
}

impl Middleware for RequestIdMiddleware {
    fn process<'a>(
        &'a self,
        mut request: Request,
        next: Next<'a>,
    ) -> BoxFuture<'a, Response> {
        let request_id = request
            .headers
            .get(&self.header)
            .and_then(|v| v.to_str().ok())
            .filter(|s| !s.is_empty() && s.len() <= 128)
            .map(str::to_string)
            .unwrap_or_else(RequestIdGenerator::generate);

        request.set_extension(RequestId(request_id));

        Box::pin(async move { next.run(request).await })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pipeline::Next;
    use http::HeaderMap;
    use rivex_http::{Bytes, Method, Request, Response, StatusCode, URI};
    use std::sync::{Arc, Mutex};

    fn make_request(headers: HeaderMap) -> Request {
        Request::new(Method::GET, URI::from_static("/test"), headers, Bytes::new())
    }

    fn capture(
        out: Arc<Mutex<Option<String>>>,
    ) -> impl Fn(Request) -> rivex_http::BoxFuture<'static, Response> + Send + Sync {
        move |r: Request| {
            let seen = r.extension::<RequestId>().map(|rid| rid.0.clone());
            *out.lock().unwrap() = seen;
            Box::pin(async { Response::new(StatusCode::OK) })
                as rivex_http::BoxFuture<'static, Response>
        }
    }

    #[test]
    fn generate_is_unique_and_nonempty() {
        let a = RequestIdGenerator::generate();
        let b = RequestIdGenerator::generate();
        assert!(!a.is_empty());
        assert_ne!(a, b);
    }

    #[tokio::test]
    async fn uses_inbound_request_id() {
        let mw = RequestIdMiddleware::new();
        let mut headers = HeaderMap::new();
        headers.insert("X-Request-Id", "client-123".parse().unwrap());
        let out = Arc::new(Mutex::new(None));
        let ep = capture(out.clone());
        let next = Next::new(&[], &ep);
        mw.process(make_request(headers), next).await;
        assert_eq!(out.lock().unwrap().as_deref(), Some("client-123"));
    }

    #[tokio::test]
    async fn mints_request_id_when_missing() {
        let mw = RequestIdMiddleware::new();
        let out = Arc::new(Mutex::new(None));
        let ep = capture(out.clone());
        let next = Next::new(&[], &ep);
        mw.process(make_request(HeaderMap::new()), next).await;
        let seen = out.lock().unwrap().clone();
        assert!(seen.is_some_and(|id| !id.is_empty()));
    }

    #[tokio::test]
    async fn rejects_overlong_request_id() {
        let mw = RequestIdMiddleware::new();
        let mut headers = HeaderMap::new();
        let huge = "a".repeat(200);
        headers.insert("X-Request-Id", huge.parse().unwrap());
        let out = Arc::new(Mutex::new(None));
        let ep = capture(out.clone());
        let next = Next::new(&[], &ep);
        mw.process(make_request(headers), next).await;
        // Falls back to a minted id because the inbound one is too long.
        let seen = out.lock().unwrap().clone().unwrap();
        assert_ne!(seen, huge);
    }

    #[tokio::test]
    async fn custom_header_name() {
        let mw = RequestIdMiddleware::with_header("X-Correlation-Id");
        let mut headers = HeaderMap::new();
        headers.insert("X-Correlation-Id", "xyz".parse().unwrap());
        let out = Arc::new(Mutex::new(None));
        let ep = capture(out.clone());
        let next = Next::new(&[], &ep);
        mw.process(make_request(headers), next).await;
        assert_eq!(out.lock().unwrap().as_deref(), Some("xyz"));
    }
}
