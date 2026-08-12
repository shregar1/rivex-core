use bytes::Bytes;
use http::{Extensions, HeaderMap, Method, Uri};
use std::collections::HashMap;
use std::net::SocketAddr;

pub struct RivexRequest {
    pub method: Method,
    pub uri: Uri,
    pub headers: HeaderMap,
    pub body: Bytes,
    pub path_params: HashMap<String, String>,
    pub remote_addr: Option<SocketAddr>,
    extensions: Extensions,
}

impl RivexRequest {
    pub fn new(method: Method, uri: Uri, headers: HeaderMap, body: Bytes) -> Self {
        Self {
            method,
            uri,
            headers,
            body,
            path_params: HashMap::new(),
            remote_addr: None,
            extensions: Extensions::new(),
        }
    }

    pub fn path(&self) -> &str {
        self.uri.path()
    }

    pub fn query_string(&self) -> &str {
        self.uri.query().unwrap_or("")
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).and_then(|v| v.to_str().ok())
    }

    pub fn content_type(&self) -> Option<&str> {
        self.header("content-type")
    }

    pub fn content_length(&self) -> Option<u64> {
        self.header("content-length").and_then(|v| v.parse().ok())
    }

    pub fn extension<T: Send + Sync + 'static>(&self) -> Option<&T> {
        self.extensions.get::<T>()
    }

    pub fn set_extension<T: Clone + Send + Sync + 'static>(&mut self, val: T) {
        self.extensions.insert(val);
    }

    pub fn with_path_params(mut self, params: HashMap<String, String>) -> Self {
        self.path_params = params;
        self
    }

    pub fn with_remote_addr(mut self, addr: SocketAddr) -> Self {
        self.remote_addr = Some(addr);
        self
    }
}

// ─── Free helpers ──────────────────────────────────────────────

/// Mint a fresh URN-style identifier of the form
/// ``urn:rivex:<unix_ms>:<random_hex>``. Used to stamp envelopes
/// (transactionUrn / referenceUrn) and to back the exception-
/// handler middleware's correlation URN.
///
/// Not cryptographically random; sufficient for log correlation
/// within a single process. Replace with a UUID-backed
/// implementation if your compliance regime requires stronger
/// guarantees.
pub fn mint_urn() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::SystemTime;

    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let ms = SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    let count = COUNTER.fetch_add(1, Ordering::Relaxed);
    let suffix = format!("{:x}{:x}", ms.rotate_left(11) ^ count, count.rotate_left(7));
    format!("urn:rivex:{ms:x}:{suffix}")
}

/// Mint a reference URN — the secondary identifier an audited
/// mutation attaches to itself (e.g. ``"order:create:42"``).
/// Caller passes their own domain tag.
pub fn mint_reference_urn(domain: &str, identifier: &str) -> String {
    format!("urn:rivex:ref:{domain}:{identifier}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytes::Bytes;
    use http::{HeaderMap, HeaderValue, Method, Uri};
    use std::collections::HashMap;
    use std::net::SocketAddr;

    fn make_request(method: Method, uri: &str) -> RivexRequest {
        RivexRequest::new(
            method,
            uri.parse::<Uri>().unwrap(),
            HeaderMap::new(),
            Bytes::new(),
        )
    }

    #[test]
    fn test_new_request() {
        let req = make_request(Method::GET, "/test?q=1");
        assert_eq!(req.method, Method::GET);
        assert_eq!(req.path(), "/test");
        assert_eq!(req.query_string(), "q=1");
    }

    #[test]
    fn test_path_returns_uri_path() {
        let req = make_request(Method::GET, "/hello/world");
        assert_eq!(req.path(), "/hello/world");
    }

    #[test]
    fn test_query_string_empty() {
        let req = make_request(Method::GET, "/no-query");
        assert_eq!(req.query_string(), "");
    }

    #[test]
    fn test_query_string_present() {
        let req = make_request(Method::GET, "/search?q=rust&limit=10");
        assert_eq!(req.query_string(), "q=rust&limit=10");
    }

    #[test]
    fn test_header_returns_value() {
        let mut headers = HeaderMap::new();
        headers.insert("x-custom", HeaderValue::from_static("my-value"));
        let req = RivexRequest::new(Method::GET, "/".parse().unwrap(), headers, Bytes::new());
        assert_eq!(req.header("x-custom"), Some("my-value"));
    }

    #[test]
    fn test_header_missing_returns_none() {
        let req = make_request(Method::GET, "/");
        assert!(req.header("nonexistent").is_none());
    }

    #[test]
    fn test_content_type() {
        let mut headers = HeaderMap::new();
        headers.insert("content-type", HeaderValue::from_static("application/json"));
        let req = RivexRequest::new(Method::POST, "/".parse().unwrap(), headers, Bytes::new());
        assert_eq!(req.content_type(), Some("application/json"));
    }

    #[test]
    fn test_content_length() {
        let mut headers = HeaderMap::new();
        headers.insert("content-length", HeaderValue::from_static("42"));
        let req = RivexRequest::new(Method::GET, "/".parse().unwrap(), headers, Bytes::new());
        assert_eq!(req.content_length(), Some(42));
    }

    #[test]
    fn test_content_length_missing() {
        let req = make_request(Method::GET, "/");
        assert_eq!(req.content_length(), None);
    }

    #[test]
    fn test_extension_set_and_get() {
        let mut req = make_request(Method::GET, "/");
        req.set_extension(42u32);
        assert_eq!(req.extension::<u32>(), Some(&42u32));
    }

    #[test]
    fn test_extension_missing() {
        let req = make_request(Method::GET, "/");
        assert_eq!(req.extension::<u32>(), None);
    }

    #[test]
    fn test_with_path_params() {
        let mut params = HashMap::new();
        params.insert("id".to_string(), "123".to_string());
        let req = make_request(Method::GET, "/users/123").with_path_params(params);
        assert_eq!(req.path_params.get("id"), Some(&"123".to_string()));
    }

    #[test]
    fn test_with_remote_addr() {
        let addr: SocketAddr = "127.0.0.1:8080".parse().unwrap();
        let req = make_request(Method::GET, "/").with_remote_addr(addr);
        assert_eq!(req.remote_addr, Some(addr));
    }
}
