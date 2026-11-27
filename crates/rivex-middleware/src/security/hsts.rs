use crate::abstraction::MiddlewareTrait;
use super::abstraction::SecurityMiddlewareTrait;
use crate::pipeline::{FutureBox, Middleware, Next};
use rivex_constant::SecurityHeader;
use rivex_http::{HeaderValue, Request, Response};

/// HSTS (Strict Transport Security) — response-side only.
///
/// Adds `Strict-Transport-Security: max-age=N; includeSubDomains; preload`
/// to every response. Cheap (one header insert) so it can run on
/// every request without any per-request work.
pub struct HSTSMiddleware {
    value: HeaderValue,
}

impl HSTSMiddleware {
    pub fn new(max_age: u32, include_subdomains: bool, preload: bool) -> Self {
        let mut v = format!("max-age={max_age}");
        if include_subdomains {
            v.push_str("; includeSubDomains");
        }
        if preload {
            v.push_str("; preload");
        }
        Self {
            value: HeaderValue::from_str(&v).expect("HSTS header is ASCII"),
        }
    }
}

impl MiddlewareTrait for HSTSMiddleware {
    fn middleware_kind(&self) -> &'static str {
        "security_hsts"
    }
}

impl SecurityMiddlewareTrait for HSTSMiddleware {
    fn security_kind(&self) -> &'static str {
        "hsts"
    }
}

impl Middleware for HSTSMiddleware {
    fn process<'a>(
        &'a self,
        request: Request,
        next: Next<'a>,
    ) -> FutureBox<'a, Response> {
        let value = self.value.clone();
        Box::pin(async move {
            let mut resp = next.run(request).await;
            resp.headers
                .insert(SecurityHeader::STRICT_TRANSPORT_SECURITY, value);
            resp
        })
    }
}
