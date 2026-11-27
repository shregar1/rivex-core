//! Audit logging trait interfaces and abstractions.


/// Trait for audit logging middleware components.
pub trait AuditMiddlewareTrait: MiddlewareTrait {
    /// Identifies the audit sink (e.g. "audit_logger").
    fn audit_kind(&self) -> &'static str;
}

use crate::abstraction::MiddlewareTrait;
use crate::pipeline::{Middleware, Next};
use crate::request::{CorrelationId, RequestId};
use rivex_constant::{RequestHeader, ResponseStatusCode};
use rivex_http::{BoxFuture, Request, Response};
use serde_json::json;
use std::time::Instant;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AuditOutcome {
    Allow,
    Deny,
    Error,
}

impl AuditOutcome {
    fn classify(status: u16) -> Self {
        if (200..300).contains(&status) {
            Self::Allow
        } else if status == ResponseStatusCode::UNAUTHORIZED || status == ResponseStatusCode::FORBIDDEN {
            Self::Deny
        } else {
            Self::Error
        }
    }

    fn as_str(&self) -> &'static str {
        match self {
            Self::Allow => "allow",
            Self::Deny => "deny",
            Self::Error => "error",
        }
    }
}

#[derive(Clone, Debug)]
pub struct AuditLoggerConfig {
    /// Header used to look up the subject (default `X-Subject-Id`).
    pub subject_header: String,
}

impl Default for AuditLoggerConfig {
    fn default() -> Self {
        Self {
            subject_header: RequestHeader::X_SUBJECT_ID.to_string(),
        }
    }
}

#[derive(Clone)]
pub struct AuditLoggerMiddleware {
    config: AuditLoggerConfig,
}

impl AuditLoggerMiddleware {
    pub fn new() -> Self {
        Self {
            config: AuditLoggerConfig::default(),
        }
    }

    pub fn with_config(config: AuditLoggerConfig) -> Self {
        Self { config }
    }
}

impl Default for AuditLoggerMiddleware {
    fn default() -> Self {
        Self::new()
    }
}

impl MiddlewareTrait for AuditLoggerMiddleware {
    fn middleware_kind(&self) -> &'static str {
        "audit_logger"
    }
}

impl AuditMiddlewareTrait for AuditLoggerMiddleware {
    fn audit_kind(&self) -> &'static str {
        "audit_logger"
    }
}

impl Middleware for AuditLoggerMiddleware {
    fn process<'a>(
        &'a self,
        request: Request,
        next: Next<'a>,
    ) -> BoxFuture<'a, Response> {
        let started = Instant::now();

        // Snapshot all request-derived audit fields BEFORE the
        // request is moved into next.run(). Holding snapshots
        // sidesteps the use-after-move pattern that would otherwise
        // try to borrow the request after it has been consumed.
        let subject = request
            .headers
            .get(&self.config.subject_header)
            .and_then(|v| v.to_str().ok())
            .map(str::to_string);

        let request_id = request
            .extension::<RequestId>()
            .map(|rid| rid.0.clone());
        let correlation_id = request
            .extension::<CorrelationId>()
            .map(|cid| cid.0.clone());
        let method = request.method.clone();
        let path = request.path().to_string();
        let remote = request
            .remote_addr
            .map(|a| a.ip().to_string())
            .unwrap_or_default();

        Box::pin(async move {
            let response = next.run(request).await;
            AuditRecorder::emit(
                &response,
                subject.as_deref(),
                request_id.as_deref(),
                correlation_id.as_deref(),
                &method,
                &path,
                &remote,
                started,
            );
            response
        })
    }
}

/// Helper that emits structured audit log lines.
pub struct AuditRecorder;

impl AuditRecorder {
    /// Build and emit a single JSON audit record from the
    /// supplied request/response fields.
    #[allow(clippy::too_many_arguments)]
    pub fn emit(
        response: &Response,
        subject: Option<&str>,
        request_id: Option<&str>,
        correlation_id: Option<&str>,
        method: &http::Method,
        path: &str,
        remote: &str,
        started: Instant,
    ) {
        let duration_ms = started.elapsed().as_millis() as u64;
        let status = response.status.as_u16();
        let outcome = AuditOutcome::classify(status);
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        let mut obj = json!({
            "ts": ts,
            "subject": subject.unwrap_or("anonymous"),
            "method": method.as_str(),
            "path": path,
            "status": status,
            "duration_ms": duration_ms,
            "remote": remote,
            "outcome": outcome.as_str(),
        });
        if let Some(rid) = request_id {
            obj["request_id"] = json!(rid);
        }
        if let Some(cid) = correlation_id {
            obj["correlation_id"] = json!(cid);
        }
        let line = obj.to_string();
        tracing::info!(target: "rivex::audit", "{}", line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pipeline::Next;
    use rivex_http::{Bytes, Method, Request, Response, StatusCode};
    use std::time::Duration;

    fn make_request(method: Method, path: &str) -> Request {
        Request::new(
            method,
            path.parse().unwrap(),
            Default::default(),
            Bytes::new(),
        )
    }

    fn endpoint(
        status: StatusCode,
    ) -> impl Fn(Request) -> rivex_http::BoxFuture<'static, Response> + Send + Sync
    {
        move |_| {
            Box::pin(async move {
                tokio::time::sleep(Duration::from_millis(1)).await;
                Response::new(status)
            })
        }
    }

    #[test]
    fn outcome_classification() {
        assert_eq!(AuditOutcome::classify(200), AuditOutcome::Allow);
        assert_eq!(AuditOutcome::classify(204), AuditOutcome::Allow);
        assert_eq!(AuditOutcome::classify(401), AuditOutcome::Deny);
        assert_eq!(AuditOutcome::classify(403), AuditOutcome::Deny);
        assert_eq!(AuditOutcome::classify(500), AuditOutcome::Error);
        assert_eq!(AuditOutcome::classify(404), AuditOutcome::Error);
        assert_eq!(AuditOutcome::classify(429), AuditOutcome::Error);
    }

    #[tokio::test]
    async fn runs_on_success_path_without_panic() {
        let mw = AuditLoggerMiddleware::new();
        let ep = endpoint(StatusCode::OK);
        let next = Next::new(&[], &ep);
        let resp = mw.process(make_request(Method::GET, "/ping"), next).await;
        assert_eq!(resp.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn runs_on_deny_path_without_panic() {
        let mw = AuditLoggerMiddleware::new();
        let ep = endpoint(StatusCode::FORBIDDEN);
        let next = Next::new(&[], &ep);
        let resp = mw.process(make_request(Method::POST, "/x"), next).await;
        assert_eq!(resp.status, StatusCode::FORBIDDEN);
    }

    #[test]
    fn subject_header_override_compiles() {
        let cfg = AuditLoggerConfig {
            subject_header: "X-User-Id".to_string(),
        };
        let _mw = AuditLoggerMiddleware::with_config(cfg);
    }
}
