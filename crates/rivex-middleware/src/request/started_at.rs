use crate::abstraction::MiddlewareTrait;
use crate::pipeline::{Middleware, Next};
use crate::request::RequestMiddlewareTrait;
use rivex_http::{BoxFuture, Request, Response};
use std::time::Instant;

/// Wall-clock instant when the request entered the pipeline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StartedAt(pub Instant);

/// Stamps the request with ``StartedAt`` before the handler runs.
/// Pairs with ``EndedAtMiddleware`` for latency accounting.
pub struct StartedAtMiddleware;

impl Default for StartedAtMiddleware {
    fn default() -> Self {
        Self::new()
    }
}

impl StartedAtMiddleware {
    pub fn new() -> Self {
        Self
    }
}

impl RequestMiddlewareTrait for StartedAtMiddleware {}

impl MiddlewareTrait for StartedAtMiddleware {
    fn middleware_kind(&self) -> &'static str {
        "request_started_at"
    }
}

impl Middleware for StartedAtMiddleware {
    fn process<'a>(
        &'a self,
        mut request: Request,
        next: Next<'a>,
    ) -> BoxFuture<'a, Response> {
        request.set_extension(StartedAt(Instant::now()));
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

    fn make_request() -> Request {
        Request::new(Method::GET, URI::from_static("/test"), HeaderMap::new(), Bytes::new())
    }

    #[tokio::test]
    async fn stamps_started_at_extension() {
        let mw = StartedAtMiddleware::new();
        let before = Instant::now();
        let out: Arc<Mutex<Option<Instant>>> = Arc::new(Mutex::new(None));
        let captured = out.clone();
        let ep = move |r: Request| {
            let seen = r.extension::<StartedAt>().map(|s| s.0);
            *captured.lock().unwrap() = seen;
            Box::pin(async { Response::new(StatusCode::OK) })
                as rivex_http::BoxFuture<'static, Response>
        };
        let next = Next::new(&[], &ep);
        mw.process(make_request(), next).await;
        let after = Instant::now();
        let started = out.lock().unwrap().expect("StartedAt extension");
        assert!(started >= before && started <= after);
    }
}
