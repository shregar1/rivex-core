//! Health-check middleware.

use crate::abstraction::MiddlewareTrait;
use crate::pipeline::{FutureBox, Middleware, Next};
use bytes::Bytes;
use http::{header, StatusCode};
use rivex_http::{HeaderValue, Request, Response};
use std::sync::Arc;

use super::abstraction::ObservabilityMiddlewareTrait;

pub struct HealthCheckMiddleware {
    liveness_path: String,
    readiness_path: String,
    /// If `Some`, called on every `/readyz` request. Returning
    /// `false` produces a 503 response. The Python SDK wires this
    /// up to a `set_ready_check` hook so users can register their
    /// own predicates.
    is_ready: Option<Arc<dyn Fn() -> bool + Send + Sync>>,
}

impl HealthCheckMiddleware {
    pub fn new() -> Self {
        Self {
            liveness_path: "/healthz".into(),
            readiness_path: "/readyz".into(),
            is_ready: None,
        }
    }

    pub fn liveness_path(mut self, p: impl Into<String>) -> Self {
        self.liveness_path = p.into();
        self
    }

    pub fn readiness_path(mut self, p: impl Into<String>) -> Self {
        self.readiness_path = p.into();
        self
    }

    /// Set a custom readiness predicate. `true` ⇒ 200 OK,
    /// `false` ⇒ 503 Service Unavailable.
    pub fn set_ready_check<F>(mut self, f: F) -> Self
    where
        F: Fn() -> bool + Send + Sync + 'static,
    {
        self.is_ready = Some(Arc::new(f));
        self
    }
}

impl Default for HealthCheckMiddleware {
    fn default() -> Self {
        Self::new()
    }
}

impl MiddlewareTrait for HealthCheckMiddleware {
    fn middleware_kind(&self) -> &'static str {
        "observability_health_check"
    }
}

impl ObservabilityMiddlewareTrait for HealthCheckMiddleware {
    fn observability_kind(&self) -> &'static str {
        "health_check"
    }
}

impl Middleware for HealthCheckMiddleware {
    fn process<'a>(
        &'a self,
        request: Request,
        next: Next<'a>,
    ) -> FutureBox<'a, Response> {
        let path = request.path().to_string();
        let liveness = self.liveness_path.clone();
        let readiness = self.readiness_path.clone();
        let is_ready = self.is_ready.clone();
        Box::pin(async move {
            if path == liveness {
                return HealthResponse::new("ok", StatusCode::OK);
            }
            if path == readiness {
                let ready = is_ready.as_ref().map(|f| f()).unwrap_or(true);
                return HealthResponse::new(
                    if ready { "ok" } else { "not_ready" },
                    if ready {
                        StatusCode::OK
                    } else {
                        StatusCode::SERVICE_UNAVAILABLE
                    },
                );
            }
            next.run(request).await
        })
    }
}

/// Helper that builds the small JSON payload returned by
/// `/healthz` and `/readyz`.
pub struct HealthResponse;

impl HealthResponse {
    /// Build a `{"status":"<body>"}` response with the given
    /// status code.
    pub fn new(body: &'static str, status: StatusCode) -> Response {
        let payload = format!("{{\"status\":\"{body}\"}}");
        let mut resp = Response::new(status);
        resp.body = Bytes::from(payload);
        resp.headers.insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/json"),
        );
        resp
    }
}
