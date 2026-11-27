use super::abstraction::RateLimiterTrait;
use super::token::TokenBucket;
use crate::abstraction::MiddlewareTrait;
use crate::pipeline::{Middleware, Next};
use rivex_http::{BoxFuture, Request, Response};

pub struct IpRateLimiter {
    bucket: TokenBucket,
}

impl IpRateLimiter {
    pub fn new(max_requests: u32, window_secs: u64) -> Self {
        Self {
            bucket: TokenBucket::new(max_requests, window_secs),
        }
    }
}

impl MiddlewareTrait for IpRateLimiter {
    fn middleware_kind(&self) -> &'static str {
        "rate_limit_ip"
    }
}

impl RateLimiterTrait for IpRateLimiter {
    fn check(&self, key: &str) -> (bool, u32) {
        self.bucket.check(key)
    }

    fn max_requests(&self) -> u32 {
        self.bucket.max_requests()
    }
}

impl Middleware for IpRateLimiter {
    fn process<'a>(
        &'a self,
        request: Request,
        next: Next<'a>,
    ) -> BoxFuture<'a, Response> {
        let key = request
            .remote_addr
            .map(|a| a.ip().to_string())
            .unwrap_or_else(|| "unknown".to_string());

        self.bucket.run(key, request, next)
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
        let limiter = IpRateLimiter::new(5, 60);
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
        let limiter = IpRateLimiter::new(2, 60);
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
    async fn test_rate_limit_headers() {
        let limiter = IpRateLimiter::new(5, 60);
        let ep = endpoint();

        let req = make_request("10.0.0.1:1234");
        let next = Next::new(&[], &ep);
        let resp = limiter.process(req, next).await;

        assert_eq!(
            resp.headers
                .get(rivex_constant::ResponseHeader::RATE_LIMIT_LIMIT)
                .unwrap()
                .to_str()
                .unwrap(),
            "5"
        );
        assert_eq!(
            resp.headers
                .get(rivex_constant::ResponseHeader::RATE_LIMIT_REMAINING)
                .unwrap()
                .to_str()
                .unwrap(),
            "4"
        );
    }

    #[tokio::test]
    async fn test_different_ips_separate() {
        let limiter = IpRateLimiter::new(1, 60);
        let ep = endpoint();

        let req = make_request("10.0.0.1:1234");
        let next = Next::new(&[], &ep);
        let resp = limiter.process(req, next).await;
        assert_eq!(resp.status, StatusCode::OK);

        let req = make_request("10.0.0.2:1234");
        let next = Next::new(&[], &ep);
        let resp = limiter.process(req, next).await;
        assert_eq!(resp.status, StatusCode::OK);

        let req = make_request("10.0.0.1:1234");
        let next = Next::new(&[], &ep);
        let resp = limiter.process(req, next).await;
        assert_eq!(resp.status, StatusCode::TOO_MANY_REQUESTS);
    }
}
