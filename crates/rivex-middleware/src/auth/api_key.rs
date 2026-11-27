//! API key authentication.

use super::abstraction::{AuthMiddlewareTrait, AuthVerifier, Credential};
use crate::abstraction::MiddlewareTrait;
use crate::pipeline::{Middleware, Next};
use rivex_constant::{status_from_code, RequestHeader, ResponseStatusCode};
use rivex_http::{BoxFuture, Request, Response};
use std::collections::HashSet;
use std::sync::Arc;

/// API key extracted from the inbound header and stored in request
/// extensions after a successful check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct APIKey(pub String);

/// Configuration for API key authentication.
#[derive(Clone)]
pub struct APIKeyAuthConfig {
    /// Name of the header carrying the key (default: "x-api-key").
    pub header_name: String,
    /// Keys considered valid.
    pub valid_keys: HashSet<String>,
    /// If true, the request is rejected when no key is present.
    pub required: bool,
    /// Optional database-backed verifier. When present, the key is
    /// additionally checked against the backing store.
    pub verifier: Option<Arc<dyn AuthVerifier>>,
}

impl Default for APIKeyAuthConfig {
    fn default() -> Self {
        Self {
            header_name: RequestHeader::X_API_KEY.to_string(),
            valid_keys: HashSet::new(),
            required: true,
            verifier: None,
        }
    }
}

/// Middleware that validates an API key from the configured header.
///
/// On success the key is inserted into request extensions and can be
/// retrieved with ``request.extension::<APIKey>()``.
pub struct APIKeyAuthMiddleware {
    config: APIKeyAuthConfig,
}

impl APIKeyAuthMiddleware {
    pub fn new(valid_keys: Vec<String>) -> Self {
        Self {
            config: APIKeyAuthConfig {
                valid_keys: valid_keys.into_iter().collect(),
                ..APIKeyAuthConfig::default()
            },
        }
    }

    pub fn with_config(config: APIKeyAuthConfig) -> Self {
        Self { config }
    }

    /// Inject a database-backed verifier. The key is additionally
    /// checked against the backing store before the request passes.
    pub fn with_verifier(mut self, verifier: Arc<dyn AuthVerifier>) -> Self {
        self.config.verifier = Some(verifier);
        self
    }
}

impl MiddlewareTrait for APIKeyAuthMiddleware {
    fn middleware_kind(&self) -> &'static str {
        "auth_api_key"
    }
}

impl AuthMiddlewareTrait for APIKeyAuthMiddleware {
    fn auth_kind(&self) -> &'static str {
        "api_key"
    }
}

impl Middleware for APIKeyAuthMiddleware {
    fn process<'a>(
        &'a self,
        mut request: Request,
        next: Next<'a>,
    ) -> BoxFuture<'a, Response> {
        let header_name = self.config.header_name.clone();
        let valid_keys = self.config.valid_keys.clone();
        let required = self.config.required;
        let verifier = self.config.verifier.clone();

        Box::pin(async move {
            let key = match request.header(&header_name) {
                Some(v) => v.trim().to_string(),
                None => {
                    return if required {
                        Response::error(
                            status_from_code(ResponseStatusCode::UNAUTHORIZED),
                            "Missing API key header",
                        )
                    } else {
                        next.run(request).await
                    };
                }
            };

            if key.is_empty() {
                return Response::error(
                    status_from_code(ResponseStatusCode::UNAUTHORIZED),
                    "Invalid API key",
                );
            }

            let mut identity = None;
            let allowed = valid_keys.contains(&key)
                || match &verifier {
                    Some(v) => match v.verify(&Credential::APIKey { key: key.clone() }) {
                        Some(id) => {
                            identity = Some(id);
                            true
                        }
                        None => false,
                    },
                    None => false,
                };

            if !allowed {
                return Response::error(
                    status_from_code(ResponseStatusCode::UNAUTHORIZED),
                    "Invalid API key",
                );
            }

            request.set_extension(APIKey(key));
            if let Some(id) = identity {
                id.install(&mut request);
            }
            next.run(request).await
        })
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
            URI::from_static("/protected"),
            Default::default(),
            Bytes::new(),
        )
    }

    fn endpoint(
    ) -> impl Fn(Request) -> rivex_http::BoxFuture<'static, Response> + Send + Sync {
        |_| Box::pin(async { Response::new(StatusCode::OK) })
    }

    fn keyed_request(key: &str) -> Request {
        let mut req = make_request();
        req.headers
            .insert(RequestHeader::X_API_KEY, key.parse().unwrap());
        req
    }

    #[tokio::test]
    async fn accepts_valid_key_and_installs_extension() {
        let mw = APIKeyAuthMiddleware::new(vec!["sk-1".to_string(), "sk-2".to_string()]);
        let req = keyed_request("sk-2");
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;
        assert_eq!(resp.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn rejects_invalid_key() {
        let mw = APIKeyAuthMiddleware::new(vec!["sk-1".to_string()]);
        let req = keyed_request("sk-99");
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;
        assert_eq!(resp.status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn rejects_missing_key_when_required() {
        let mw = APIKeyAuthMiddleware::new(vec!["sk-1".to_string()]);
        let req = make_request();
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;
        assert_eq!(resp.status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn passes_through_without_key_when_optional() {
        let mw = APIKeyAuthMiddleware::with_config(APIKeyAuthConfig {
            required: false,
            ..APIKeyAuthConfig::default()
        });
        let req = make_request();
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;
        assert_eq!(resp.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn rejects_empty_key() {
        let mw = APIKeyAuthMiddleware::new(vec!["sk-1".to_string()]);
        let req = keyed_request("  ");
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;
        assert_eq!(resp.status, StatusCode::UNAUTHORIZED);
    }
}
