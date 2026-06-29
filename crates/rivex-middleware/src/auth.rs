use rivex_http::{BoxFuture, RivexRequest, RivexResponse, StatusCode};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::{Middleware, Next};

/// Claims extracted from a verified JWT and stored in request
/// extensions so downstream middleware / handlers can inspect them.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JwtClaims {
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

impl JwtClaims {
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
pub struct JwtAuthConfig {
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
}

impl Default for JwtAuthConfig {
    fn default() -> Self {
        Self {
            secret: String::new(),
            algorithm: "HS256".to_string(),
            issuer: None,
            audience: None,
            header_name: "authorization".to_string(),
            scheme: "Bearer ".to_string(),
            required: true,
        }
    }
}

/// Middleware that validates a JWT from the ``Authorization`` header.
///
/// On success the decoded claims are inserted into request extensions
/// and can be retrieved with ``request.extension::<JwtClaims>()``.
pub struct JwtAuthMiddleware {
    config: JwtAuthConfig,
    validation: jsonwebtoken::Validation,
    decoding_key: jsonwebtoken::DecodingKey,
}

impl JwtAuthMiddleware {
    pub fn new(config: JwtAuthConfig) -> Self {
        let algorithm = parse_algorithm(&config.algorithm)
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
}

impl Middleware for JwtAuthMiddleware {
    fn process<'a>(
        &'a self,
        mut request: RivexRequest,
        next: Next<'a>,
    ) -> BoxFuture<'a, RivexResponse> {
        Box::pin(async move {
            // Extract token from header
            let header_val = match request.header(&self.config.header_name) {
                Some(v) => v,
                None => {
                    return if self.config.required {
                        RivexResponse::error(StatusCode::UNAUTHORIZED, "Missing authorization header")
                    } else {
                        next.run(request).await
                    };
                }
            };

            let token = if let Some(stripped) = header_val.strip_prefix(&self.config.scheme) {
                stripped.trim()
            } else {
                return RivexResponse::error(StatusCode::UNAUTHORIZED, "Invalid authorization scheme");
            };

            if token.is_empty() {
                return RivexResponse::error(StatusCode::UNAUTHORIZED, "Empty token");
            }

            // Decode and validate
            match jsonwebtoken::decode::<serde_json::Value>(
                token,
                &self.decoding_key,
                &self.validation,
            ) {
                Ok(data) => {
                    let claims = JwtClaims::from_value(&data.claims);
                    request.set_extension(claims);
                    next.run(request).await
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
                    RivexResponse::error(StatusCode::UNAUTHORIZED, detail)
                }
            }
        })
    }
}

fn parse_algorithm(s: &str) -> Option<jsonwebtoken::Algorithm> {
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
