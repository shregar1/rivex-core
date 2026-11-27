use crate::abstraction::MiddlewareTrait;
use super::abstraction::SecurityMiddlewareTrait;
use crate::pipeline::{FutureBox, Middleware, Next};
use rivex_constant::{status_from_code, ResponseStatusCode};
use rivex_http::{Request, Response};

/// Cap the request body size. Anything larger returns 413.
///
/// Bytes that have already been consumed from the socket (and
/// are sitting in the request slice) are **not** re-counted; we
/// only count bytes from this point forward. The current Rust
/// request model reads the whole body up-front, so this acts as
/// a per-request hard cap.
pub struct BodyLimitMiddleware {
    max_bytes: usize,
}

impl BodyLimitMiddleware {
    pub fn new(max_bytes: usize) -> Self {
        Self { max_bytes }
    }
}

impl MiddlewareTrait for BodyLimitMiddleware {
    fn middleware_kind(&self) -> &'static str {
        "security_body_limit"
    }
}

impl SecurityMiddlewareTrait for BodyLimitMiddleware {
    fn security_kind(&self) -> &'static str {
        "body_limit"
    }
}

impl Middleware for BodyLimitMiddleware {
    fn process<'a>(
        &'a self,
        request: Request,
        next: Next<'a>,
    ) -> FutureBox<'a, Response> {
        let max = self.max_bytes;
        Box::pin(async move {
            if request.body.len() > max {
                return Response::error(
                    status_from_code(ResponseStatusCode::PAYLOAD_TOO_LARGE),
                    "Request body too large",
                );
            }
            next.run(request).await
        })
    }
}
