//! Authorization middleware.

use crate::abstraction::MiddlewareTrait;
use crate::auth::JWTClaims;
use crate::pipeline::{Middleware, Next};
use rivex_constant::{status_from_code, ResponseStatusCode};
use rivex_http::{BoxFuture, Request, Response};

use super::abstraction::AuthorizationMiddlewareTrait;
use super::policy::{claim_roles, claims_scope, AuthorizationPolicy};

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

    fn forbidden(&self) -> Response {
        let mut resp = Response::new(status_from_code(ResponseStatusCode::FORBIDDEN));
        resp.body = self.config.forbidden_message.as_bytes().to_vec().into();
        resp
    }

    fn evaluate(&self, claims: &JWTClaims) -> bool {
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

impl MiddlewareTrait for AuthorizationMiddleware {
    fn middleware_kind(&self) -> &'static str {
        "authorization"
    }
}

impl AuthorizationMiddlewareTrait for AuthorizationMiddleware {
    fn authorization_kind(&self) -> &'static str {
        match &self.config.policy {
            AuthorizationPolicy::RequireRoles(_) => "require_roles",
            AuthorizationPolicy::RequireAnyRole(_) => "require_any_role",
            AuthorizationPolicy::RequireScope(_) => "require_scope",
            AuthorizationPolicy::RequirePredicate(_) => "predicate",
        }
    }
}

impl Middleware for AuthorizationMiddleware {
    fn process<'a>(
        &'a self,
        request: Request,
        next: Next<'a>,
    ) -> BoxFuture<'a, Response> {
        match request.extension::<JWTClaims>() {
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
    use rivex_http::{Bytes, Method, Request, Response, StatusCode, URI};
    use serde_json::json;
    use std::collections::HashMap;
    use std::sync::Arc;

    fn endpoint(
    ) -> impl Fn(Request) -> rivex_http::BoxFuture<'static, Response> + Send + Sync {
        |_| Box::pin(async { Response::new(StatusCode::OK).with_body("ok") })
    }

    fn request_with_claims(claims: JWTClaims) -> Request {
        let mut r = Request::new(
            Method::GET,
            URI::from_static("/x"),
            Default::default(),
            Bytes::new(),
        );
        r.set_extension(claims);
        r
    }

    fn request_without_claims() -> Request {
        Request::new(
            Method::GET,
            URI::from_static("/x"),
            Default::default(),
            Bytes::new(),
        )
    }

    fn claims_with_roles(roles: &[&str]) -> JWTClaims {
        let mut extra = HashMap::new();
        extra.insert(
            "roles".to_string(),
            json!(roles.iter().map(|s| s.to_string()).collect::<Vec<_>>()),
        );
        JWTClaims::from_value(&serde_json::json!({ "roles": extra["roles"] }))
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
        let claims = JWTClaims::from_value(&serde_json::json!({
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
        let claims = JWTClaims::from_value(&serde_json::json!({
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

        let alice = JWTClaims::from_value(&serde_json::json!({"sub": "alice"}));
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(request_with_claims(alice), next).await;
        assert_eq!(resp.status, StatusCode::OK);

        let bob = JWTClaims::from_value(&serde_json::json!({"sub": "bob"}));
        let ep = endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(request_with_claims(bob), next).await;
        assert_eq!(resp.status, StatusCode::FORBIDDEN);
    }
}
