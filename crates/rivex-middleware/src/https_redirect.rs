use rivex_http::{BoxFuture, RivexRequest, RivexResponse, StatusCode};

use crate::{Middleware, Next};

pub struct HttpsRedirectMiddleware;

impl HttpsRedirectMiddleware {
    pub fn new() -> Self {
        Self
    }
}

impl Default for HttpsRedirectMiddleware {
    fn default() -> Self {
        Self::new()
    }
}

impl Middleware for HttpsRedirectMiddleware {
    fn process<'a>(
        &'a self,
        request: RivexRequest,
        next: Next<'a>,
    ) -> BoxFuture<'a, RivexResponse> {
        Box::pin(async move {
            let scheme = request.header("x-forwarded-proto").unwrap_or("http");

            if scheme == "https" {
                return next.run(request).await;
            }

            let host = request.header("host").unwrap_or("localhost");
            let path = request.path();
            let qs = request.query_string();

            let url = if qs.is_empty() {
                format!("https://{}{}", host, path)
            } else {
                format!("https://{}{}?{}", host, path, qs)
            };

            RivexResponse::redirect(StatusCode::TEMPORARY_REDIRECT, &url)
        })
    }
}
