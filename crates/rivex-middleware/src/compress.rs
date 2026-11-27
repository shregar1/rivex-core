//! Compression trait interfaces and abstractions.


/// Trait for compression middleware components.
pub trait CompressionMiddlewareTrait: MiddlewareTrait {
    /// Identifies the compression variant (e.g. "gzip").
    fn compression_kind(&self) -> &'static str;
}

use crate::abstraction::MiddlewareTrait;
use crate::pipeline::{Middleware, Next};
use rivex_constant::{RequestContent, RequestHeader, TransferCoding};
use rivex_http::{BoxFuture, HeaderValue, Request, Response};
use rivex_utility::encoding::Encoding;
use rivex_utility::file::content_type::ContentType;

pub struct CompressionMiddleware {
    min_size: usize,
}

impl CompressionMiddleware {
    pub fn new() -> Self {
        Self { min_size: 256 }
    }

    pub fn min_size(mut self, size: usize) -> Self {
        self.min_size = size;
        self
    }
}

impl Default for CompressionMiddleware {
    fn default() -> Self {
        Self::new()
    }
}

impl MiddlewareTrait for CompressionMiddleware {
    fn middleware_kind(&self) -> &'static str {
        "compress"
    }
}

impl CompressionMiddlewareTrait for CompressionMiddleware {
    fn compression_kind(&self) -> &'static str {
        "gzip"
    }
}

impl Middleware for CompressionMiddleware {
    fn process<'a>(
        &'a self,
        request: Request,
        next: Next<'a>,
    ) -> BoxFuture<'a, Response> {
        let accept = request
            .header(RequestHeader::ACCEPT_ENCODING)
            .unwrap_or("")
            .to_string();

        Box::pin(async move {
            let mut response = next.run(request).await;

            if !accept.contains("gzip") {
                return response;
            }

            let content_type = response
                .headers
                .get(RequestHeader::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .unwrap_or("");

            if !ContentType::should_compress(content_type, response.body.len()) {
                return response;
            }

            if response.body.len() < self.min_size {
                return response;
            }

            if let Ok(compressed) = Encoding::gzip_encode(&response.body) {
                if compressed.len() < response.body.len() {
                    response.body = compressed;
                    response.headers.insert(
                        RequestContent::CONTENT_ENCODING,
                        HeaderValue::from_static(TransferCoding::GZIP),
                    );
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
    use rivex_http::{
        Bytes, HeaderMap, HeaderValue, Method, Request, Response, StatusCode, URI,
    };

    fn make_request(accept_encoding: &str) -> Request {
        let mut headers = HeaderMap::new();
        headers.insert(
            "accept-encoding",
            HeaderValue::from_str(accept_encoding).unwrap(),
        );
        Request::new(
            Method::GET,
            URI::from_static("/test"),
            headers,
            Bytes::new(),
        )
    }

    fn json_endpoint(
        body: &'static str,
    ) -> impl Fn(Request) -> rivex_http::BoxFuture<'static, Response> + Send + Sync {
        move |_| {
            Box::pin(async move {
                Response::json(StatusCode::OK, &serde_json::json!({ "data": body }))
            })
        }
    }

    #[tokio::test]
    async fn test_compresses_when_gzip_accepted() {
        let mw = CompressionMiddleware::new();
        // Build a large enough body to trigger compression
        let large_body = "a]".repeat(500);
        let ep = json_endpoint(Box::leak(large_body.into_boxed_str()));
        let req = make_request("gzip, deflate");
        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;

        let encoding = resp
            .headers
            .get(RequestContent::CONTENT_ENCODING)
            .map(|v| v.to_str().unwrap().to_string());
        assert_eq!(encoding, Some("gzip".to_string()));
    }

    #[tokio::test]
    async fn test_skips_when_no_gzip() {
        let mw = CompressionMiddleware::new();
        let large_body = "b".repeat(500);
        let ep = json_endpoint(Box::leak(large_body.into_boxed_str()));
        let req = make_request("identity");
        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;

        assert!(resp
            .headers
            .get(RequestContent::CONTENT_ENCODING)
            .is_none());
    }

    #[tokio::test]
    async fn test_skips_small_body() {
        let mw = CompressionMiddleware::new().min_size(10000);
        let ep = json_endpoint("tiny");
        let req = make_request("gzip");
        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;

        assert!(resp
            .headers
            .get(RequestContent::CONTENT_ENCODING)
            .is_none());
    }
}
