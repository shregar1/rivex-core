use crate::pipeline::{Middleware, Next};
use rivex_http::{BoxFuture, HeaderValue, RivexRequest, RivexResponse, StatusCode};
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Instant;

pub struct RateLimiter {
    max_requests: u32,
    window_secs: u64,
    state: Mutex<HashMap<String, BucketState>>,
}

struct BucketState {
    tokens: u32,
    last_refill: Instant,
}

impl RateLimiter {
    pub fn new(max_requests: u32, window_secs: u64) -> Self {
        Self {
            max_requests,
            window_secs,
            state: Mutex::new(HashMap::new()),
        }
    }

    fn check(&self, key: &str) -> (bool, u32) {
        let mut state = self.state.lock().unwrap();
        let now = Instant::now();

        let bucket = state.entry(key.to_string()).or_insert(BucketState {
            tokens: self.max_requests,
            last_refill: now,
        });

        let elapsed = now.duration_since(bucket.last_refill).as_secs();
        if elapsed >= self.window_secs {
            bucket.tokens = self.max_requests;
            bucket.last_refill = now;
        }

        if bucket.tokens > 0 {
            bucket.tokens -= 1;
            (true, bucket.tokens)
        } else {
            (false, 0)
        }
    }
}

impl Middleware for RateLimiter {
    fn process<'a>(
        &'a self,
        request: RivexRequest,
        next: Next<'a>,
    ) -> BoxFuture<'a, RivexResponse> {
        let key = request
            .remote_addr
            .map(|a| a.ip().to_string())
            .unwrap_or_else(|| "unknown".to_string());

        let (allowed, remaining) = self.check(&key);

        Box::pin(async move {
            if !allowed {
                let mut response =
                    RivexResponse::error(StatusCode::TOO_MANY_REQUESTS, "Rate limit exceeded");
                response.headers.insert(
                    "x-ratelimit-limit",
                    HeaderValue::from_str(&self.max_requests.to_string()).unwrap(),
                );
                response
                    .headers
                    .insert("x-ratelimit-remaining", HeaderValue::from_static("0"));
                return response;
            }

            let mut response = next.run(request).await;
            response.headers.insert(
                "x-ratelimit-limit",
                HeaderValue::from_str(&self.max_requests.to_string()).unwrap(),
            );
            response.headers.insert(
                "x-ratelimit-remaining",
                HeaderValue::from_str(&remaining.to_string()).unwrap(),
            );
            response
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pipeline::Next;
    use rivex_http::{Bytes, Method, RivexRequest, RivexResponse, StatusCode, Uri};
    use std::net::SocketAddr;

    fn make_request(addr: &str) -> RivexRequest {
        let addr: SocketAddr = addr.parse().unwrap();
        RivexRequest::new(
            Method::GET,
            Uri::from_static("/test"),
            Default::default(),
            Bytes::new(),
        )
        .with_remote_addr(addr)
    }

    fn endpoint(
    ) -> impl Fn(RivexRequest) -> rivex_http::BoxFuture<'static, RivexResponse> + Send + Sync {
        |_| Box::pin(async { RivexResponse::new(StatusCode::OK) })
    }

    #[tokio::test]
    async fn test_allows_within_limit() {
        let limiter = RateLimiter::new(5, 60);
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
        let limiter = RateLimiter::new(2, 60);
        let ep = endpoint();

        // First two should succeed
        for _ in 0..2 {
            let req = make_request("10.0.0.1:1234");
            let next = Next::new(&[], &ep);
            let resp = limiter.process(req, next).await;
            assert_eq!(resp.status, StatusCode::OK);
        }

        // Third should be rate limited
        let req = make_request("10.0.0.1:1234");
        let next = Next::new(&[], &ep);
        let resp = limiter.process(req, next).await;
        assert_eq!(resp.status, StatusCode::TOO_MANY_REQUESTS);
    }

    #[tokio::test]
    async fn test_rate_limit_headers() {
        let limiter = RateLimiter::new(5, 60);
        let ep = endpoint();

        let req = make_request("10.0.0.1:1234");
        let next = Next::new(&[], &ep);
        let resp = limiter.process(req, next).await;

        assert_eq!(
            resp.headers
                .get("x-ratelimit-limit")
                .unwrap()
                .to_str()
                .unwrap(),
            "5"
        );
        assert_eq!(
            resp.headers
                .get("x-ratelimit-remaining")
                .unwrap()
                .to_str()
                .unwrap(),
            "4"
        );
    }

    #[tokio::test]
    async fn test_different_ips_separate() {
        let limiter = RateLimiter::new(1, 60);
        let ep = endpoint();

        // First IP uses its one token
        let req = make_request("10.0.0.1:1234");
        let next = Next::new(&[], &ep);
        let resp = limiter.process(req, next).await;
        assert_eq!(resp.status, StatusCode::OK);

        // Second IP should still have its own token
        let req = make_request("10.0.0.2:1234");
        let next = Next::new(&[], &ep);
        let resp = limiter.process(req, next).await;
        assert_eq!(resp.status, StatusCode::OK);

        // First IP should now be rate limited
        let req = make_request("10.0.0.1:1234");
        let next = Next::new(&[], &ep);
        let resp = limiter.process(req, next).await;
        assert_eq!(resp.status, StatusCode::TOO_MANY_REQUESTS);
    }
}
