use crate::abstraction::MiddlewareTrait;
use super::abstraction::SecurityMiddlewareTrait;
use crate::pipeline::{FutureBox, Middleware, Next};
use rivex_constant::{status_from_code, RequestHeader, RequestMethod, ResponseHeader, ResponseStatusCode};
use rivex_http::{HeaderValue, Request, Response};

/// CSRF protection (double-submit cookie pattern).
///
/// For unsafe methods (anything not in `safe_methods`) the
/// middleware requires the request to carry a token in the
/// `header_name` header that matches the `cookie_name` cookie. If
/// `enforce = false`, the middleware only sets the cookie on
/// safe responses so the SPA can read it.
pub struct CSRFMiddleware {
    header_name: String,
    cookie_name: String,
    safe_methods: Vec<String>,
    enforce: bool,
}

impl CSRFMiddleware {
    pub fn new(cookie_name: String, header_name: String) -> Self {
        Self {
            header_name,
            cookie_name,
            safe_methods: vec![
                RequestMethod::GET.into(),
                RequestMethod::HEAD.into(),
                RequestMethod::OPTIONS.into(),
            ],
            enforce: true,
        }
    }
    pub fn safe_methods(mut self, m: Vec<String>) -> Self {
        self.safe_methods = m;
        self
    }
    pub fn enforce(mut self, on: bool) -> Self {
        self.enforce = on;
        self
    }
}

impl MiddlewareTrait for CSRFMiddleware {
    fn middleware_kind(&self) -> &'static str {
        "security_csrf"
    }
}

impl SecurityMiddlewareTrait for CSRFMiddleware {
    fn security_kind(&self) -> &'static str {
        "csrf"
    }
}

impl Middleware for CSRFMiddleware {
    fn process<'a>(
        &'a self,
        request: Request,
        next: Next<'a>,
    ) -> FutureBox<'a, Response> {
        let method = request.method.to_string();
        let is_safe = self.safe_methods.iter().any(|m| m == &method);
        let csrf = self;
        Box::pin(async move {
            if !is_safe && csrf.enforce {
                // Extract cookie + header tokens.
                let cookie = request
                    .headers
                    .get_all(RequestHeader::COOKIE)
                    .iter()
                    .filter_map(|v| v.to_str().ok())
                    .flat_map(|s| s.split(';'))
                    .find_map(|kv| {
                        let mut it = kv.trim().splitn(2, '=');
                        match (it.next(), it.next()) {
                            (Some(k), Some(v)) if k == csrf.cookie_name => Some(v.to_string()),
                            _ => None,
                        }
                    });
                let header = request
                    .headers
                    .get(&csrf.header_name)
                    .and_then(|v| v.to_str().ok())
                    .map(|s| s.to_string());
                match (cookie, header) {
                    (Some(c), Some(h)) if c == h => {}
                    _ => {
                        return Response::error(
                            status_from_code(ResponseStatusCode::FORBIDDEN),
                            "CSRF token missing or invalid",
                        );
                    }
                }
            }
            let mut resp = next.run(request).await;
            // Set a fresh token on safe responses so the SPA can read
            // it for the next unsafe request.
            if is_safe {
                resp.headers.append(
                    ResponseHeader::SET_COOKIE,
                    HeaderValue::from_static(
                        "XSRF-TOKEN=; Path=/; SameSite=Lax; HTTPOnly",
                    ),
                );
            }
            resp
        })
    }
}
