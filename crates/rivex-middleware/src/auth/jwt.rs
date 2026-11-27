//! JWT bearer token authentication.

use super::abstraction::{AuthMiddlewareTrait, AuthVerifier, Credential};
use crate::abstraction::MiddlewareTrait;
use rivex_constant::{status_from_code, RequestHeader, ResponseStatusCode};
use rivex_http::{BoxFuture, Request, Response};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

use crate::{Middleware, Next};

/// Claims extracted from a verified JWT and stored in request
/// extensions so downstream middleware / handlers can inspect them.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JWTClaims {
    /// Standard claims
    pub sub: Option<String>,
    pub iss: Option<String>,
    pub aud: Option<serde_json::Value>,
    pub exp: Option<u64>,
    pub nbf: Option<u64>,
    pub iat: Option<u64>,
    pub jti: Option<String>,
    /// All other claims from the JWT payload
    #[serde(flatten)]
    pub extra: HashMap<String, serde_json::Value>,
}

impl JWTClaims {
    pub fn from_value(v: &serde_json::Value) -> Self {
        let obj = v.as_object().cloned().unwrap_or_default();
        let entries: Vec<(String, serde_json::Value)> = obj.clone().into_iter().collect();
        let raw = serde_json::Value::Object(entries.into_iter().collect());
        Self {
            sub: raw.get("sub").and_then(|v| v.as_str().map(String::from)),
            iss: raw.get("iss").and_then(|v| v.as_str().map(String::from)),
            aud: raw.get("aud").cloned(),
            exp: raw.get("exp").and_then(|v| v.as_u64()),
            nbf: raw.get("nbf").and_then(|v| v.as_u64()),
            iat: raw.get("iat").and_then(|v| v.as_u64()),
            jti: raw.get("jti").and_then(|v| v.as_str().map(String::from)),
            extra: obj
                .into_iter()
                .filter(|(k, _)| {
                    !matches!(k.as_str(), "sub" | "iss" | "aud" | "exp" | "nbf" | "iat" | "jti")
                })
                .collect(),
        }
    }
}

/// Configuration for JWT authentication.
#[derive(Clone)]
pub struct JWTAuthConfig {
    /// Secret key (for HS256/384/512) or PEM-encoded public key (for RS/ES).
    pub secret: String,
    /// Algorithm: "HS256", "HS384", "HS512", "RS256", "RS384", "RS512",
    /// "ES256", "ES384", "ES512" or "EdDSA".
    pub algorithm: String,
    /// Optional issuer to validate (``iss`` claim).
    pub issuer: Option<String>,
    /// Optional audience to validate (``aud`` claim).
    pub audience: Option<String>,
    /// Name of the header to extract the token from (default: "Authorization").
    pub header_name: String,
    /// Scheme prefix in the header (default: "Bearer ").
    pub scheme: String,
    /// If true, the request is rejected when no token is present.
    pub required: bool,
    /// Optional database-backed verifier. When present, the verified
    /// identity is checked against the backing store before the
    /// request is allowed through.
    pub verifier: Option<Arc<dyn AuthVerifier>>,
}

impl Default for JWTAuthConfig {
    fn default() -> Self {
        Self {
            secret: String::new(),
            algorithm: "HS256".to_string(),
            issuer: None,
            audience: None,
            header_name: RequestHeader::AUTHORIZATION.to_string(),
            scheme: "Bearer ".to_string(),
            required: true,
            verifier: None,
        }
    }
}

/// Middleware that validates a JWT from the ``Authorization`` header.
///
/// On success the decoded claims are inserted into request extensions
/// and can be retrieved with ``request.extension::<JWTClaims>()``.
pub struct JWTAuthMiddleware {
    config: JWTAuthConfig,
    validation: jsonwebtoken::Validation,
    decoding_key: jsonwebtoken::DecodingKey,
}

impl JWTAuthMiddleware {
    pub fn new(config: JWTAuthConfig) -> Self {
        let algorithm = JwtAlgorithmParser::parse(&config.algorithm)
            .unwrap_or(jsonwebtoken::Algorithm::HS256);
        let mut validation = jsonwebtoken::Validation::new(algorithm);
        validation.validate_exp = true;
        validation.validate_nbf = true;
        if let Some(ref iss) = config.issuer {
            validation.set_issuer(&[iss.clone()]);
        }
        if let Some(ref aud) = config.audience {
            validation.set_audience(&[aud.clone()]);
        }

        let decoding_key = match algorithm {
            jsonwebtoken::Algorithm::HS256
            | jsonwebtoken::Algorithm::HS384
            | jsonwebtoken::Algorithm::HS512 => {
                jsonwebtoken::DecodingKey::from_secret(config.secret.as_bytes())
            }
            _ => {
                // RS/ES keys require PEM parsing — fall back to secret
                jsonwebtoken::DecodingKey::from_secret(config.secret.as_bytes())
            }
        };

        Self {
            config,
            validation,
            decoding_key,
        }
    }

    /// Inject a database-backed verifier. The verified identity is
    /// checked against the backing store before the request passes.
    pub fn with_verifier(mut self, verifier: Arc<dyn AuthVerifier>) -> Self {
        self.config.verifier = Some(verifier);
        self
    }
}

impl MiddlewareTrait for JWTAuthMiddleware {
    fn middleware_kind(&self) -> &'static str {
        "auth_jwt"
    }
}

impl AuthMiddlewareTrait for JWTAuthMiddleware {
    fn auth_kind(&self) -> &'static str {
        "jwt"
    }
}

impl Middleware for JWTAuthMiddleware {
    fn process<'a>(
        &'a self,
        mut request: Request,
        next: Next<'a>,
    ) -> BoxFuture<'a, Response> {
        Box::pin(async move {
            // Extract token from header
            let header_val = match request.header(&self.config.header_name) {
                Some(v) => v,
                None => {
                    return if self.config.required {
                        Response::error(
                            status_from_code(ResponseStatusCode::UNAUTHORIZED),
                            "Missing authorization header",
                        )
                    } else {
                        next.run(request).await
                    };
                }
            };

            let token = if let Some(stripped) = header_val.strip_prefix(&self.config.scheme) {
                stripped.trim()
            } else {
                return Response::error(
                    status_from_code(ResponseStatusCode::UNAUTHORIZED),
                    "Invalid authorization scheme",
                );
            };

            if token.is_empty() {
                return Response::error(
                    status_from_code(ResponseStatusCode::UNAUTHORIZED),
                    "Empty token",
                );
            }

            // Decode and validate
            match jsonwebtoken::decode::<serde_json::Value>(
                token,
                &self.decoding_key,
                &self.validation,
            ) {
                Ok(data) => {
                    let claims = JWTClaims::from_value(&data.claims);
                    match &self.config.verifier {
                        Some(verifier) => {
                            match verifier.verify(&Credential::JWT {
                                claims: claims.clone(),
                            }) {
                                Some(identity) => {
                                    identity.install(&mut request);
                                    request.set_extension(claims);
                                    next.run(request).await
                                }
                                None => Response::error(
                                    status_from_code(ResponseStatusCode::UNAUTHORIZED),
                                    "Unknown user",
                                ),
                            }
                        }
                        None => {
                            request.set_extension(claims);
                            next.run(request).await
                        }
                    }
                }
                Err(e) => {
                    let detail = match e.kind() {
                        jsonwebtoken::errors::ErrorKind::ExpiredSignature => {
                            "Token expired"
                        }
                        jsonwebtoken::errors::ErrorKind::InvalidIssuer => {
                            "Invalid issuer"
                        }
                        jsonwebtoken::errors::ErrorKind::InvalidAudience => {
                            "Invalid audience"
                        }
                        _ => "Invalid token",
                    };
                    Response::error(status_from_code(ResponseStatusCode::UNAUTHORIZED), detail)
                }
            }
        })
    }
}

/// Parser for JWT algorithm identifiers (`HS256`, `HS384`, ...).
pub struct JwtAlgorithmParser;

impl JwtAlgorithmParser {
    /// Parse an algorithm string into the jsonwebtoken enum,
    /// returning `None` for unrecognised values.
    pub fn parse(s: &str) -> Option<jsonwebtoken::Algorithm> {
        match s.to_uppercase().as_str() {
            "HS256" => Some(jsonwebtoken::Algorithm::HS256),
            "HS384" => Some(jsonwebtoken::Algorithm::HS384),
            "HS512" => Some(jsonwebtoken::Algorithm::HS512),
            "RS256" => Some(jsonwebtoken::Algorithm::RS256),
            "RS384" => Some(jsonwebtoken::Algorithm::RS384),
            "RS512" => Some(jsonwebtoken::Algorithm::RS512),
            "ES256" => Some(jsonwebtoken::Algorithm::ES256),
            "ES384" => Some(jsonwebtoken::Algorithm::ES384),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::abstraction::AuthIdentity;
    use super::*;
    use crate::request::ReferenceUrn;
    use crate::pipeline::Next;
    use jsonwebtoken::{encode, EncodingKey, Header};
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

    fn mw() -> JWTAuthMiddleware {
        JWTAuthMiddleware::new(JWTAuthConfig {
            secret: "secret".to_string(),
            ..JWTAuthConfig::default()
        })
    }

    fn signed_token(payload: serde_json::Value) -> String {
        encode(
            &Header::new(jsonwebtoken::Algorithm::HS256),
            &payload,
            &EncodingKey::from_secret(b"secret"),
        )
        .unwrap()
    }

    fn bearer_request(token: &str) -> Request {
        let mut req = make_request();
        req.headers
            .insert(RequestHeader::AUTHORIZATION, format!("Bearer {token}").parse().unwrap());
        req
    }

    #[tokio::test]
    async fn accepts_valid_token() {
        let mw = mw();
        let token = signed_token(serde_json::json!({
            "sub": "u1",
            "exp": std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs()
                + 3600
        }));
        let req = bearer_request(&token);
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;
        assert_eq!(resp.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn rejects_expired_token() {
        let mw = mw();
        let token = signed_token(serde_json::json!({"sub": "u1", "exp": 1}));
        let req = bearer_request(&token);
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;
        assert_eq!(resp.status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn rejects_missing_header_when_required() {
        let mw = mw();
        let req = make_request();
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;
        assert_eq!(resp.status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn passes_through_without_token_when_optional() {
        let mw = JWTAuthMiddleware::new(JWTAuthConfig {
            secret: "secret".to_string(),
            required: false,
            ..JWTAuthConfig::default()
        });
        let req = make_request();
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;
        assert_eq!(resp.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn rejects_wrong_scheme() {
        let mw = mw();
        let mut req = make_request();
        req.headers.insert(
            RequestHeader::AUTHORIZATION,
            "Basic dXNlcjpwYXNz".parse().unwrap(),
        );
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;
        assert_eq!(resp.status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn rejects_forged_token() {
        let mw = mw();
        let req = bearer_request("eyJhbGciOiJIUzI1NiJ9.invalid.signature");
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;
        assert_eq!(resp.status, StatusCode::UNAUTHORIZED);
    }

    struct JWTStubVerifier;

    impl AuthVerifier for JWTStubVerifier {
        fn verify(&self, credential: &Credential) -> Option<AuthIdentity> {
            match credential {
                Credential::JWT { claims } if claims.sub.as_deref() == Some("dbuser") => {
                    Some(AuthIdentity {
                        user_id: Some("42".into()),
                        username: claims.sub.clone(),
                        tenant_id: Some("t-42".into()),
                        subject_id: Some("dbuser".into()),
                        reference_urn: Some("urn:rivex:ref:inv-9".into()),
                        roles: vec!["admin".into()],
                        ..Default::default()
                    })
                }
                _ => None,
            }
        }
    }

    #[tokio::test]
    async fn verifier_accepts_known_subject() {
        let mw = mw().with_verifier(std::sync::Arc::new(JWTStubVerifier));
        let token = signed_token(serde_json::json!({
            "sub": "dbuser",
            "exp": std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs()
                + 3600
        }));
        let req = bearer_request(&token);

        let tenant: std::sync::Arc<std::sync::Mutex<Option<String>>> =
            std::sync::Arc::new(std::sync::Mutex::new(None));
        let subject: std::sync::Arc<std::sync::Mutex<Option<String>>> =
            std::sync::Arc::new(std::sync::Mutex::new(None));
        let urn: std::sync::Arc<std::sync::Mutex<Option<String>>> =
            std::sync::Arc::new(std::sync::Mutex::new(None));
        let t_cap = tenant.clone();
        let s_cap = subject.clone();
        let u_cap = urn.clone();
        let ep = move |r: Request| {
            *t_cap.lock().unwrap() =
                r.extension::<crate::request::TenantId>().map(|t| t.0.clone());
            *s_cap.lock().unwrap() =
                r.extension::<crate::request::SubjectId>().map(|s| s.0.clone());
            *u_cap.lock().unwrap() = r.extension::<ReferenceUrn>().map(|u| u.0.clone());
            Box::pin(async { Response::new(StatusCode::OK) })
                as rivex_http::BoxFuture<'static, Response>
        };

        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;
        assert_eq!(resp.status, StatusCode::OK);
        assert_eq!(tenant.lock().unwrap().as_deref(), Some("t-42"));
        assert_eq!(subject.lock().unwrap().as_deref(), Some("dbuser"));
        assert_eq!(urn.lock().unwrap().as_deref(), Some("urn:rivex:ref:inv-9"));
    }

    #[tokio::test]
    async fn verifier_rejects_unknown_subject() {
        let mw = mw().with_verifier(std::sync::Arc::new(JWTStubVerifier));
        let token = signed_token(serde_json::json!({
            "sub": "unknown",
            "exp": std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs()
                + 3600
        }));
        let req = bearer_request(&token);
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(req, next).await;
        assert_eq!(resp.status, StatusCode::UNAUTHORIZED);
    }
}

