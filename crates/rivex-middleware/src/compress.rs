use crate::pipeline::{Middleware, Next};
use rivex_http::compress::{gzip_encode, should_compress, Encoding};
use rivex_http::{BoxFuture, HeaderValue, RivexRequest, RivexResponse};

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

impl Middleware for CompressionMiddleware {
    fn process<'a>(
        &'a self,
        request: RivexRequest,
        next: Next<'a>,
    ) -> BoxFuture<'a, RivexResponse> {
        let accept = request.header("accept-encoding").unwrap_or("").to_string();

        Box::pin(async move {
            let mut response = next.run(request).await;

            let encoding = Encoding::from_accept(&accept);
            if encoding == Encoding::Identity {
                return response;
            }

            let content_type = response
                .headers
                .get(http::header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .unwrap_or("");

            if !should_compress(content_type, response.body.len()) {
                return response;
            }

            if response.body.len() < self.min_size {
                return response;
            }

            if let Ok(compressed) = gzip_encode(&response.body) {
                if compressed.len() < response.body.len() {
                    response.body = compressed;
                    response.headers.insert(
                        http::header::CONTENT_ENCODING,
                        HeaderValue::from_static("gzip"),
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
        Bytes, HeaderMap, HeaderValue, Method, RivexRequest, RivexResponse, StatusCode, Uri,
    };

    fn make_request(accept_encoding: &str) -> RivexRequest {
        let mut headers = HeaderMap::new();
        headers.insert(
            "accept-encoding",
            HeaderValue::from_str(accept_encoding).unwrap(),
        );
        RivexRequest::new(
            Method::GET,
            Uri::from_static("/test"),
            headers,
            Bytes::new(),
        )
    }

    fn json_endpoint(
        body: &'static str,
    ) -> impl Fn(RivexRequest) -> rivex_http::BoxFuture<'static, RivexResponse> + Send + Sync {
        move |_| {
            Box::pin(async move {
                RivexResponse::json(StatusCode::OK, &serde_json::json!({ "data": body }))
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
            .get(http::header::CONTENT_ENCODING)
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

        assert!(resp.headers.get(http::header::CONTENT_ENCODING).is_none());
    }

    #[tokio::test]
    async fn test_skips_small_body() {
        let mw = CompressionMiddleware::new().min_size(10000);
        let ep = json_endpoint("tiny");
        let req = make_request("gzip");
        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;

        assert!(resp.headers.get(http::header::CONTENT_ENCODING).is_none());
    }
}
