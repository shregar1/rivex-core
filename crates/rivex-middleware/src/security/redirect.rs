use crate::abstraction::MiddlewareTrait;
use super::abstraction::SecurityMiddlewareTrait;
use rivex_constant::{status_from_code, RequestHeader, ResponseStatusCode};
use rivex_http::{BoxFuture, Request, Response};

use crate::{Middleware, Next};

pub struct HTTPSRedirectMiddleware;

impl HTTPSRedirectMiddleware {
    pub fn new() -> Self {
        Self
    }
}

impl Default for HTTPSRedirectMiddleware {
    fn default() -> Self {
        Self::new()
    }
}

impl MiddlewareTrait for HTTPSRedirectMiddleware {
    fn middleware_kind(&self) -> &'static str {
        "security_https_redirect"
    }
}

impl SecurityMiddlewareTrait for HTTPSRedirectMiddleware {
    fn security_kind(&self) -> &'static str {
        "https_redirect"
    }
}

impl Middleware for HTTPSRedirectMiddleware {
    fn process<'a>(
        &'a self,
        request: Request,
        next: Next<'a>,
    ) -> BoxFuture<'a, Response> {
        Box::pin(async move {
            let scheme = request
                .header(RequestHeader::X_FORWARDED_PROTO)
                .unwrap_or("http");

            if scheme == "https" {
                return next.run(request).await;
            }

            let host = request.header(RequestHeader::HOST).unwrap_or("localhost");
            let path = request.path();
            let qs = request.query_string();

            let url = if qs.is_empty() {
                format!("https://{}{}", host, path)
            } else {
                format!("https://{}{}?{}", host, path, qs)
            };

            Response::redirect(
                status_from_code(ResponseStatusCode::TEMPORARY_REDIRECT),
                &url,
            )
        })
    }
}
