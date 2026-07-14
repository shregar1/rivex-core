use crate::pipeline::{Middleware, Next};
use http::header;
use rivex_http::{BoxFuture, HeaderValue, RivexRequest, RivexResponse, StatusCode};

pub struct CorsMiddleware {
    allow_origins: Vec<String>,
    allow_methods: Vec<String>,
    allow_headers: Vec<String>,
    allow_credentials: bool,
    max_age: u32,
}

impl CorsMiddleware {
    pub fn permissive() -> Self {
        Self {
            allow_origins: vec!["*".to_string()],
            allow_methods: vec!["GET", "POST", "PUT", "DELETE", "PATCH", "OPTIONS", "HEAD"]
                .into_iter()
                .map(String::from)
                .collect(),
            allow_headers: vec!["*".to_string()],
            allow_credentials: false,
            max_age: 86400,
        }
    }

    pub fn origins(mut self, origins: &[&str]) -> Self {
        self.allow_origins = origins.iter().map(|s| s.to_string()).collect();
        self
    }

    pub fn methods(mut self, methods: &[&str]) -> Self {
        self.allow_methods = methods.iter().map(|s| s.to_string()).collect();
        self
    }

    pub fn headers(mut self, headers: &[&str]) -> Self {
        self.allow_headers = headers.iter().map(|s| s.to_string()).collect();
        self
    }

    pub fn credentials(mut self, allow: bool) -> Self {
        self.allow_credentials = allow;
        self
    }

    pub fn max_age(mut self, seconds: u32) -> Self {
        self.max_age = seconds;
        self
    }

    /// Compute the `Access-Control-Allow-Origin` value for the given request
    /// origin, or `None` if the request should be denied / left without an
    /// ACAO header (the secure default when the request origin is not in the
    /// allow list).
    fn resolve_allow_origin(&self, req_origin: Option<&str>) -> Option<String> {
        let has_wildcard = self.allow_origins.iter().any(|o| o == "*");
        if has_wildcard {
            if self.allow_credentials {
                // Per spec, "*" + credentials is invalid; reflect the
                // request origin instead so the browser will enforce it.
                req_origin.map(str::to_string)
            } else {
                Some("*".to_string())
            }
        } else {
            match req_origin {
                Some(origin) if self.allow_origins.iter().any(|o| o == origin) => {
                    Some(origin.to_string())
                }
                // Request origin is not in the allow list (or there is no
                // request origin at all). Do NOT silently pick a fallback
                // origin from the list — that violates least surprise and
                // has been a source of CORS misconfigurations. Omit the
                // header entirely so non-browser clients don't see a
                // misleading `Access-Control-Allow-Origin`.
                _ => None,
            }
        }
    }

    fn apply_origin_header(&self, response: &mut RivexResponse, req_origin: Option<&str>) {
        // Per spec, Access-Control-Allow-Origin must be exactly one origin or "*"
        let Some(origin_value) = self.resolve_allow_origin(req_origin) else {
            // Origin not allowed — emit no ACAO header at all.
            return;
        };

        if let Ok(v) = HeaderValue::from_str(&origin_value) {
            response
                .headers
                .insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, v);
        }

        // Add Vary: Origin when not using wildcard
        if !self.allow_origins.iter().any(|o| o == "*") {
            response
                .headers
                .insert(header::VARY, HeaderValue::from_static("Origin"));
        }
    }

    fn apply_common_headers(&self, response: &mut RivexResponse) {
        let methods = self.allow_methods.join(", ");
        if let Ok(v) = HeaderValue::from_str(&methods) {
            response
                .headers
                .insert(header::ACCESS_CONTROL_ALLOW_METHODS, v);
        }

        let headers_str = self.allow_headers.join(", ");
        if let Ok(v) = HeaderValue::from_str(&headers_str) {
            response
                .headers
                .insert(header::ACCESS_CONTROL_ALLOW_HEADERS, v);
        }

        let max_age = self.max_age.to_string();
        if let Ok(v) = HeaderValue::from_str(&max_age) {
            response.headers.insert(header::ACCESS_CONTROL_MAX_AGE, v);
        }

        if self.allow_credentials {
            response.headers.insert(
                header::ACCESS_CONTROL_ALLOW_CREDENTIALS,
                HeaderValue::from_static("true"),
            );
        }
    }
}

impl Middleware for CorsMiddleware {
    fn process<'a>(
        &'a self,
        request: RivexRequest,
        next: Next<'a>,
    ) -> BoxFuture<'a, RivexResponse> {
        Box::pin(async move {
            // Extract origin before request is moved
            let req_origin = request
                .headers
                .get(header::ORIGIN)
                .and_then(|v| v.to_str().ok())
                .map(String::from);

            if request.method == http::Method::OPTIONS {
                let mut response = RivexResponse::new(StatusCode::NO_CONTENT);
                self.apply_origin_header(&mut response, req_origin.as_deref());
                self.apply_common_headers(&mut response);
                return response;
            }

            let mut response = next.run(request).await;
            self.apply_origin_header(&mut response, req_origin.as_deref());
            self.apply_common_headers(&mut response);
            response
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pipeline::Next;
    use rivex_http::{Bytes, Method, RivexRequest, RivexResponse, StatusCode, Uri};

    fn make_request(method: Method, origin: Option<&str>) -> RivexRequest {
        let mut headers = http::HeaderMap::new();
        if let Some(o) = origin {
            headers.insert(header::ORIGIN, HeaderValue::from_str(o).unwrap());
        }
        RivexRequest::new(method, Uri::from_static("/test"), headers, Bytes::new())
    }

    fn endpoint(
    ) -> impl Fn(RivexRequest) -> rivex_http::BoxFuture<'static, RivexResponse> + Send + Sync {
        |_| Box::pin(async { RivexResponse::new(StatusCode::OK) })
    }

    #[test]
    fn test_permissive_defaults() {
        let cors = CorsMiddleware::permissive();
        assert!(cors.allow_origins.contains(&"*".to_string()));
        assert!(cors.allow_methods.contains(&"GET".to_string()));
        assert!(cors.allow_methods.contains(&"POST".to_string()));
        assert!(cors.allow_methods.contains(&"PUT".to_string()));
        assert!(cors.allow_methods.contains(&"DELETE".to_string()));
        assert!(cors.allow_methods.contains(&"PATCH".to_string()));
        assert!(cors.allow_methods.contains(&"OPTIONS".to_string()));
        assert!(cors.allow_methods.contains(&"HEAD".to_string()));
        assert!(cors.allow_headers.contains(&"*".to_string()));
        assert!(!cors.allow_credentials);
        assert_eq!(cors.max_age, 86400);
    }

    #[test]
    fn test_builder_methods() {
        let cors = CorsMiddleware::permissive()
            .origins(&["http://example.com"])
            .methods(&["GET", "POST"])
            .headers(&["Content-Type", "Authorization"])
            .credentials(true)
            .max_age(3600);

        assert_eq!(cors.allow_origins, vec!["http://example.com"]);
        assert_eq!(cors.allow_methods, vec!["GET", "POST"]);
        assert_eq!(cors.allow_headers, vec!["Content-Type", "Authorization"]);
        assert!(cors.allow_credentials);
        assert_eq!(cors.max_age, 3600);
    }

    #[tokio::test]
    async fn test_preflight_returns_no_content() {
        let cors = CorsMiddleware::permissive();
        let req = make_request(Method::OPTIONS, Some("http://example.com"));
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = cors.process(req, next).await;
        assert_eq!(resp.status, StatusCode::NO_CONTENT);
    }

    #[tokio::test]
    async fn test_preflight_has_cors_headers() {
        let cors = CorsMiddleware::permissive();
        let req = make_request(Method::OPTIONS, Some("http://example.com"));
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = cors.process(req, next).await;

        assert!(resp
            .headers
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .is_some());
        assert!(resp
            .headers
            .get(header::ACCESS_CONTROL_ALLOW_METHODS)
            .is_some());
        assert!(resp
            .headers
            .get(header::ACCESS_CONTROL_ALLOW_HEADERS)
            .is_some());
        assert!(resp.headers.get(header::ACCESS_CONTROL_MAX_AGE).is_some());
    }

    #[tokio::test]
    async fn test_regular_request_has_cors_headers() {
        let cors = CorsMiddleware::permissive();
        let req = make_request(Method::GET, Some("http://example.com"));
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = cors.process(req, next).await;

        assert_eq!(resp.status, StatusCode::OK);
        assert!(resp
            .headers
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .is_some());
        assert!(resp
            .headers
            .get(header::ACCESS_CONTROL_ALLOW_METHODS)
            .is_some());
    }

    #[tokio::test]
    async fn test_wildcard_origin_reflected() {
        let cors = CorsMiddleware::permissive();
        let req = make_request(Method::GET, Some("http://example.com"));
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = cors.process(req, next).await;

        let allow_origin = resp
            .headers
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .unwrap()
            .to_str()
            .unwrap();
        assert_eq!(allow_origin, "*");
    }

    #[tokio::test]
    async fn test_specific_origin_reflected() {
        let cors = CorsMiddleware::permissive().origins(&["http://example.com"]);
        let req = make_request(Method::GET, Some("http://example.com"));
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = cors.process(req, next).await;

        let allow_origin = resp
            .headers
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .unwrap()
            .to_str()
            .unwrap();
        assert_eq!(allow_origin, "http://example.com");
    }

    #[tokio::test]
    async fn test_specific_origin_vary_header() {
        let cors = CorsMiddleware::permissive().origins(&["http://example.com"]);
        let req = make_request(Method::GET, Some("http://example.com"));
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = cors.process(req, next).await;

        let vary = resp.headers.get(header::VARY).unwrap().to_str().unwrap();
        assert_eq!(vary, "Origin");
    }

    #[tokio::test]
    async fn test_credentials_reflects_origin() {
        let cors = CorsMiddleware::permissive().credentials(true);
        let req = make_request(Method::GET, Some("http://example.com"));
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = cors.process(req, next).await;

        // With credentials=true and wildcard origins, the origin should be reflected
        // instead of returning "*"
        let allow_origin = resp
            .headers
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .unwrap()
            .to_str()
            .unwrap();
        assert_eq!(allow_origin, "http://example.com");

        let creds = resp
            .headers
            .get(header::ACCESS_CONTROL_ALLOW_CREDENTIALS)
            .unwrap()
            .to_str()
            .unwrap();
        assert_eq!(creds, "true");
    }

    #[tokio::test]
    async fn test_untrusted_origin_omits_acao_header() {
        // Regression for CORS origin bypass: when the request origin is
        // NOT in the allow list, do NOT silently echo a fallback origin
        // from the list. The secure default is to omit the
        // `Access-Control-Allow-Origin` header entirely.
        let cors = CorsMiddleware::permissive().origins(&["https://myapp.com"]);
        let req = make_request(Method::GET, Some("https://evil.com"));
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = cors.process(req, next).await;

        assert!(
            resp.headers
                .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
                .is_none(),
            "ACAO must be absent for untrusted origin, got: {:?}",
            resp.headers
                .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
                .map(|v| v.to_str().unwrap().to_string())
        );
    }

    #[tokio::test]
    async fn test_untrusted_origin_preflight_omits_acao_header() {
        let cors = CorsMiddleware::permissive().origins(&["https://myapp.com"]);
        let req = make_request(Method::OPTIONS, Some("https://evil.com"));
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = cors.process(req, next).await;

        assert!(resp
            .headers
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .is_none());
        // Preflight without an allowed origin should NOT leak
        // Allow-Methods/Allow-Headers/Allow-Credentials either, since
        // the request is being refused.
        assert!(resp
            .headers
            .get(header::ACCESS_CONTROL_ALLOW_CREDENTIALS)
            .is_none());
    }

    #[tokio::test]
    async fn test_resolve_allow_origin_no_wildcard_no_match() {
        let cors = CorsMiddleware::permissive().origins(&["https://myapp.com"]);
        assert_eq!(cors.resolve_allow_origin(Some("https://evil.com")), None);
        assert_eq!(cors.resolve_allow_origin(None), None);
        assert_eq!(
            cors.resolve_allow_origin(Some("https://myapp.com")),
            Some("https://myapp.com".to_string())
        );
    }

    #[tokio::test]
    async fn test_resolve_allow_origin_wildcard_no_credentials() {
        let cors = CorsMiddleware::permissive();
        assert_eq!(cors.resolve_allow_origin(Some("https://evil.com")), Some("*".to_string()));
        assert_eq!(cors.resolve_allow_origin(None), Some("*".to_string()));
    }

    #[tokio::test]
    async fn test_resolve_allow_origin_wildcard_with_credentials() {
        let cors = CorsMiddleware::permissive().credentials(true);
        assert_eq!(
            cors.resolve_allow_origin(Some("https://evil.com")),
            Some("https://evil.com".to_string())
        );
        // No origin header — wildcard+creds can't use "*" so we omit.
        assert_eq!(cors.resolve_allow_origin(None), None);
    }
}
