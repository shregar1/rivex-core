use crate::abstraction::MiddlewareTrait;
use super::abstraction::SecurityMiddlewareTrait;
use crate::pipeline::{FutureBox, Middleware, Next};
use rivex_constant::{status_from_code, RequestHeader, ResponseHeader, ResponseStatusCode};
use rivex_http::{HeaderValue, Request, Response};

/// Reject requests whose `Host` header is not in the allow-list.
///
/// `*` matches any host (do **not** use in production). Wildcard
/// sub-domains are supported via `*.example.com`. The middleware
/// returns 421 Misdirected Request on a miss and 200 with a
/// `Warning` header when `enforce = false`.
pub struct TrustedHostsMiddleware {
    allowed: Vec<String>,
    enforce: bool,
}

impl TrustedHostsMiddleware {
    pub fn new(allowed: Vec<String>) -> Self {
        Self { allowed, enforce: true }
    }

    pub fn permissive() -> Self {
        Self { allowed: vec!["*".into()], enforce: false }
    }

    fn is_allowed(&self, host: &str) -> bool {
        for a in &self.allowed {
            if a == "*" {
                return true;
            }
            if a == host {
                return true;
            }
            if let Some(suffix) = a.strip_prefix("*.") {
                if host.ends_with(suffix) && host.len() > suffix.len() + 1
                    && host.as_bytes()[host.len() - suffix.len() - 1] == b'.'
                {
                    return true;
                }
            }
        }
        false
    }
}

impl MiddlewareTrait for TrustedHostsMiddleware {
    fn middleware_kind(&self) -> &'static str {
        "security_trusted_hosts"
    }
}

impl SecurityMiddlewareTrait for TrustedHostsMiddleware {
    fn security_kind(&self) -> &'static str {
        "trusted_hosts"
    }
}

impl Middleware for TrustedHostsMiddleware {
    fn process<'a>(
        &'a self,
        request: Request,
        next: Next<'a>,
    ) -> FutureBox<'a, Response> {
        let host = request
            .headers
            .get(RequestHeader::HOST)
            .and_then(|v| v.to_str().ok())
            .map(|s| s.split(':').next().unwrap_or(s).to_string())
            .unwrap_or_default();
        let allowed = self.is_allowed(&host);
        let enforce = self.enforce;
        Box::pin(async move {
            if !allowed {
                if enforce {
                    return Response::error(
                        status_from_code(ResponseStatusCode::MISDIRECTED_REQUEST),
                        "Unknown Host",
                    );
                }
                // Permissive mode: pass through but mark.
                let mut resp = next.run(request).await;
                if let Ok(v) = HeaderValue::from_str(&format!(
                    "Host \"{host}\" not in allow-list"
                )) {
                    resp.headers.insert(ResponseHeader::WARNING, v);
                }
                return resp;
            }
            next.run(request).await
        })
    }
}
