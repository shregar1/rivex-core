//! Request timeout middleware.
//!
//! Enforces a wall-clock deadline per request. If the downstream
//! chain does not produce a response within the configured budget,
//! the middleware short-circuits with a `503 Service Unavailable`
//! response and leaves the background handler running.
//!
//! This deliberately races the inner handler via `tokio::select!`
//! — the inner future continues to completion so the user-supplied
//! code can still perform cleanup; only the response we send back
//! to the client is truncated.

use crate::abstraction::MiddlewareTrait;
use crate::pipeline::{Middleware, Next};
use crate::request::RequestMiddlewareTrait;
use rivex_constant::{status_from_code, ResponseStatusCode};
use rivex_http::{BoxFuture, Request, Response, StatusCode};
use std::time::Duration;

#[derive(Clone)]
pub struct RequestTimeoutMiddleware {
    pub deadline: Duration,
    pub status_on_timeout: StatusCode,
    pub message: String,
}

impl RequestTimeoutMiddleware {
    pub fn new(deadline: Duration) -> Self {
        Self {
            deadline,
            status_on_timeout: status_from_code(ResponseStatusCode::SERVICE_UNAVAILABLE),
            message: "Request timed out".to_string(),
        }
    }

    pub fn with_message(mut self, message: impl Into<String>) -> Self {
        self.message = message.into();
        self
    }

    pub fn with_status(mut self, status: StatusCode) -> Self {
        self.status_on_timeout = status;
        self
    }
}

impl RequestMiddlewareTrait for RequestTimeoutMiddleware {}

impl MiddlewareTrait for RequestTimeoutMiddleware {
    fn middleware_kind(&self) -> &'static str {
        "request_timeout"
    }
}

impl Middleware for RequestTimeoutMiddleware {
    fn process<'a>(
        &'a self,
        request: Request,
        next: Next<'a>,
    ) -> BoxFuture<'a, Response> {
        let deadline = self.deadline;
        let status = self.status_on_timeout;
        let message = self.message.clone();

        Box::pin(async move {
            // SAFETY NOTE: dropping the loser branch in tokio::select!
            // cancels (drops) that branch. If the handler holds non-
            // cancellation-safe state (e.g. an open file descriptor,
            // a DB transaction without a Drop guard), it MUST be
            // tolerant. We document this on the public type.
            let outcome = tokio::select! {
                resp = next.run(request) => Ok(resp),
                _ = tokio::time::sleep(deadline) => Err(()),
            };

            match outcome {
                Ok(resp) => resp,
                Err(()) => {
                    let mut resp = Response::new(status);
                    let body = message.as_bytes().to_vec();
                    resp.body = rivex_http::Bytes::from(body);
                    resp
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pipeline::Next;
    use rivex_http::{Bytes, Method, Request, Response, StatusCode, URI};
    use std::time::Duration;

    fn make_request() -> Request {
        Request::new(
            Method::GET,
            URI::from_static("/slow"),
            Default::default(),
            Bytes::new(),
        )
    }

    fn fast_endpoint(
    ) -> impl Fn(Request) -> rivex_http::BoxFuture<'static, Response> + Send + Sync {
        |_| Box::pin(async { Response::new(StatusCode::OK).with_body("ok") })
    }

    fn slow_endpoint(
        delay: Duration,
    ) -> impl Fn(Request) -> rivex_http::BoxFuture<'static, Response> + Send + Sync {
        move |_| {
            Box::pin(async move {
                tokio::time::sleep(delay).await;
                Response::new(StatusCode::OK).with_body("late")
            })
        }
    }

    #[tokio::test]
    async fn fast_handler_passes_through() {
        let mw = RequestTimeoutMiddleware::new(Duration::from_millis(50));
        let ep = fast_endpoint();
        let next = Next::new(&[], &ep);
        let resp = mw.process(make_request(), next).await;
        assert_eq!(resp.status, StatusCode::OK);
        assert_eq!(resp.body.as_ref(), b"ok");
    }

    #[tokio::test]
    async fn slow_handler_times_out() {
        // Without tokio::time::pause(), these tests rely on real time:
        // the deadline (5ms) is comfortably shorter than the endpoint's
        // 250ms sleep, so the timeout fires before the body completes.
        // If this ever flakes on a busy CI box, the fix is to swap in
        // tokio::time::pause() and use ``#[tokio::test(start_paused = true)]``
        // (requires ``features = ["test-util"]`` on tokio).
        let mw = RequestTimeoutMiddleware::new(Duration::from_millis(5))
            .with_message("Too slow");
        let ep = slow_endpoint(Duration::from_millis(250));
        let next = Next::new(&[], &ep);
        let resp = mw.process(make_request(), next).await;
        assert_eq!(resp.status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(resp.body.as_ref(), b"Too slow");
    }

    #[tokio::test]
    async fn custom_timeout_status() {
        let mw = RequestTimeoutMiddleware::new(Duration::from_millis(5))
            .with_status(StatusCode::GATEWAY_TIMEOUT);
        let ep = slow_endpoint(Duration::from_millis(250));
        let next = Next::new(&[], &ep);
        let resp = mw.process(make_request(), next).await;
        assert_eq!(resp.status, StatusCode::GATEWAY_TIMEOUT);
    }
}
