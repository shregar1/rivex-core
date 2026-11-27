use crate::abstraction::MiddlewareTrait;
use crate::pipeline::{Middleware, Next};
use crate::request::RequestMiddlewareTrait;
use rivex_http::{BoxFuture, Request, Response};
use std::time::Instant;

/// Wall-clock instant when the response left the pipeline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EndedAt(pub Instant);

/// Stamps the response with ``EndedAt`` after the handler runs.
/// Pairs with ``StartedAtMiddleware`` for latency accounting —
/// subtract ``StartedAt`` from ``EndedAt`` to get the total
/// processing time.
pub struct EndedAtMiddleware;

impl Default for EndedAtMiddleware {
    fn default() -> Self {
        Self::new()
    }
}

impl EndedAtMiddleware {
    pub fn new() -> Self {
        Self
    }
}

impl RequestMiddlewareTrait for EndedAtMiddleware {}

impl MiddlewareTrait for EndedAtMiddleware {
    fn middleware_kind(&self) -> &'static str {
        "request_ended_at"
    }
}

impl Middleware for EndedAtMiddleware {
    fn process<'a>(
        &'a self,
        request: Request,
        next: Next<'a>,
    ) -> BoxFuture<'a, Response> {
        Box::pin(async move {
            let mut response = next.run(request).await;
            response.set_extension(EndedAt(Instant::now()));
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

    fn make_request() -> Request {
        Request::new(Method::GET, URI::from_static("/test"), HeaderMap::new(), Bytes::new())
    }

    fn endpoint(
    ) -> impl Fn(Request) -> rivex_http::BoxFuture<'static, Response> + Send + Sync {
        |_| Box::pin(async { Response::new(StatusCode::OK) })
    }

    #[tokio::test]
    async fn stamps_ended_at_extension() {
        let mw = EndedAtMiddleware::new();
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(make_request(), next).await;
        assert!(resp.extension::<EndedAt>().is_some());
    }
}
