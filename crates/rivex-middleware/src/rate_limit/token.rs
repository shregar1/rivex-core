use super::abstraction::RateLimiterTrait;
use crate::abstraction::MiddlewareTrait;
use crate::pipeline::Next;
use rivex_constant::{status_from_code, ResponseHeader, ResponseStatusCode};
use rivex_http::{BoxFuture, HeaderValue, Request, Response};
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Instant;

struct BucketState {
    tokens: u32,
    last_refill: Instant,
}

pub(crate) struct TokenBucket {
    max_requests: u32,
    window_secs: u64,
    state: Mutex<HashMap<String, BucketState>>,
}

impl TokenBucket {
    pub(crate) fn new(max_requests: u32, window_secs: u64) -> Self {
        Self {
            max_requests,
            window_secs,
            state: Mutex::new(HashMap::new()),
        }
    }

    pub(crate) fn check(&self, key: &str) -> (bool, u32) {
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

impl MiddlewareTrait for TokenBucket {
    fn middleware_kind(&self) -> &'static str {
        "rate_limit_token"
    }
}

impl RateLimiterTrait for TokenBucket {
    fn check(&self, key: &str) -> (bool, u32) {
        self.check(key)
    }

    fn max_requests(&self) -> u32 {
        self.max_requests
    }
}

impl TokenBucket {
    /// Run a request through the bucket, returning the cached
    /// 429 response when the bucket is empty or the next-link
    /// response with the rate-limit headers stamped on it.
    pub(crate) fn run<'a>(
        &'a self,
        key: String,
        request: Request,
        next: Next<'a>,
    ) -> BoxFuture<'a, Response> {
        let (allowed, remaining) = self.check(&key);

        Box::pin(async move {
            if !allowed {
                return self.too_many_requests_response();
            }

            let mut response = next.run(request).await;
            self.stamp_rate_limit_headers(&mut response, remaining);
            response
        })
    }

    /// Build the 429 Too Many Requests response with rate-limit
    /// headers.
    pub(crate) fn too_many_requests_response(&self) -> Response {
        let mut response = Response::error(
            status_from_code(ResponseStatusCode::TOO_MANY_REQUESTS),
            "Rate limit exceeded",
        );
        self.stamp_rate_limit_headers(&mut response, 0);
        response
    }

    /// Stamp `x-ratelimit-limit` and `x-ratelimit-remaining` on the
    /// given response.
    pub(crate) fn stamp_rate_limit_headers(
        &self,
        response: &mut Response,
        remaining: u32,
    ) {
        response.headers.insert(
            ResponseHeader::RATE_LIMIT_LIMIT,
            HeaderValue::from_str(&self.max_requests.to_string()).unwrap(),
        );
        response.headers.insert(
            ResponseHeader::RATE_LIMIT_REMAINING,
            HeaderValue::from_str(&remaining.to_string()).unwrap(),
        );
    }
}
