use super::abstraction::HeaderMiddlewareTrait;
use crate::abstraction::MiddlewareTrait;
use crate::pipeline::{Middleware, Next};
use crate::request::id::RequestId;
use crate::request::RequestMiddlewareTrait;
use rivex_constant::RequestHeader;
use rivex_http::{BoxFuture, HeaderValue, Request, Response};

/// Echoes the request id onto the response under the configured
/// header (default ``X-Request-Id``).
///
/// Reads the ``RequestId`` extension installed by
/// ``RequestIdMiddleware``; when that middleware is not in the
/// pipeline it falls back to echoing the inbound header value
/// unchanged. No header is emitted when no id is available.
pub struct RequestIdHeaderMiddleware {
    header: String,
}

impl Default for RequestIdHeaderMiddleware {
    fn default() -> Self {
        Self::new()
    }
}

impl RequestIdHeaderMiddleware {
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

impl RequestMiddlewareTrait for RequestIdHeaderMiddleware {}

impl MiddlewareTrait for RequestIdHeaderMiddleware {
    fn middleware_kind(&self) -> &'static str {
        "request_id_header"
    }
}

impl HeaderMiddlewareTrait for RequestIdHeaderMiddleware {
    fn header_name(&self) -> &str {
        &self.header
    }
}

impl Middleware for RequestIdHeaderMiddleware {
    fn process<'a>(
        &'a self,
        request: Request,
        next: Next<'a>,
    ) -> BoxFuture<'a, Response> {
        let header = self.header.clone();
        let request_id = request
            .extension::<RequestId>()
            .map(|rid| rid.0.clone())
            .or_else(|| request.header(&header).map(str::to_string));

        Box::pin(async move {
            let mut response = next.run(request).await;
            if let Some(id) = request_id {
                if let Ok(v) = HeaderValue::from_str(&id) {
                    if let Ok(name) = http::HeaderName::from_bytes(header.as_bytes()) {
                        response.headers.insert(name, v);
                    }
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
    use crate::request::id::{RequestId, RequestIdMiddleware};
    use http::HeaderMap;
    use rivex_http::{Bytes, Method, Request, Response, StatusCode, URI};

    fn make_request(headers: HeaderMap) -> Request {
        Request::new(Method::GET, URI::from_static("/test"), headers, Bytes::new())
    }

    fn endpoint(
    ) -> impl Fn(Request) -> rivex_http::BoxFuture<'static, Response> + Send + Sync {
        |_| Box::pin(async { Response::new(StatusCode::OK) })
    }

    #[tokio::test]
    async fn echoes_extension_value() {
        let mw = RequestIdHeaderMiddleware::new();
        let ep = endpoint();
        let next = Next::new(&[], &ep);

        // Pre-install the extension like RequestIdMiddleware would.
        let mut req = make_request(HeaderMap::new());
        req.set_extension(RequestId("abc".to_string()));
        let resp = mw.process(req, next).await;
        assert_eq!(
            resp.headers.get("X-Request-Id").unwrap().to_str().unwrap(),
            "abc"
        );
    }

    #[tokio::test]
    async fn falls_back_to_inbound_header() {
        let mw = RequestIdHeaderMiddleware::new();
        let mut headers = HeaderMap::new();
        headers.insert("X-Request-Id", "client-9".parse().unwrap());
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(make_request(headers), next).await;
        assert_eq!(
            resp.headers.get("X-Request-Id").unwrap().to_str().unwrap(),
            "client-9"
        );
    }

    #[tokio::test]
    async fn omits_header_when_no_id_available() {
        let mw = RequestIdHeaderMiddleware::new();
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(make_request(HeaderMap::new()), next).await;
        assert!(resp.headers.get("X-Request-Id").is_none());
    }

    #[tokio::test]
    async fn composes_with_request_id_middleware() {
        use crate::pipeline::Middleware;
        use std::sync::Arc;

        let rid = RequestIdMiddleware::new();
        let echo = RequestIdHeaderMiddleware::new();
        let mut headers = HeaderMap::new();
        headers.insert("X-Request-Id", "trace-me".parse().unwrap());
        let req = make_request(headers);
        let ep = endpoint();
        let stack: [Arc<dyn Middleware>; 1] = [Arc::new(echo)];
        let next = Next::new(&stack, &ep);
        let resp = rid.process(req, next).await;
        assert_eq!(
            resp.headers.get("X-Request-Id").unwrap().to_str().unwrap(),
            "trace-me"
        );
    }
}
