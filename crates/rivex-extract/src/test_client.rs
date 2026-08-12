//! `TestClient` for testing Rivex endpoints in-process.

use rivex_http::{HeaderMap, HeaderValue, Method, RivexRequest, RivexResponse, StatusCode};
use rivex_server::HandlerFn;
use bytes::Bytes;
use serde::de::DeserializeOwned;
use serde::Serialize;

/// In-process HTTP test client for Rivex handlers.
pub struct TestClient {
    handler: HandlerFn,
}

impl TestClient {
    /// Create a test client from a `HandlerFn`.
    pub fn new(handler: HandlerFn) -> Self {
        Self { handler }
    }

    /// Perform a GET request.
    pub async fn get(&self, uri: &str) -> TestResponse {
        self.request(Method::GET, uri, HeaderMap::new(), Bytes::new()).await
    }

    /// Perform a POST request with JSON body.
    pub async fn post_json<T: Serialize>(&self, uri: &str, body: &T) -> TestResponse {
        let mut headers = HeaderMap::new();
        headers.insert(
            http::header::CONTENT_TYPE,
            HeaderValue::from_static("application/json"),
        );
        let bytes = serde_json::to_vec(body).unwrap_or_default();
        self.request(Method::POST, uri, headers, Bytes::from(bytes)).await
    }

    /// Execute request against the handler.
    pub async fn request(
        &self,
        method: Method,
        uri: &str,
        headers: HeaderMap,
        body: Bytes,
    ) -> TestResponse {
        let parsed_uri = uri.parse::<http::Uri>().expect("valid uri");
        let req = RivexRequest::new(method, parsed_uri, headers, body);
        let resp = (self.handler)(req).await.into_full();
        TestResponse { resp }
    }
}

/// Response returned by `TestClient`.
pub struct TestResponse {
    resp: RivexResponse,
}

impl TestResponse {
    /// Check HTTP status code.
    pub fn status(&self) -> StatusCode {
        self.resp.status
    }

    /// Get raw body bytes.
    pub fn body_bytes(&self) -> &Bytes {
        &self.resp.body
    }

    /// Get body as UTF-8 string.
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.resp.body).into_owned()
    }

    /// Deserialize body as JSON.
    pub fn json<T: DeserializeOwned>(&self) -> T {
        serde_json::from_slice(&self.resp.body).expect("valid JSON response")
    }

    /// Assert HTTP status code matches expected.
    pub fn assert_status(&self, expected: StatusCode) -> &Self {
        assert_eq!(
            self.resp.status, expected,
            "expected status {}, got {}",
            expected, self.resp.status
        );
        self
    }
}
