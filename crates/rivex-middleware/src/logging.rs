use crate::pipeline::{Middleware, Next};
use rivex_http::{BoxFuture, RivexRequest, RivexResponse};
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

impl Middleware for LoggingMiddleware {
    fn process<'a>(
        &'a self,
        request: RivexRequest,
        next: Next<'a>,
    ) -> BoxFuture<'a, RivexResponse> {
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
