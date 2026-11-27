use super::abstraction::RequestIdMiddlewareTrait;
use crate::abstraction::MiddlewareTrait;
use crate::pipeline::{Middleware, Next};
use crate::request::RequestMiddlewareTrait;
use rivex_constant::RequestHeader;
use rivex_http::{BoxFuture, Request, Response};

/// Correlation id carried across services, read from the inbound
/// ``X-Correlation-Id`` header. Absent when no header is present.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CorrelationId(pub String);

/// Installs the ``CorrelationId`` extension when the inbound
/// header is present. Requests without one are passed through
/// untouched so downstream layers can tell "no correlation id"
/// apart from an empty one.
pub struct CorrelationIdMiddleware {
    header: String,
}

impl Default for CorrelationIdMiddleware {
    fn default() -> Self {
        Self::new()
    }
}

impl CorrelationIdMiddleware {
    pub fn new() -> Self {
        Self {
            header: RequestHeader::X_CORRELATION_ID.to_string(),
        }
    }

    pub fn with_header(name: &str) -> Self {
        Self {
            header: name.to_string(),
        }
    }
}

impl RequestMiddlewareTrait for CorrelationIdMiddleware {}

impl MiddlewareTrait for CorrelationIdMiddleware {
    fn middleware_kind(&self) -> &'static str {
        "request_correlation_id"
    }
}

impl RequestIdMiddlewareTrait for CorrelationIdMiddleware {
    fn inbound_header(&self) -> &str {
        &self.header
    }
}

impl Middleware for CorrelationIdMiddleware {
    fn process<'a>(
        &'a self,
        mut request: Request,
        next: Next<'a>,
    ) -> BoxFuture<'a, Response> {
        if let Some(correlation_id) = request
            .headers
            .get(&self.header)
            .and_then(|v| v.to_str().ok())
            .filter(|s| !s.is_empty())
            .map(str::to_string)
        {
            request.set_extension(CorrelationId(correlation_id));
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
    use std::sync::{Arc, Mutex};

    fn make_request(headers: HeaderMap) -> Request {
        Request::new(Method::GET, URI::from_static("/test"), headers, Bytes::new())
    }

    fn capture(
        out: Arc<Mutex<Option<String>>>,
    ) -> impl Fn(Request) -> rivex_http::BoxFuture<'static, Response> + Send + Sync {
        move |r: Request| {
            let seen = r.extension::<CorrelationId>().map(|c| c.0.clone());
            *out.lock().unwrap() = seen;
            Box::pin(async { Response::new(StatusCode::OK) })
                as rivex_http::BoxFuture<'static, Response>
        }
    }

    #[tokio::test]
    async fn installs_correlation_id_when_present() {
        let mw = CorrelationIdMiddleware::new();
        let mut headers = HeaderMap::new();
        headers.insert("X-Correlation-Id", "trace-1".parse().unwrap());
        let out = Arc::new(Mutex::new(None));
        let ep = capture(out.clone());
        let next = Next::new(&[], &ep);
        mw.process(make_request(headers), next).await;
        assert_eq!(out.lock().unwrap().as_deref(), Some("trace-1"));
    }

    #[tokio::test]
    async fn skips_extension_when_header_missing() {
        let mw = CorrelationIdMiddleware::new();
        let out = Arc::new(Mutex::new(None));
        let ep = capture(out.clone());
        let next = Next::new(&[], &ep);
        mw.process(make_request(HeaderMap::new()), next).await;
        assert!(out.lock().unwrap().is_none());
    }

    #[tokio::test]
    async fn custom_header_name() {
        let mw = CorrelationIdMiddleware::with_header("X-Call-Id");
        let mut headers = HeaderMap::new();
        headers.insert("X-Call-Id", "abc".parse().unwrap());
        let out = Arc::new(Mutex::new(None));
        let ep = capture(out.clone());
        let next = Next::new(&[], &ep);
        mw.process(make_request(headers), next).await;
        assert_eq!(out.lock().unwrap().as_deref(), Some("abc"));
    }
}
