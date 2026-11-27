//! Logging trait interfaces and abstractions.


/// Trait for logging middleware components.
pub trait LoggingMiddlewareTrait: MiddlewareTrait {
    /// Identifies the log surface (e.g. "access_log").
    fn logging_kind(&self) -> &'static str;
}

use crate::abstraction::MiddlewareTrait;
use crate::pipeline::{Middleware, Next};
use rivex_http::{BoxFuture, Request, Response};
use std::time::Instant;

pub struct LoggingMiddleware;

impl LoggingMiddleware {
    pub fn new() -> Self {
        Self
    }
}

impl Default for LoggingMiddleware {
    fn default() -> Self {
        Self::new()
    }
}

impl MiddlewareTrait for LoggingMiddleware {
    fn middleware_kind(&self) -> &'static str {
        "logging_access"
    }
}

impl LoggingMiddlewareTrait for LoggingMiddleware {
    fn logging_kind(&self) -> &'static str {
        "access_log"
    }
}

impl Middleware for LoggingMiddleware {
    fn process<'a>(
        &'a self,
        request: Request,
        next: Next<'a>,
    ) -> BoxFuture<'a, Response> {
        let method = request.method.to_string();
        let path = request.path().to_string();
        let start = Instant::now();

        Box::pin(async move {
            let response = next.run(request).await;
            let duration = start.elapsed();
            let status = response.status.as_u16();

            eprintln!(
                "  {} {} -> {} ({:.1}ms)",
                method,
                path,
                status,
                duration.as_secs_f64() * 1000.0
            );

            response
        })
    }
}
