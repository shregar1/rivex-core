//! Authorization middleware.
//!
//! Provides a simple declarative permission gate that runs AFTER
//! authentication (`auth.rs`). It reads the verified `JwtClaims`
//! extension installed by `JwtAuthMiddleware` and rejects with
//! `403 Forbidden` when the claims do not satisfy the configured
//! policy.
//!
//! Policy types:
//!
//! - **RequireRoles** — request must carry ALL listed roles in
//!   the `roles` claim (string array). Suitable for coarse-grained
//!   checks ("admin only").
//! - **RequireAnyRole** — request must carry AT LEAST ONE of the
//!   listed roles.
//! - **RequireScope** — request must carry the listed scope (an
//!   OAuth-style "scope" string claim).
//! - **RequirePredicate** — a custom closure `(claims: &JwtClaims)
//!   -> bool` decides. Use this for fine-grained checks that
//!   don't fit role/scope shape.
//!
//! When `required` is false the middleware is a no-op when claims
//! are absent (auth was set to optional); useful for endpoints that
//! admit anonymous traffic but limit actions when logged in.

use crate::auth::JwtClaims;
use crate::constants::HttpStatus;
use crate::pipeline::{Middleware, Next};
use rivex_http::{BoxFuture, RivexRequest, RivexResponse};
use std::sync::Arc;

#[derive(Clone)]
pub enum AuthorizationPolicy {
    RequireRoles(Vec<String>),
    RequireAnyRole(Vec<String>),
    RequireScope(String),
    RequirePredicate(Arc<dyn Fn(&JwtClaims) -> bool + Send + Sync>),
}

impl std::fmt::Debug for AuthorizationPolicy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::RequireRoles(rs) => f.debug_tuple("RequireRoles").field(rs).finish(),
            Self::RequireAnyRole(rs) => f.debug_tuple("RequireAnyRole").field(rs).finish(),
            Self::RequireScope(s) => f.debug_tuple("RequireScope").field(s).finish(),
            Self::RequirePredicate(_) => f.debug_tuple("RequirePredicate").finish(),
        }
    }
}

#[derive(Clone)]
pub struct AuthorizationConfig {
    pub policy: AuthorizationPolicy,
    /// When true (default), requests with no JWT claims are
    /// rejected. When false, an unauthenticated request is
    /// allowed through with the policy not evaluated.
    pub required: bool,
    /// 403 message body.
    pub forbidden_message: String,
}

impl Default for AuthorizationConfig {
    fn default() -> Self {
        Self {
            policy: AuthorizationPolicy::RequireRoles(vec!["user".to_string()]),
            required: true,
            forbidden_message: "Forbidden".to_string(),
        }
    }
}

#[derive(Clone)]
pub struct AuthorizationMiddleware {
    config: AuthorizationConfig,
}

impl AuthorizationMiddleware {
    pub fn new(policy: AuthorizationPolicy) -> Self {
        Self {
            config: AuthorizationConfig {
                policy,
                ..Default::default()
            },
        }
    }

    pub fn with_config(config: AuthorizationConfig) -> Self {
        Self { config }
    }

    fn forbidden(&self) -> RivexResponse {
        let mut resp = RivexResponse::new(HttpStatus::code(HttpStatus::FORBIDDEN));
        resp.body = self.config.forbidden_message.as_bytes().to_vec().into();
        resp
    }

    fn evaluate(&self, claims: &JwtClaims) -> bool {
        match &self.config.policy {
            AuthorizationPolicy::RequireRoles(required) => {
                let roles = claim_roles(claims);
                required.iter().all(|r| roles.iter().any(|have| have == r))
            }
            AuthorizationPolicy::RequireAnyRole(required) => {
                let roles = claim_roles(claims);
                required.iter().any(|r| roles.iter().any(|have| have == r))
            }
            AuthorizationPolicy::RequireScope(scope) => claims_scope(claims)
                .map(|s| s.split_whitespace().any(|tok| tok == scope))
                .unwrap_or(false),
            AuthorizationPolicy::RequirePredicate(f) => f(claims),
        }
    }
}

fn claim_roles(claims: &JwtClaims) -> Vec<String> {
    // Accept the role claim under several conventional names so we
    // don't force a particular IdP.
    let candidates: &[&str] = &["roles", "role", "groups", "permissions"];
    for key in candidates {
        if let Some(val) = claims.extra.get(*key) {
            return collect_string_array(val);
        }
    }
    Vec::new()
}

fn claims_scope(claims: &JwtClaims) -> Option<String> {
    // OAuth2-style `scope` / `scp` claims: either a JSON array of
    // strings or a single space-delimited string.
    for key in ["scope", "scp"] {
        if let Some(val) = claims.extra.get(key) {
            return match val {
                serde_json::Value::String(s) => Some(s.clone()),
                serde_json::Value::Array(arr) => Some(
                    arr.iter()
                        .filter_map(|v| v.as_str())
                        .collect::<Vec<_>>()
                        .join(" "),
                ),
                _ => return None,
            };
        }
    }
    None
}

fn collect_string_array(val: &serde_json::Value) -> Vec<String> {
    match val {
        serde_json::Value::Array(arr) => arr
            .iter()
            .filter_map(|v| v.as_str().map(String::from))
            .collect(),
        serde_json::Value::String(s) => {
            // Some IdPs serialise a single role as a bare string.
            vec![s.clone()]
        }
        _ => Vec::new(),
    }
}

impl Middleware for AuthorizationMiddleware {
    fn process<'a>(
        &'a self,
        request: RivexRequest,
        next: Next<'a>,
    ) -> BoxFuture<'a, RivexResponse> {
        match request.extension::<JwtClaims>() {
            None => {
                if self.config.required {
                    let resp = self.forbidden();
                    Box::pin(async move { resp })
                } else {
                    // Anonymous path: bypass the policy check and
                    // hand off to the next middleware.
                    Box::pin(async move { next.run(request).await })
                }
            }
            Some(claims) => {
                if self.evaluate(claims) {
                    Box::pin(async move { next.run(request).await })
                } else {
                    let resp = self.forbidden();
                    Box::pin(async move { resp })
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pipeline::Next;
    use rivex_http::{Bytes, Method, RivexRequest, RivexResponse, StatusCode, Uri};
    use serde_json::json;

    fn endpoint(
    ) -> impl Fn(RivexRequest) -> rivex_http::BoxFuture<'static, RivexResponse> + Send + Sync {
        |_| Box::pin(async { RivexResponse::new(StatusCode::OK).with_body("ok") })
    }

    fn request_with_claims(claims: JwtClaims) -> RivexRequest {
        let mut r = RivexRequest::new(
            Method::GET,
            Uri::from_static("/x"),
            Default::default(),
            Bytes::new(),
        );
        r.set_extension(claims);
        r
    }

    fn request_without_claims() -> RivexRequest {
        RivexRequest::new(
            Method::GET,
            Uri::from_static("/x"),
            Default::default(),
            Bytes::new(),
        )
    }

    fn claims_with_roles(roles: &[&str]) -> JwtClaims {
        let mut extra = std::collections::HashMap::new();
        extra.insert(
            "roles".to_string(),
            json!(roles.iter().map(|s| s.to_string()).collect::<Vec<_>>()),
        );
        JwtClaims::from_value(&serde_json::json!({ "roles": extra["roles"] }))
    }

    #[tokio::test]
    async fn rejects_when_required_and_no_claims() {
        let mw = AuthorizationMiddleware::new(AuthorizationPolicy::RequireRoles(vec![
            "user".to_string(),
        ]));
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(request_without_claims(), next).await;
        assert_eq!(resp.status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn allow_when_optional_and_no_claims() {
        let mw = AuthorizationMiddleware::with_config(AuthorizationConfig {
            required: false,
            ..Default::default()
        });
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(request_without_claims(), next).await;
        assert_eq!(resp.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn require_roles_passes_when_all_present() {
        let mw = AuthorizationMiddleware::new(AuthorizationPolicy::RequireRoles(vec![
            "user".to_string(),
            "admin".to_string(),
        ]));
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw
            .process(
                request_with_claims(claims_with_roles(&["user", "admin", "ops"])),
                next,
            )
            .await;
        assert_eq!(resp.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn require_roles_rejects_when_missing_any() {
        let mw = AuthorizationMiddleware::new(AuthorizationPolicy::RequireRoles(vec![
            "user".to_string(),
            "superadmin".to_string(),
        ]));
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw
            .process(request_with_claims(claims_with_roles(&["user"])), next)
            .await;
        assert_eq!(resp.status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn require_any_role_passes_on_one_match() {
        let mw = AuthorizationMiddleware::new(AuthorizationPolicy::RequireAnyRole(vec![
            "guest".to_string(),
            "admin".to_string(),
        ]));
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw
            .process(request_with_claims(claims_with_roles(&["admin"])), next)
            .await;
        assert_eq!(resp.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn require_scope_matches_oauth_space_delimited() {
        let mw = AuthorizationMiddleware::new(AuthorizationPolicy::RequireScope(
            "orders:write".to_string(),
        ));
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let claims = JwtClaims::from_value(&serde_json::json!({
            "scope": "profile orders:read orders:write"
        }));
        let resp = mw.process(request_with_claims(claims), next).await;
        assert_eq!(resp.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn require_scope_rejects_when_missing() {
        let mw = AuthorizationMiddleware::new(AuthorizationPolicy::RequireScope(
            "admin:write".to_string(),
        ));
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let claims = JwtClaims::from_value(&serde_json::json!({
            "scope": "profile orders:read"
        }));
        let resp = mw.process(request_with_claims(claims), next).await;
        assert_eq!(resp.status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn require_predicate_can_use_custom_logic() {
        let mw = AuthorizationMiddleware::new(AuthorizationPolicy::RequirePredicate(Arc::new(
            |claims| claims.sub.as_deref() == Some("alice"),
        )));

        let alice = JwtClaims::from_value(&serde_json::json!({"sub": "alice"}));
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(request_with_claims(alice), next).await;
        assert_eq!(resp.status, StatusCode::OK);

        let bob = JwtClaims::from_value(&serde_json::json!({"sub": "bob"}));
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(request_with_claims(bob), next).await;
        assert_eq!(resp.status, StatusCode::FORBIDDEN);
    }
}
