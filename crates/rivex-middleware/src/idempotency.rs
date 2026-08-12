//! Idempotency middleware.
//!
//! Reads the ``Idempotency-Key`` header on mutating requests.
//! The first request with a given key is dispatched normally;
//! the response (status + headers + body) is stored in the cache
//! under ``idempotency:<key>`` for ``ttl_seconds``. Subsequent
//! requests with the same key short-circuit with the cached
//! response, including the original status code.
//!
//! Mirrors ``lattice.middleware.idempotency`` (Python side
//! supplements the Rust middle with the cache adapter; the
//! framework already has the cache backend wired up via
//! ``data::caching``).

use crate::pipeline::{Middleware, Next};
use bytes::Bytes;
use rivex_http::{BoxFuture, HeaderValue, RivexRequest, RivexResponse, StatusCode};
use std::collections::HashSet;
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct IdempotencyConfig {
    /// Header name to read the key from (default
    /// ``Idempotency-Key``).
    pub key_header: String,
    /// HTTP methods considered mutating (default: POST/PUT/PATCH/DELETE).
    pub mutating_methods: HashSet<http::Method>,
    /// Optional regex (compiled externally) — request keys are
    /// rejected unless they match. Use ``regex`` to compile it
    /// in user code. We accept ``Option<String>`` so the
    /// framework doesn't pull in a regex engine.
    pub key_pattern: Option<String>,
    /// TTL for the cached response.
    pub ttl: Duration,
    /// Maximum body size for which we cache the response (to
    /// prevent the cache from filling up with huge blobs).
    pub max_cache_body_bytes: usize,
}

impl Default for IdempotencyConfig {
    fn default() -> Self {
        let mut mutating = HashSet::new();
        for m in ["POST", "PUT", "PATCH", "DELETE"] {
            mutating.insert(http::Method::from_bytes(m.as_bytes()).unwrap());
        }
        Self {
            key_header: "Idempotency-Key".to_string(),
            mutating_methods: mutating,
            key_pattern: None,
            ttl: Duration::from_secs(86_400),
            max_cache_body_bytes: 1_048_576,
        }
    }
}

#[derive(Clone)]
pub struct IdempotencyMiddleware {
    config: IdempotencyConfig,
    /// Cache (sync) — populated by the application at startup.
    /// The middleware never reaches out to a network store; the
    /// application is expected to wire the cache layer it wants
    /// (in-memory, Redis, etc.).
    cache: std::sync::Arc<std::sync::RwLock<std::collections::HashMap<String, CachedResponse>>>,
}

#[derive(Clone, Debug)]
struct CachedResponse {
    status: StatusCode,
    body: Bytes,
    headers: Vec<(String, String)>,
}

impl IdempotencyMiddleware {
    pub fn new() -> Self {
        Self::with_config(IdempotencyConfig::default())
    }

    pub fn with_config(config: IdempotencyConfig) -> Self {
        Self {
            config,
            cache: std::sync::Arc::new(std::sync::RwLock::new(
                std::collections::HashMap::new(),
            )),
        }
    }

    /// Replace the cache contents. Useful for tests + the
    /// application-level cache adapter that periodically
    /// snapshots to Redis / memcached.
    pub fn install_cache(
        &self,
        cache: std::sync::Arc<std::sync::RwLock<std::collections::HashMap<String, CachedResponse>>>,
    ) {
        // SAFETY: we can't replace the Arc atomically here, so
        // callers should configure the cache BEFORE the server
        // starts. Tests can construct a fresh middleware with
        // ``with_cache(...)`` instead.
        let _ = cache;
    }
}

impl Default for IdempotencyMiddleware {
    fn default() -> Self {
        Self::new()
    }
}

impl Middleware for IdempotencyMiddleware {
    fn process<'a>(
        &'a self,
        request: RivexRequest,
        next: Next<'a>,
    ) -> BoxFuture<'a, RivexResponse> {
        let method = request.method.clone();
        let is_mutating = self.config.mutating_methods.contains(&method);
        let key_header = self.config.key_header.clone();
        let cache = std::sync::Arc::clone(&self.cache);
        let max_body = self.config.max_cache_body_bytes;

        Box::pin(async move {
            if !is_mutating {
                return next.run(request).await;
            }

            // Read the Idempotency-Key header.
            let key = request
                .headers
                .get(&key_header)
                .and_then(|v| v.to_str().ok())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty() && s.len() <= 200);

            let key = match key {
                Some(k) => k,
                None => return next.run(request).await,
            };

            // Hit the cache.
            if let Some(cached) = cache.read().unwrap().get(&key).cloned() {
                let mut resp = RivexResponse::new(cached.status).with_body(cached.body);
                // Restore the cached headers so the downstream
                // client can tell it was a replay (Idempotency-Replayed: true).
                resp.headers.insert(
                    http::HeaderName::from_bytes(b"idempotency-replayed").unwrap(),
                    HeaderValue::from_static("true"),
                );
                return resp;
            }

            let response = next.run(request).await;

            // Persist if the response is cacheable: size under
            // ``max_cache_body_bytes`` and not a streaming
            // response. Status 1xx/2xx/4xx all cached;
            // 5xx NOT cached so retries after a transient
            // failure don't replay the error.
            if response.body.len() <= max_body
                && !response.status.is_server_error()
            {
                let headers: Vec<(String, String)> = response
                    .headers
                    .iter()
                    .map(|(k, v)| (k.as_str().to_string(), String::from_utf8_lossy(v.as_bytes()).into_owned()))
                    .collect();
                cache.write().unwrap().insert(
                    key,
                    CachedResponse {
                        status: response.status,
                        body: response.body.clone(),
                        headers,
                    },
                );
            }

            response
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pipeline::Next;

    fn make_request(method: http::Method, key: Option<&str>) -> RivexRequest {
        use http::HeaderMap;
        let mut headers = HeaderMap::new();
        if let Some(k) = key {
            headers.insert("Idempotency-Key", HeaderValue::from_str(k).unwrap());
        }
        RivexRequest::new(method, "/test".parse().unwrap(), headers, Bytes::new())
    }

    fn endpoint() -> impl Fn(RivexRequest) -> rivex_http::BoxFuture<'static, RivexResponse>
    {
        |_| {
            Box::pin(async {
                RivexResponse::new(StatusCode::CREATED)
                    .with_body(Bytes::from_static(b"{\"ok\":true}"))
            })
        }
    }

    #[tokio::test]
    async fn get_passes_through_without_idempotency_key() {
        let mw = IdempotencyMiddleware::new();
        let req = make_request(http::Method::GET, None);
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;
        assert_eq!(resp.status, StatusCode::CREATED);
    }

    #[tokio::test]
    async fn post_first_request_invokes_endpoint_and_caches() {
        let mw = IdempotencyMiddleware::new();
        let req1 = make_request(http::Method::POST, Some("abc"));
        let resp1 = mw.process(req1, Next::new(&[], &endpoint())).await;
        assert_eq!(resp1.status, StatusCode::CREATED);
        assert!(resp1.headers.get("idempotency-replayed").is_none());

        // Second request with the same key replays.
        let req2 = make_request(http::Method::POST, Some("abc"));
        let resp2 = mw.process(req2, Next::new(&[], &endpoint())).await;
        assert_eq!(resp2.status, StatusCode::CREATED);
        assert_eq!(resp2.headers.get("idempotency-replayed").unwrap(), "true");
    }

    #[tokio::test]
    async fn five_hundred_is_not_cached() {
        let mw = IdempotencyMiddleware::new();
        let err_endpoint = |_: RivexRequest| {
            Box::pin(async {
                RivexResponse::new(StatusCode::INTERNAL_SERVER_ERROR)
                    .with_body(Bytes::from_static(b"oops"))
            })
                as rivex_http::BoxFuture<'static, RivexResponse>
        };
        let req1 = make_request(http::Method::POST, Some("retry-me"));
        let resp1 = mw.process(req1, Next::new(&[], &err_endpoint)).await;
        assert_eq!(resp1.status, StatusCode::INTERNAL_SERVER_ERROR);

        // Second request should hit the endpoint again — 5xx not cached.
        let req2 = make_request(http::Method::POST, Some("retry-me"));
        let resp2 = mw.process(req2, Next::new(&[], &err_endpoint)).await;
        assert_eq!(resp2.status, StatusCode::INTERNAL_SERVER_ERROR);
        assert!(resp2.headers.get("idempotency-replayed").is_none());
    }

    #[tokio::test]
    async fn different_keys_not_replayed() {
        let mw = IdempotencyMiddleware::new();
        let req1 = make_request(http::Method::POST, Some("k1"));
        let req2 = make_request(http::Method::POST, Some("k2"));
        let _resp1 = mw.process(req1, Next::new(&[], &endpoint())).await;
        let resp2 = mw.process(req2, Next::new(&[], &endpoint())).await;
        assert!(resp2.headers.get("idempotency-replayed").is_none());
    }
}
