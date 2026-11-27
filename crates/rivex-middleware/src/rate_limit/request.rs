use super::abstraction::RateLimiterTrait;
use super::token::TokenBucket;
use crate::abstraction::MiddlewareTrait;
use crate::pipeline::{Middleware, Next};
use rivex_http::{BoxFuture, Request, Response};

pub struct RequestRateLimiter {
    bucket: TokenBucket,
}

impl RequestRateLimiter {
    pub fn new(max_requests: u32, window_secs: u64) -> Self {
        Self {
            bucket: TokenBucket::new(max_requests, window_secs),
        }
    }
}

impl MiddlewareTrait for RequestRateLimiter {
    fn middleware_kind(&self) -> &'static str {
        "rate_limit_request"
    }
}

impl RateLimiterTrait for RequestRateLimiter {
    fn check(&self, key: &str) -> (bool, u32) {
        self.bucket.check(key)
    }

    fn max_requests(&self) -> u32 {
        self.bucket.max_requests()
    }
}

impl Middleware for RequestRateLimiter {
    fn process<'a>(
        &'a self,
        request: Request,
        next: Next<'a>,
    ) -> BoxFuture<'a, Response> {
        self.bucket.run("global".to_string(), request, next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pipeline::Next;
    use rivex_http::{Bytes, Method, Request, Response, StatusCode, URI};
    use std::net::SocketAddr;

    fn make_request(addr: &str) -> Request {
        let addr: SocketAddr = addr.parse().unwrap();
        Request::new(
            Method::GET,
            URI::from_static("/test"),
            Default::default(),
            Bytes::new(),
        )
        .with_remote_addr(addr)
    }

    fn endpoint(
    ) -> impl Fn(Request) -> rivex_http::BoxFuture<'static, Response> + Send + Sync {
        |_| Box::pin(async { Response::new(StatusCode::OK) })
    }

    #[tokio::test]
    async fn test_allows_within_limit() {
        let limiter = RequestRateLimiter::new(5, 60);
        let ep = endpoint();

        for _ in 0..3 {
            let req = make_request("10.0.0.1:1234");
            let next = Next::new(&[], &ep);
            let resp = limiter.process(req, next).await;
            assert_eq!(resp.status, StatusCode::OK);
        }
    }

    #[tokio::test]
    async fn test_blocks_after_limit() {
        let limiter = RequestRateLimiter::new(2, 60);
        let ep = endpoint();

        for _ in 0..2 {
            let req = make_request("10.0.0.1:1234");
            let next = Next::new(&[], &ep);
            let resp = limiter.process(req, next).await;
            assert_eq!(resp.status, StatusCode::OK);
        }

        let req = make_request("10.0.0.1:1234");
        let next = Next::new(&[], &ep);
        let resp = limiter.process(req, next).await;
        assert_eq!(resp.status, StatusCode::TOO_MANY_REQUESTS);
    }

    #[tokio::test]
    async fn test_shared_global_bucket_across_ips() {
        let limiter = RequestRateLimiter::new(2, 60);
        let ep = endpoint();

        let req = make_request("10.0.0.1:1234");
        let next = Next::new(&[], &ep);
        let resp = limiter.process(req, next).await;
        assert_eq!(resp.status, StatusCode::OK);

        let req = make_request("10.0.0.2:1234");
        let next = Next::new(&[], &ep);
        let resp = limiter.process(req, next).await;
        assert_eq!(resp.status, StatusCode::OK);

        let req = make_request("10.0.0.3:1234");
        let next = Next::new(&[], &ep);
        let resp = limiter.process(req, next).await;
        assert_eq!(resp.status, StatusCode::TOO_MANY_REQUESTS);
    }

    #[tokio::test]
    async fn test_too_many_requests_headers_on_deny() {
        let limiter = RequestRateLimiter::new(1, 60);
        let ep = endpoint();

        for _ in 0..2 {
            let req = make_request("10.0.0.1:1234");
            let next = Next::new(&[], &ep);
            let resp = limiter.process(req, next).await;
            assert_eq!(
                resp.headers
                    .get(rivex_constant::ResponseHeader::RATE_LIMIT_REMAINING)
                    .unwrap()
                    .to_str()
                    .unwrap(),
                "0"
            );
        }
    }
}