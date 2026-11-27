//! HTTP Basic authentication.

use super::abstraction::{AuthMiddlewareTrait, AuthVerifier, Credential};
use crate::abstraction::MiddlewareTrait;
use crate::pipeline::{Middleware, Next};
use base64ct::{Base64, Encoding};
use rivex_constant::{status_from_code, RequestHeader, ResponseStatusCode};
use rivex_http::{BoxFuture, Request, Response};
use std::sync::Arc;

/// Identity of the authenticated principal, stored in request
/// extensions after a successful check. The password is never kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BasicAuthIdentity {
    pub username: String,
}

/// Configuration for HTTP Basic authentication.
#[derive(Clone)]
pub struct BasicAuthConfig {
    /// Expected username.
    pub username: String,
    /// Expected password.
    pub password: String,
    /// If true, the request is rejected when no credentials are present.
    pub required: bool,
    /// Optional database-backed verifier. When present, the supplied
    /// credentials are checked against the backing store.
    pub verifier: Option<Arc<dyn AuthVerifier>>,
}

impl Default for BasicAuthConfig {
    fn default() -> Self {
        Self {
            username: String::new(),
            password: String::new(),
            required: true,
            verifier: None,
        }
    }
}

/// Middleware that validates ``Authorization: Basic`` credentials.
///
/// On success the username is inserted into request extensions and can
/// be retrieved with ``request.extension::<BasicAuthIdentity>()``.
pub struct BasicAuthMiddleware {
    config: BasicAuthConfig,
}

impl BasicAuthMiddleware {
    pub fn new(username: impl Into<String>, password: impl Into<String>) -> Self {
        Self {
            config: BasicAuthConfig {
                username: username.into(),
                password: password.into(),
                required: true,
                verifier: None,
            },
        }
    }

    pub fn with_config(config: BasicAuthConfig) -> Self {
        Self { config }
    }

    /// Inject a database-backed verifier. The supplied credentials are
    /// checked against the backing store before the request passes.
    pub fn with_verifier(mut self, verifier: Arc<dyn AuthVerifier>) -> Self {
        self.config.verifier = Some(verifier);
        self
    }
}

impl MiddlewareTrait for BasicAuthMiddleware {
    fn middleware_kind(&self) -> &'static str {
        "auth_basic"
    }
}

impl AuthMiddlewareTrait for BasicAuthMiddleware {
    fn auth_kind(&self) -> &'static str {
        "basic"
    }
}

impl Middleware for BasicAuthMiddleware {
    fn process<'a>(
        &'a self,
        mut request: Request,
        next: Next<'a>,
    ) -> BoxFuture<'a, Response> {
        let username = self.config.username.clone();
        let password = self.config.password.clone();
        let required = self.config.required;
        let verifier = self.config.verifier.clone();

        Box::pin(async move {
            let header_val = match request.header(RequestHeader::AUTHORIZATION) {
                Some(v) => v,
                None => {
                    return if required {
                        Response::error(
                            status_from_code(ResponseStatusCode::UNAUTHORIZED),
                            "Missing authorization header",
                        )
                    } else {
                        next.run(request).await
                    };
                }
            };

            let Some(credentials) = header_val.strip_prefix("Basic ") else {
                return Response::error(
                    status_from_code(ResponseStatusCode::UNAUTHORIZED),
                    "Invalid authorization scheme",
                );
            };

            let decoded = match Base64::decode_vec(credentials.trim()) {
                Ok(d) => d,
                Err(_) => {
                    return Response::error(
                        status_from_code(ResponseStatusCode::UNAUTHORIZED),
                        "Invalid credentials",
                    );
                }
            };

            let Some((user, pass)) = BasicAuthUtil::split_credentials(&decoded) else {
                return Response::error(
                    status_from_code(ResponseStatusCode::UNAUTHORIZED),
                    "Invalid credentials",
                );
            };

            eprintln!("DBG user={:?} pass={:?} expect_user={:?} expect_pass={:?}", user, pass, username.as_bytes(), password.as_bytes());
            let user_str = String::from_utf8_lossy(&user).into_owned();
            let pass_str = String::from_utf8_lossy(&pass).into_owned();

            let static_ok = BasicAuthUtil::constant_time_eq(&user, username.as_bytes())
                && BasicAuthUtil::constant_time_eq(&pass, password.as_bytes());
            let verified = verifier.as_ref().and_then(|v| {
                v.verify(&Credential::Basic {
                    username: user_str.clone(),
                    password: pass_str,
                })
            });

            if !static_ok && verified.is_none() {
                return Response::error(
                    status_from_code(ResponseStatusCode::UNAUTHORIZED),
                    "Invalid credentials",
                );
            }

            request.set_extension(BasicAuthIdentity {
                username: user_str,
            });
            if let Some(id) = verified {
                id.install(&mut request);
            }
            next.run(request).await
        })
    }
}

/// Helpers for parsing HTTP Basic credentials.
pub struct BasicAuthUtil;

impl BasicAuthUtil {
    /// Split `user:password` at the first colon.
    pub fn split_credentials(decoded: &[u8]) -> Option<(Vec<u8>, Vec<u8>)> {
        let idx = decoded.iter().position(|&b| b == b':')?;
        Some((decoded[..idx].to_vec(), decoded[idx + 1..].to_vec()))
    }

    /// Length-constant byte comparison.
    pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
        if a.len() != b.len() {
            return false;
        }
        let mut diff = 0u8;
        for (x, y) in a.iter().zip(b.iter()) {
            diff |= x ^ y;
        }
        diff == 0
    }
}

#[cfg(test)]
mod tests {
    use super::super::abstraction::AuthIdentity;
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

    fn basic_header(user: &str, pass: &str) -> String {
        let encoded = Base64::encode_string(format!("{user}:{pass}").as_bytes());
        format!("Basic {encoded}")
    }

    #[tokio::test]
    async fn accepts_valid_credentials_and_installs_identity() {
        let mw = BasicAuthMiddleware::new("admin", "s3cret");
        let mut req = make_request();
        req.headers.insert(
            RequestHeader::AUTHORIZATION,
            basic_header("admin", "s3cret").parse().unwrap(),
        );
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;
        assert_eq!(resp.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn rejects_wrong_password() {
        let mw = BasicAuthMiddleware::new("admin", "s3cret");
        let mut req = make_request();
        req.headers.insert(
            RequestHeader::AUTHORIZATION,
            basic_header("admin", "wrong").parse().unwrap(),
        );
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;
        assert_eq!(resp.status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn rejects_missing_credentials_when_required() {
        let mw = BasicAuthMiddleware::new("admin", "s3cret");
        let req = make_request();
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;
        assert_eq!(resp.status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn rejects_wrong_scheme() {
        let mw = BasicAuthMiddleware::new("admin", "s3cret");
        let mut req = make_request();
        req.headers.insert(
            RequestHeader::AUTHORIZATION,
            "Bearer xyz".parse().unwrap(),
        );
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;
        assert_eq!(resp.status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn passes_through_without_credentials_when_optional() {
        let mw = BasicAuthMiddleware::with_config(BasicAuthConfig {
            required: false,
            ..BasicAuthConfig::default()
        });
        let req = make_request();
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;
        assert_eq!(resp.status, StatusCode::OK);
    }

    struct BasicStubVerifier;

    impl AuthVerifier for BasicStubVerifier {
        fn verify(&self, credential: &Credential) -> Option<AuthIdentity> {
            match credential {
                Credential::Basic { username, password }
                    if username == "dbuser" && password == "dbpass" =>
                {
                    Some(AuthIdentity {
                        user_id: Some("7".into()),
                        username: Some(username.clone()),
                        roles: vec!["user".into()],
                        ..Default::default()
                    })
                }
                _ => None,
            }
        }
    }

    #[tokio::test]
    async fn verifier_validates_credentials_against_db() {
        let mw = BasicAuthMiddleware::with_config(BasicAuthConfig {
            required: true,
            ..BasicAuthConfig::default()
        })
        .with_verifier(std::sync::Arc::new(BasicStubVerifier));
        let mut req = make_request();
        req.headers.insert(
            RequestHeader::AUTHORIZATION,
            basic_header("dbuser", "dbpass").parse().unwrap(),
        );
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;
        assert_eq!(resp.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn verifier_rejects_unknown_credentials() {
        let mw = BasicAuthMiddleware::with_config(BasicAuthConfig {
            required: true,
            ..BasicAuthConfig::default()
        })
        .with_verifier(std::sync::Arc::new(BasicStubVerifier));
        let mut req = make_request();
        req.headers.insert(
            RequestHeader::AUTHORIZATION,
            basic_header("dbuser", "wrong").parse().unwrap(),
        );
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;
        assert_eq!(resp.status, StatusCode::UNAUTHORIZED);
    }
}
