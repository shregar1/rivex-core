//! Tracing span middleware.

use crate::abstraction::MiddlewareTrait;
use crate::pipeline::{FutureBox, Middleware, Next};
use rivex_http::{HeaderValue, Request, Response};
use std::time::Instant;

use super::abstraction::ObservabilityMiddlewareTrait;
use super::utility::RequestIdUtil;

pub struct TracingMiddleware {
    /// Span name. Default: `"http_request"`.
    span_name: String,
    /// Whether to emit a single `info!` event per request on
    /// response. Default: true.
    emit_log: bool,
}

impl TracingMiddleware {
    pub fn new() -> Self {
        Self {
            span_name: "http_request".into(),
            emit_log: true,
        }
    }

    pub fn span_name(mut self, name: impl Into<String>) -> Self {
        self.span_name = name.into();
        self
    }

    pub fn without_log(mut self) -> Self {
        self.emit_log = false;
        self
    }
}

impl Default for TracingMiddleware {
    fn default() -> Self {
        Self::new()
    }
}

impl MiddlewareTrait for TracingMiddleware {
    fn middleware_kind(&self) -> &'static str {
        "observability_tracing"
    }
}

impl ObservabilityMiddlewareTrait for TracingMiddleware {
    fn observability_kind(&self) -> &'static str {
        "tracing"
    }
}

impl Middleware for TracingMiddleware {
    fn process<'a>(
        &'a self,
        request: Request,
        next: Next<'a>,
    ) -> FutureBox<'a, Response> {
        let request_id = RequestIdUtil::next();
        let span_name = self.span_name.clone();
        let method = request.method.to_string();
        let path = request.path().to_string();
        let emit_log = self.emit_log;
        Box::pin(async move {
            let span = tracing::info_span!(
                "http_request",
                request_id = %request_id,
                method = %method,
                path = %path,
                span_kind = %span_name,
            );
            let _enter = span.enter();
            let start = Instant::now();
            let mut resp = next.run(request).await;
            let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
            let status = resp.status.as_u16();
            if emit_log {
                tracing::info!(
                    request_id = %request_id,
                    method = %method,
                    path = %path,
                    status = status,
                    duration_ms = elapsed_ms,
                    "request completed"
                );
            }
            if let Ok(v) = HeaderValue::from_str(&request_id) {
                resp.headers_mut().insert("x-request-id", v);
            }
            resp
        })
    }
}
