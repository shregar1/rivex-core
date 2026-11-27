//! Structured JSON access-log middleware.

use crate::abstraction::MiddlewareTrait;
use crate::pipeline::{FutureBox, Middleware, Next};
use rivex_http::{HeaderValue, Request, Response};
use std::time::Instant;

use super::abstraction::ObservabilityMiddlewareTrait;
use super::utility::RequestIdUtil;

pub struct JsonLoggingMiddleware;

impl JsonLoggingMiddleware {
    pub fn new() -> Self {
        Self
    }
}

impl Default for JsonLoggingMiddleware {
    fn default() -> Self {
        Self::new()
    }
}

impl MiddlewareTrait for JsonLoggingMiddleware {
    fn middleware_kind(&self) -> &'static str {
        "observability_json_logging"
    }
}

impl ObservabilityMiddlewareTrait for JsonLoggingMiddleware {
    fn observability_kind(&self) -> &'static str {
        "json_logging"
    }
}

impl Middleware for JsonLoggingMiddleware {
    fn process<'a>(
        &'a self,
        request: Request,
        next: Next<'a>,
    ) -> FutureBox<'a, Response> {
        let request_id = RequestIdUtil::next();
        let method = request.method.to_string();
        let path = request.path().to_string();
        Box::pin(async move {
            let start = Instant::now();
            let mut resp = next.run(request).await;
            let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
            let status = resp.status.as_u16();
            let size = resp.body.len();
            tracing::info!(
                request_id = %request_id,
                method = %method,
                path = %path,
                status = status,
                duration_ms = elapsed_ms,
                response_size = size,
                event = "http_request",
            );
            if let Ok(v) = HeaderValue::from_str(&request_id) {
                resp.headers_mut().insert("x-request-id", v);
            }
            resp
        })
    }
}
