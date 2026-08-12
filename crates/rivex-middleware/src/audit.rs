//! Audit logging middleware.
//!
//! Emits a structured log line per request describing **who** performed
//! the action, **what** they did, and the outcome. Designed to be
//! separate from the access-log middleware (which only records method
//! / path / status / latency) so audit data can be sent to a different
//! sink (compliance database, SIEM) without polluting access logs.
//!
//! Output is one JSON object per line. Schema:
//!
//! ```text
//! {"ts": <unix_seconds>, "request_id": "...", "subject": "...",
//!  "method": "POST", "path": "/api/orders",
//!  "status": 201, "duration_ms": 12, "tenant_id": "acme",
//!  "remote": "10.0.0.1", "outcome": "allow"}
//! ```
//!
//! The middleware reads the subject from a configurable header
//! (default `X-Subject-Id`). When no upstream middleware populated
//! the request id / tenant extensions, those fields are omitted
//! from the log line (rather than emitted as empty strings).

use crate::constants::{HttpHeader, HttpStatus};
use crate::pipeline::{Middleware, Next};
use crate::request_context::RequestContext;
use rivex_http::{BoxFuture, RivexRequest, RivexResponse};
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
        } else if status == HttpStatus::UNAUTHORIZED || status == HttpStatus::FORBIDDEN {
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
            subject_header: HttpHeader::X_SUBJECT_ID.to_string(),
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

impl Middleware for AuditLoggerMiddleware {
    fn process<'a>(
        &'a self,
        request: RivexRequest,
        next: Next<'a>,
    ) -> BoxFuture<'a, RivexResponse> {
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
            .extension::<RequestContext>()
            .map(|ctx| ctx.request_id.clone());
        let tenant_id = request
            .extension::<RequestContext>()
            .and_then(|ctx| ctx.tenant_id.clone());
        let method = request.method.clone();
        let path = request.path().to_string();
        let remote = request
            .remote_addr
            .map(|a| a.ip().to_string())
            .unwrap_or_default();

        Box::pin(async move {
            let response = next.run(request).await;
            emit_audit_record(
                &response,
                subject.as_deref(),
                request_id.as_deref(),
                tenant_id.as_deref(),
                &method,
                &path,
                &remote,
                started,
            );
            response
        })
    }
}

fn emit_audit_record(
    response: &RivexResponse,
    subject: Option<&str>,
    request_id: Option<&str>,
    tenant_id: Option<&str>,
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
    if let Some(tid) = tenant_id {
        obj["tenant_id"] = json!(tid);
    }
    let line = obj.to_string();
    tracing::info!(target: "rivex::audit", "{}", line);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pipeline::Next;
    use rivex_http::{Bytes, Method, RivexRequest, RivexResponse, StatusCode, Uri};
    use std::time::Duration;

    fn make_request(method: Method, path: &str) -> RivexRequest {
        RivexRequest::new(
            method,
            path.parse().unwrap(),
            Default::default(),
            Bytes::new(),
        )
    }

    fn endpoint(
        status: StatusCode,
    ) -> impl Fn(RivexRequest) -> rivex_http::BoxFuture<'static, RivexResponse> + Send + Sync
    {
        move |_| {
            Box::pin(async move {
                tokio::time::sleep(Duration::from_millis(1)).await;
                RivexResponse::new(status)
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
