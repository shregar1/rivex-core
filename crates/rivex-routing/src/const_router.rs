//! Const-route cache: a `(Method, path) -> RivexResponse` lookup that
//! short-circuits the request pipeline before matchit walks the trie
//! and before the Python worker pool is touched.
//!
//! This is the same idea Robyn uses in its `ConstRouter`
//! (`robyn/src/routers/const_router.rs`): for routes with no path
//! parameters (e.g. health checks, OpenAPI docs, well-known files)
//! the response is fully pre-baked at registration time, and the
//! per-request cost is one `HashMap` probe and a `Bytes` clone.
//!
//! Routes with parameters (`/users/{id}`, `/items/{id:int}`) cannot
//! be cached and must be inserted into the regular matchit-backed
//! [`crate::Router`].

use std::collections::HashMap;

use rivex_http::{HeaderMap, Method, RivexResponse, StatusCode};

/// A pre-built response ready to be cloned for every request to this
/// route. We store `HeaderMap` separately from `RivexResponse` only
/// so callers can introspect headers without paying for the wrapper.
#[derive(Clone)]
pub struct CachedResponse {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: bytes::Bytes,
    /// **Pre-encoded HTTP/1.1 wire bytes** (status line + headers +
    /// `\r\n\r\n` + body), computed once at insert time. The const-route
    /// fast path in the sync server uses this to do a single
    /// `write_all()` syscall per request.
    pub pre_encoded_http11: bytes::Bytes,
}

impl CachedResponse {
    pub fn into_rivex_response(&self) -> RivexResponse {
        RivexResponse {
            status: self.status,
            headers: self.headers.clone(),
            body: self.body.clone(),
        }
    }
}

#[derive(Default)]
pub struct ConstRouter {
    /// `key = (method_uppercase, path)` -> cached response.
    /// Using `String` (not `&'static str`) because the Python side
    /// hands us owned strings at registration time.
    by_method: HashMap<String, HashMap<String, CachedResponse>>,
}

impl ConstRouter {
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a const route. Returns `Err` if a route for the same
    /// `(method, path)` already exists.
    pub fn insert(
        &mut self,
        method: &str,
        path: &str,
        response: RivexResponse,
    ) -> Result<(), ConstInsertError> {
        let method = method.to_ascii_uppercase();
        let entry = self.by_method.entry(method.clone()).or_default();
        if entry.contains_key(path) {
            return Err(ConstInsertError {
                message: format!("duplicate const route: {} {}", method, path),
            });
        }
        // Pre-encode the HTTP/1.1 wire response. This is the bytes
        // `HTTP/1.1 200 OK\r\ncontent-type: …\r\ncontent-length: N\r\n
        // connection: keep-alive\r\n\r\n<body>`. We do this encoding
        // at INSERT time so the per-request cost is one
        // `Bytes::clone` (a refcount bump) plus a single
        // `write_all()` syscall.
        let pre_encoded = encode_response(
            response.status.as_u16(),
            &response.headers,
            &response.body,
        );
        let cached = CachedResponse {
            status: response.status,
            headers: response.headers,
            body: response.body,
            pre_encoded_http11: pre_encoded,
        };
        entry.insert(path.to_string(), cached);
        Ok(())
    }

    /// Look up a const response. O(1) — no trie walk, no param parsing.
    pub fn get(&self, method: &Method, path: &str) -> Option<&CachedResponse> {
        let method = method.as_str();
        self.by_method
            .get(method)
            .and_then(|by_path| by_path.get(path))
    }

    pub fn is_empty(&self) -> bool {
        self.by_method.values().all(|m| m.is_empty())
    }

    pub fn len(&self) -> usize {
        self.by_method.values().map(|m| m.len()).sum()
    }

    /// All registered HTTP methods (uppercase), for iteration.
    pub fn methods(&self) -> Vec<String> {
        self.by_method.keys().cloned().collect()
    }

    /// All registered paths for a given method, for iteration.
    pub fn paths(&self, method: &str) -> Vec<String> {
        self.by_method
            .get(method)
            .map(|m| m.keys().cloned().collect())
            .unwrap_or_default()
    }
}

/// Pre-baked HTTP/1.1 status line for the common status codes.
/// Avoids the `format!("HTTP/1.1 {} {}\r\n", code, reason)`
/// allocation on every response.
fn status_line(code: u16) -> &'static [u8] {
    match code {
        200 => b"HTTP/1.1 200 OK\r\n",
        201 => b"HTTP/1.1 201 Created\r\n",
        204 => b"HTTP/1.1 204 No Content\r\n",
        301 => b"HTTP/1.1 301 Moved Permanently\r\n",
        302 => b"HTTP/1.1 302 Found\r\n",
        304 => b"HTTP/1.1 304 Not Modified\r\n",
        400 => b"HTTP/1.1 400 Bad Request\r\n",
        401 => b"HTTP/1.1 401 Unauthorized\r\n",
        403 => b"HTTP/1.1 403 Forbidden\r\n",
        404 => b"HTTP/1.1 404 Not Found\r\n",
        405 => b"HTTP/1.1 405 Method Not Allowed\r\n",
        409 => b"HTTP/1.1 409 Conflict\r\n",
        422 => b"HTTP/1.1 422 Unprocessable Entity\r\n",
        429 => b"HTTP/1.1 429 Too Many Requests\r\n",
        500 => b"HTTP/1.1 500 Internal Server Error\r\n",
        502 => b"HTTP/1.1 502 Bad Gateway\r\n",
        503 => b"HTTP/1.1 503 Service Un Found\r\n",
        _ => b"HTTP/1.1 \r\n", // Caller fills in the code/reason.
    }
}

/// Build the full HTTP/1.1 wire response once, at insert time:
/// `status line + headers + \r\n + content-length + connection + \r\n + body`.
///
/// Called from the const-route fast path in the sync server.
/// The pre-encoded `Bytes` is `clone()`'d per request — that's a
/// refcount bump, zero allocation.
pub fn encode_response(status: u16, headers: &HeaderMap, body: &[u8]) -> bytes::Bytes {
    let mut len: usize = status_line(status).len();
    for (name, value) in headers.iter() {
        len += name.as_str().len() + 2 + value.len() + 2; // "name: value\r\n"
    }
    // "content-length: NNN\r\nconnection: close\r\n\r\n"
    let body_len_digits = digit_count(body.len());
    len += 16 + body_len_digits + 23 + 2;
    len += body.len();

    let mut out: Vec<u8> = Vec::with_capacity(len);
    out.extend_from_slice(status_line(status));
    for (name, value) in headers.iter() {
        out.extend_from_slice(name.as_str().as_bytes());
        out.extend_from_slice(b": ");
        out.extend_from_slice(value.as_bytes());
        out.extend_from_slice(b"\r\n");
    }
    out.extend_from_slice(b"content-length: ");
    let mut len_buf = [0u8; 20];
    let len_str = {
        let mut n = body.len();
        let mut i = len_buf.len();
        if n == 0 {
            i -= 1;
            len_buf[i] = b'0';
        } else {
            while n > 0 {
                i -= 1;
                len_buf[i] = b'0' + (n % 10) as u8;
                n /= 10;
            }
        }
        &len_buf[i..]
    };
    out.extend_from_slice(len_str);
    out.extend_from_slice(b"\r\nconnection: keep-alive\r\n\r\n");
    out.extend_from_slice(body);
    bytes::Bytes::from(out)
}

fn digit_count(n: usize) -> usize {
    if n == 0 {
        return 1;
    }
    let mut count = 0;
    let mut n = n;
    while n > 0 {
        count += 1;
        n /= 10;
    }
    count
}

#[derive(Debug)]
pub struct ConstInsertError {
    pub message: String,
}

impl std::fmt::Display for ConstInsertError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for ConstInsertError {}

#[cfg(test)]
mod tests {
    use super::*;
    use bytes::Bytes;
    use http::{HeaderName, HeaderValue};

    fn ok_response() -> RivexResponse {
        let mut h = HeaderMap::new();
        h.insert(
            HeaderName::from_static("content-type"),
            HeaderValue::from_static("text/plain"),
        );
        RivexResponse {
            status: StatusCode::OK,
            headers: h,
            body: Bytes::from_static(b"hello"),
        }
    }

    #[test]
    fn test_insert_and_get() {
        let mut r = ConstRouter::new();
        r.insert("GET", "/health", ok_response()).unwrap();
        let m = Method::GET;
        let cached = r.get(&m, "/health").unwrap();
        assert_eq!(cached.status, StatusCode::OK);
        assert_eq!(cached.body.as_ref(), b"hello");
        // The pre-encoded response should start with the status line.
        assert!(cached.pre_encoded_http11.starts_with(b"HTTP/1.1 200 OK\r\n"));
    }

    #[test]
    fn test_method_case_insensitive() {
        let mut r = ConstRouter::new();
        r.insert("get", "/health", ok_response()).unwrap();
        let m = Method::GET;
        assert!(r.get(&m, "/health").is_some());
    }

    #[test]
    fn test_missing_returns_none() {
        let r = ConstRouter::new();
        let m = Method::GET;
        assert!(r.get(&m, "/missing").is_none());
    }

    #[test]
    fn test_wrong_method_returns_none() {
        let mut r = ConstRouter::new();
        r.insert("GET", "/health", ok_response()).unwrap();
        let m = Method::POST;
        assert!(r.get(&m, "/health").is_none());
    }

    #[test]
    fn test_duplicate_insert_errors() {
        let mut r = ConstRouter::new();
        r.insert("GET", "/health", ok_response()).unwrap();
        let result = r.insert("GET", "/health", ok_response());
        assert!(result.is_err());
    }

    #[test]
    fn test_empty_and_len() {
        let mut r = ConstRouter::new();
        assert!(r.is_empty());
        assert_eq!(r.len(), 0);
        r.insert("GET", "/a", ok_response()).unwrap();
        r.insert("GET", "/b", ok_response()).unwrap();
        r.insert("POST", "/a", ok_response()).unwrap();
        assert!(!r.is_empty());
        assert_eq!(r.len(), 3);
    }

    #[test]
    fn test_encode_response_includes_body() {
        let mut h = HeaderMap::new();
        h.insert(
            HeaderName::from_static("content-type"),
            HeaderValue::from_static("application/json"),
        );
        let body = b"{\"hello\":\"world\"}";
        let pre = encode_response(200, &h, body);
        let s = std::str::from_utf8(&pre).unwrap();
        assert!(s.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(s.contains("content-type: application/json\r\n"));
        assert!(s.contains("content-length: 17\r\n"));
        assert!(s.contains("connection: keep-alive\r\n"));
        assert!(s.ends_with("{\"hello\":\"world\"}"));
    }
}
