use super::abstraction::HeaderMiddlewareTrait;
use crate::abstraction::MiddlewareTrait;
use crate::pipeline::{Middleware, Next};
use crate::request::RequestMiddlewareTrait;
use rivex_constant::RequestHeader;
use rivex_http::{BoxFuture, Request, Response};

/// Reference URN for the current request (e.g. an idempotency
/// or billing reference), read from the inbound
/// ``X-Reference-Urn`` header. Absent when no header is present.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReferenceUrn(pub String);

/// Installs the ``ReferenceUrn`` extension when the inbound
/// header is present. Requests without one are passed through
/// untouched.
pub struct ReferenceHeaderMiddleware {
    header: String,
}

impl Default for ReferenceHeaderMiddleware {
    fn default() -> Self {
        Self::new()
    }
}

impl ReferenceHeaderMiddleware {
    pub fn new() -> Self {
        Self {
            header: RequestHeader::X_REFERENCE_URN.to_string(),
        }
    }

    pub fn with_header(name: &str) -> Self {
        Self {
            header: name.to_string(),
        }
    }
}

impl RequestMiddlewareTrait for ReferenceHeaderMiddleware {}

impl MiddlewareTrait for ReferenceHeaderMiddleware {
    fn middleware_kind(&self) -> &'static str {
        "request_reference_header"
    }
}

impl HeaderMiddlewareTrait for ReferenceHeaderMiddleware {
    fn header_name(&self) -> &str {
        &self.header
    }
}

impl Middleware for ReferenceHeaderMiddleware {
    fn process<'a>(
        &'a self,
        mut request: Request,
        next: Next<'a>,
    ) -> BoxFuture<'a, Response> {
        if let Some(urn) = request
            .headers
            .get(&self.header)
            .and_then(|v| v.to_str().ok())
            .filter(|s| !s.is_empty())
            .map(str::to_string)
        {
            request.set_extension(ReferenceUrn(urn));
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
            let seen = r.extension::<ReferenceUrn>().map(|u| u.0.clone());
            *out.lock().unwrap() = seen;
            Box::pin(async { Response::new(StatusCode::OK) })
                as rivex_http::BoxFuture<'static, Response>
        }
    }

    #[tokio::test]
    async fn installs_reference_urn_when_present() {
        let mw = ReferenceHeaderMiddleware::new();
        let mut headers = HeaderMap::new();
        headers.insert("X-Reference-Urn", "urn:rivex:1".parse().unwrap());
        let out = Arc::new(Mutex::new(None));
        let ep = capture(out.clone());
        let next = Next::new(&[], &ep);
        mw.process(make_request(headers), next).await;
        assert_eq!(out.lock().unwrap().as_deref(), Some("urn:rivex:1"));
    }

    #[tokio::test]
    async fn skips_extension_when_header_missing() {
        let mw = ReferenceHeaderMiddleware::new();
        let out = Arc::new(Mutex::new(None));
        let ep = capture(out.clone());
        let next = Next::new(&[], &ep);
        mw.process(make_request(HeaderMap::new()), next).await;
        assert!(out.lock().unwrap().is_none());
    }

    #[tokio::test]
    async fn custom_header_name() {
        let mw = ReferenceHeaderMiddleware::with_header("X-Ref");
        let mut headers = HeaderMap::new();
        headers.insert("X-Ref", "abc".parse().unwrap());
        let out = Arc::new(Mutex::new(None));
        let ep = capture(out.clone());
        let next = Next::new(&[], &ep);
        mw.process(make_request(headers), next).await;
        assert_eq!(out.lock().unwrap().as_deref(), Some("abc"));
    }
}
