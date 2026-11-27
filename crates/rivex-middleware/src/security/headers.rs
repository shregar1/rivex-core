use crate::abstraction::MiddlewareTrait;
use super::abstraction::SecurityMiddlewareTrait;
use crate::pipeline::{Middleware, Next};
use rivex_constant::{SecurityHeader, SecurityHeaderValue};
use rivex_http::{BoxFuture, HeaderValue, Request, Response};
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct SecurityHeadersConfig {
    /// Content-Security-Policy value. Empty => header is not emitted.
    pub content_security_policy: String,
    /// X-Frame-Options value. None => header is not emitted.
    pub x_frame_options: Option<String>,
    /// X-Content-Type-Options value. None => header is not emitted.
    pub x_content_type_options: Option<String>,
    /// Referrer-Policy value. None => header is not emitted.
    pub referrer_policy: Option<String>,
    /// Permissions-Policy directives, flattened into a single
    /// header value. None => header is not emitted.
    pub permissions_policy: HashMap<String, Vec<String>>,
    /// Cross-Origin-Opener-Policy value. None => header is not emitted.
    pub coop: Option<String>,
    /// Cross-Origin-Resource-Policy value. None => header is not emitted.
    pub corp: Option<String>,
    /// Cross-Origin-Embedder-Policy value. None => header is not emitted.
    pub coep: Option<String>,
}

impl Default for SecurityHeadersConfig {
    fn default() -> Self {
        Self {
            content_security_policy: "default-src 'self'".to_string(),
            x_frame_options: Some(SecurityHeaderValue::DENY.to_string()),
            x_content_type_options: Some(SecurityHeaderValue::NOSNIFF.to_string()),
            referrer_policy: Some(SecurityHeaderValue::STRICT_ORIGIN_WHEN_CROSS_ORIGIN.to_string()),
            permissions_policy: HashMap::new(),
            coop: Some(SecurityHeaderValue::SAME_ORIGIN.to_string()),
            corp: Some(SecurityHeaderValue::SAME_ORIGIN.to_string()),
            coep: None,
        }
    }
}

#[derive(Clone)]
pub struct SecurityHeadersMiddleware {
    config: SecurityHeadersConfig,
}

impl SecurityHeadersMiddleware {
    pub fn new() -> Self {
        Self {
            config: SecurityHeadersConfig::default(),
        }
    }

    pub fn with_config(config: SecurityHeadersConfig) -> Self {
        Self { config }
    }

    pub fn builder() -> SecurityHeadersBuilder {
        SecurityHeadersBuilder::default()
    }

    fn render_permissions_policy(&self) -> Option<String> {
        if self.config.permissions_policy.is_empty() {
            return None;
        }
        // Each feature becomes either `feature=()` (deny all) or
        // `feature=(allow1 allow2)`. Keys without explicit allow list
        // are written as `feature=()`.
        let mut parts: Vec<String> = self
            .config
            .permissions_policy
            .iter()
            .map(|(feature, allow)| {
                if allow.is_empty() {
                    format!("{feature}=()")
                } else {
                    format!("{feature}=({})", allow.join(" "))
                }
            })
            .collect();
        // Deterministic header value for snapshot tests.
        parts.sort();
        Some(parts.join(", "))
    }
}

impl Default for SecurityHeadersMiddleware {
    fn default() -> Self {
        Self::new()
    }
}

impl MiddlewareTrait for SecurityHeadersMiddleware {
    fn middleware_kind(&self) -> &'static str {
        "security_headers"
    }
}

impl SecurityMiddlewareTrait for SecurityHeadersMiddleware {
    fn security_kind(&self) -> &'static str {
        "headers"
    }
}

impl Middleware for SecurityHeadersMiddleware {
    fn process<'a>(
        &'a self,
        request: Request,
        next: Next<'a>,
    ) -> BoxFuture<'a, Response> {
        Box::pin(async move {
            let mut response = next.run(request).await;
            let headers = response.headers_mut();

            if !self.config.content_security_policy.is_empty() {
                if let Ok(v) = HeaderValue::from_str(&self.config.content_security_policy) {
                    headers.insert(SecurityHeader::CONTENT_SECURITY_POLICY, v);
                }
            }
            if let Some(v) = &self.config.x_frame_options {
                if let Ok(hv) = HeaderValue::from_str(v) {
                    headers.insert(SecurityHeader::X_FRAME_OPTIONS, hv);
                }
            }
            if let Some(v) = &self.config.x_content_type_options {
                if let Ok(hv) = HeaderValue::from_str(v) {
                    headers.insert(SecurityHeader::X_CONTENT_TYPE_OPTIONS, hv);
                }
            }
            if let Some(v) = &self.config.referrer_policy {
                if let Ok(hv) = HeaderValue::from_str(v) {
                    headers.insert(SecurityHeader::REFERRER_POLICY, hv);
                }
            }
            if let Some(value) = self.render_permissions_policy() {
                if let Ok(hv) = HeaderValue::from_str(&value) {
                    headers.insert(SecurityHeader::PERMISSIONS_POLICY, hv);
                }
            }
            if let Some(v) = &self.config.coop {
                if let Ok(hv) = HeaderValue::from_str(v) {
                    headers.insert(SecurityHeader::CROSS_ORIGIN_OPENER_POLICY, hv);
                }
            }
            if let Some(v) = &self.config.corp {
                if let Ok(hv) = HeaderValue::from_str(v) {
                    headers.insert(SecurityHeader::CROSS_ORIGIN_RESOURCE_POLICY, hv);
                }
            }
            if let Some(v) = &self.config.coep {
                if let Ok(hv) = HeaderValue::from_str(v) {
                    headers.insert(SecurityHeader::CROSS_ORIGIN_EMBEDDER_POLICY, hv);
                }
            }
            response
        })
    }
}

/// Fluent builder mirroring the security.rs pattern used elsewhere
/// in this crate.
#[derive(Default)]
pub struct SecurityHeadersBuilder {
    config: SecurityHeadersConfig,
}

impl SecurityHeadersBuilder {
    pub fn content_security_policy(mut self, value: impl Into<String>) -> Self {
        self.config.content_security_policy = value.into();
        self
    }

    pub fn x_frame_options(mut self, value: impl Into<String>) -> Self {
        self.config.x_frame_options = Some(value.into());
        self
    }

    pub fn disable_x_frame_options(mut self) -> Self {
        self.config.x_frame_options = None;
        self
    }

    pub fn x_content_type_options(mut self, value: impl Into<String>) -> Self {
        self.config.x_content_type_options = Some(value.into());
        self
    }

    pub fn referrer_policy(mut self, value: impl Into<String>) -> Self {
        self.config.referrer_policy = Some(value.into());
        self
    }

    pub fn permissions_policy(
        mut self,
        feature: impl Into<String>,
        allow: Vec<String>,
    ) -> Self {
        self.config
            .permissions_policy
            .insert(feature.into(), allow);
        self
    }

    pub fn coop(mut self, value: impl Into<String>) -> Self {
        self.config.coop = Some(value.into());
        self
    }

    pub fn corp(mut self, value: impl Into<String>) -> Self {
        self.config.corp = Some(value.into());
        self
    }

    pub fn coep(mut self, value: impl Into<String>) -> Self {
        self.config.coep = Some(value.into());
        self
    }

    pub fn build(self) -> SecurityHeadersMiddleware {
        SecurityHeadersMiddleware::with_config(self.config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pipeline::Next;
    use rivex_http::{Bytes, Method, Request, Response, StatusCode, URI};

    fn make_request() -> Request {
        Request::new(
            Method::GET,
            URI::from_static("/test"),
            Default::default(),
            Bytes::new(),
        )
    }

    fn endpoint(
    ) -> impl Fn(Request) -> rivex_http::BoxFuture<'static, Response> + Send + Sync {
        |_| Box::pin(async { Response::new(StatusCode::OK) })
    }

    #[test]
    fn default_config_emits_safe_baseline() {
        let mw = SecurityHeadersMiddleware::new();
        let c = &mw.config;
        assert_eq!(c.content_security_policy, "default-src 'self'");
        assert_eq!(c.x_frame_options.as_deref(), Some(SecurityHeaderValue::DENY));
        assert_eq!(c.x_content_type_options.as_deref(), Some(SecurityHeaderValue::NOSNIFF));
        assert_eq!(c.referrer_policy.as_deref(), Some(SecurityHeaderValue::STRICT_ORIGIN_WHEN_CROSS_ORIGIN));
        assert!(c.permissions_policy.is_empty());
        assert_eq!(c.coop.as_deref(), Some(SecurityHeaderValue::SAME_ORIGIN));
        assert_eq!(c.corp.as_deref(), Some(SecurityHeaderValue::SAME_ORIGIN));
        assert!(c.coep.is_none());
    }

    #[tokio::test]
    async fn baseline_headers_added_to_response() {
        let mw = SecurityHeadersMiddleware::new();
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(make_request(), next).await;

        assert_eq!(
            resp.headers
                .get("Content-Security-Policy")
                .unwrap()
                .to_str()
                .unwrap(),
            "default-src 'self'"
        );
        assert_eq!(
            resp.headers
                .get("X-Frame-Options")
                .unwrap()
                .to_str()
                .unwrap(),
            SecurityHeaderValue::DENY
        );
        assert_eq!(
            resp.headers
                .get("X-Content-Type-Options")
                .unwrap()
                .to_str()
                .unwrap(),
            "nosniff"
        );
        assert_eq!(
            resp.headers
                .get("Referrer-Policy")
                .unwrap()
                .to_str()
                .unwrap(),
            "strict-origin-when-cross-origin"
        );
        assert_eq!(
            resp.headers
                .get("Cross-Origin-Opener-Policy")
                .unwrap()
                .to_str()
                .unwrap(),
            "same-origin"
        );
        assert_eq!(
            resp.headers
                .get("Cross-Origin-Resource-Policy")
                .unwrap()
                .to_str()
                .unwrap(),
            "same-origin"
        );
        assert!(resp.headers.get("Cross-Origin-Embedder-Policy").is_none());
        assert!(resp.headers.get("Permissions-Policy").is_none());
        // Never emits HSTS — separate middleware.
        assert!(resp.headers.get("Strict-Transport-Security").is_none());
    }

    #[tokio::test]
    async fn empty_csp_omits_header() {
        let config = SecurityHeadersConfig {
            content_security_policy: String::new(),
            ..SecurityHeadersConfig::default()
        };
        let mw = SecurityHeadersMiddleware::with_config(config);
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(make_request(), next).await;
        assert!(resp.headers.get("Content-Security-Policy").is_none());
    }

    #[tokio::test]
    async fn disabled_x_frame_options_skips_header() {
        let mw = SecurityHeadersMiddleware::builder()
            .disable_x_frame_options()
            .build();
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(make_request(), next).await;
        assert!(resp.headers.get("X-Frame-Options").is_none());
    }

    #[tokio::test]
    async fn permissions_policy_renders_sorted_and_empty_is_denied() {
        let mw = SecurityHeadersMiddleware::builder()
            .permissions_policy("camera", vec!["self".to_string()])
            .permissions_policy("microphone", vec![])
            .build();
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(make_request(), next).await;
        let value = resp
            .headers
            .get("Permissions-Policy")
            .unwrap()
            .to_str()
            .unwrap();
        // Sorted alphabetically: camera before microphone.
        assert_eq!(value, "camera=(self), microphone=()");
    }

    #[tokio::test]
    async fn coep_opt_in() {
        let mw = SecurityHeadersMiddleware::builder()
            .coep("require-corp")
            .build();
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(make_request(), next).await;
        assert_eq!(
            resp.headers
                .get("Cross-Origin-Embedder-Policy")
                .unwrap()
                .to_str()
                .unwrap(),
            "require-corp"
        );
    }
}
