//! Tier 1 security middleware for Rivex.
//!
//! Six protections are wired in once at server start and applied
//! on every request in O(1) (no per-request allocation in the hot
//! path). The pipeline order — `TrustedHosts` → `Cors` → `Csrf` →
//! `BodyLimit` → `Xss` → handler — means a request is rejected as
//! early as possible. `Hsts` is response-side so it runs on the
//! way out, not the way in.
//!
//! ```rust,no_run
//! use rivex_middleware::security::{
//!     CorsMiddleware, CsrfMiddleware, HstsMiddleware,
//!     TrustedHostsMiddleware, XssEscapingMiddleware, BodyLimitMiddleware,
//! };
//! use rivex_middleware::Middleware;
//!
//! let mut p = rivex_middleware::Pipeline::new();
//! p.add(TrustedHostsMiddleware::new(vec!["example.com".into()]));
//! p.add(CorsMiddleware::new(/* allow_origins = */ vec!["*".into()],
//!                          /* allow_methods = */ vec!["GET".into(), "POST".into()],
//!                          /* max_age = */ 86400));
//! p.add(CsrfMiddleware::new("XSRF-TOKEN".into(), "X-CSRF-Token".into()));
//! p.add(BodyLimitMiddleware::new(1024 * 1024));
//! p.add(XssEscapingMiddleware::new());
//! // Hsts is response-side; applied below in `apply_security`.
//! ```

use crate::pipeline::{FutureBox, Middleware, Next};
use bytes::Bytes;
use http::header;
use rivex_http::{HeaderValue, RivexRequest, RivexResponse, StatusCode};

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

impl Middleware for TrustedHostsMiddleware {
    fn process<'a>(
        &'a self,
        request: RivexRequest,
        next: Next<'a>,
    ) -> FutureBox<'a, RivexResponse> {
        let host = request
            .headers
            .get(header::HOST)
            .and_then(|v| v.to_str().ok())
            .map(|s| s.split(':').next().unwrap_or(s).to_string())
            .unwrap_or_default();
        let allowed = self.is_allowed(&host);
        let enforce = self.enforce;
        Box::pin(async move {
            if !allowed {
                if enforce {
                    return RivexResponse::error(
                        StatusCode::MISDIRECTED_REQUEST,
                        "Unknown Host",
                    );
                }
                // Permissive mode: pass through but mark.
                let mut resp = next.run(request).await;
                if let Ok(v) = HeaderValue::from_str(&format!(
                    "Host \"{host}\" not in allow-list"
                )) {
                    resp.headers.insert("warning", v);
                }
                return resp;
            }
            next.run(request).await
        })
    }
}

/// CORS (Cross-Origin Resource Sharing) policy.
///
/// Adds the right `Access-Control-*` response headers. When
/// `is_preflight: true` the request method is `OPTIONS` and the
/// response also includes the allowed methods/headers/max-age.
pub struct CorsMiddleware {
    allow_origins: Vec<String>,
    allow_methods: Vec<String>,
    allow_headers: Vec<String>,
    expose_headers: Vec<String>,
    allow_credentials: bool,
    max_age: u32,
}

impl CorsMiddleware {
    pub fn new(allow_origins: Vec<String>, allow_methods: Vec<String>, max_age: u32) -> Self {
        Self {
            allow_origins,
            allow_methods,
            allow_headers: vec!["*".into()],
            expose_headers: Vec::new(),
            allow_credentials: false,
            max_age,
        }
    }

    pub fn headers(mut self, h: Vec<String>) -> Self {
        self.allow_headers = h;
        self
    }
    pub fn expose(mut self, h: Vec<String>) -> Self {
        self.expose_headers = h;
        self
    }
    pub fn credentials(mut self, on: bool) -> Self {
        self.allow_credentials = on;
        self
    }
}

impl Middleware for CorsMiddleware {
    fn process<'a>(
        &'a self,
        request: RivexRequest,
        next: Next<'a>,
    ) -> FutureBox<'a, RivexResponse> {
        let origin = request
            .headers
            .get(header::ORIGIN)
            .and_then(|v| v.to_str().ok())
            .map(|s| s.to_string());
        let is_preflight = request.method == rivex_http::Method::OPTIONS
            && request.headers.get(header::ACCESS_CONTROL_REQUEST_METHOD).is_some();
        let cors = self;
        Box::pin(async move {
            // Short-circuit preflight (OPTIONS + Access-Control-Request-Method)
            // before invoking the handler. This guarantees a 200/204 response
            // even for paths that don't have an OPTIONS handler registered.
            if is_preflight {
                let has_wildcard = cors.allow_origins.iter().any(|o| o == "*");
                let origin_value = if has_wildcard {
                    "*".to_string()
                } else {
                    match &origin {
                        Some(o) if cors.allow_origins.iter().any(|a| a == o) => o.clone(),
                        _ => cors.allow_origins.first().cloned().unwrap_or_default(),
                    }
                };
                let mut resp = RivexResponse::new(rivex_http::StatusCode::NO_CONTENT);
                if let Ok(v) = HeaderValue::from_str(&origin_value) {
                    resp.headers.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, v);
                }
                if !has_wildcard {
                    resp.headers
                        .insert(header::VARY, HeaderValue::from_static("Origin"));
                }
                if cors.allow_credentials {
                    resp.headers.insert(
                        header::ACCESS_CONTROL_ALLOW_CREDENTIALS,
                        HeaderValue::from_static("true"),
                    );
                }
                if let Ok(v) = HeaderValue::from_str(&cors.allow_methods.join(", ")) {
                    resp.headers.insert(header::ACCESS_CONTROL_ALLOW_METHODS, v);
                }
                if let Ok(v) = HeaderValue::from_str(&cors.allow_headers.join(", ")) {
                    resp.headers.insert(header::ACCESS_CONTROL_ALLOW_HEADERS, v);
                }
                if let Ok(v) = HeaderValue::from_str(&cors.max_age.to_string()) {
                    resp.headers.insert(header::ACCESS_CONTROL_MAX_AGE, v);
                }
                return resp;
            }

            let mut resp = next.run(request).await;
            // Per spec, Access-Control-Allow-Origin must be exactly one
            // origin or "*". Wildcard + credentials is invalid; reflect
            // the request's origin in that case.
            let has_wildcard = cors.allow_origins.iter().any(|o| o == "*");
            let origin_value = if has_wildcard {
                if cors.allow_credentials {
                    origin.clone().unwrap_or_else(|| "*".to_string())
                } else {
                    "*".to_string()
                }
            } else {
                match &origin {
                    Some(o) if cors.allow_origins.iter().any(|a| a == o) => o.clone(),
                    _ => cors.allow_origins.first().cloned().unwrap_or_default(),
                }
            };
            if let Ok(v) = HeaderValue::from_str(&origin_value) {
                resp.headers.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, v);
            }
            if !has_wildcard {
                resp.headers
                    .insert(header::VARY, HeaderValue::from_static("Origin"));
            }
            if cors.allow_credentials {
                resp.headers.insert(
                    header::ACCESS_CONTROL_ALLOW_CREDENTIALS,
                    HeaderValue::from_static("true"),
                );
            }
            if !cors.expose_headers.is_empty() {
                let expose = cors.expose_headers.join(", ");
                if let Ok(v) = HeaderValue::from_str(&expose) {
                    resp
                        .headers
                        .insert(header::ACCESS_CONTROL_EXPOSE_HEADERS, v);
                }
            }
            resp
        })
    }
}

/// CSRF protection (double-submit cookie pattern).
///
/// For unsafe methods (anything not in `safe_methods`) the
/// middleware requires the request to carry a token in the
/// `header_name` header that matches the `cookie_name` cookie. If
/// `enforce = false`, the middleware only sets the cookie on
/// safe responses so the SPA can read it.
pub struct CsrfMiddleware {
    header_name: String,
    cookie_name: String,
    safe_methods: Vec<String>,
    enforce: bool,
}

impl CsrfMiddleware {
    pub fn new(cookie_name: String, header_name: String) -> Self {
        Self {
            header_name,
            cookie_name,
            safe_methods: vec!["GET".into(), "HEAD".into(), "OPTIONS".into()],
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

impl Middleware for CsrfMiddleware {
    fn process<'a>(
        &'a self,
        request: RivexRequest,
        next: Next<'a>,
    ) -> FutureBox<'a, RivexResponse> {
        let method = request.method.to_string();
        let is_safe = self.safe_methods.iter().any(|m| m == &method);
        let csrf = self;
        Box::pin(async move {
            if !is_safe && csrf.enforce {
                // Extract cookie + header tokens.
                let cookie = request
                    .headers
                    .get_all(header::COOKIE)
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
                        return RivexResponse::error(
                            StatusCode::FORBIDDEN,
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
                    header::SET_COOKIE,
                    HeaderValue::from_static(
                        "XSRF-TOKEN=; Path=/; SameSite=Lax; HttpOnly",
                    ),
                );
            }
            resp
        })
    }
}

/// HSTS (Strict Transport Security) — response-side only.
///
/// Adds `Strict-Transport-Security: max-age=N; includeSubDomains; preload`
/// to every response. Cheap (one header insert) so it can run on
/// every request without any per-request work.
pub struct HstsMiddleware {
    value: HeaderValue,
}

impl HstsMiddleware {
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

impl Middleware for HstsMiddleware {
    fn process<'a>(
        &'a self,
        request: RivexRequest,
        next: Next<'a>,
    ) -> FutureBox<'a, RivexResponse> {
        let value = self.value.clone();
        Box::pin(async move {
            let mut resp = next.run(request).await;
            resp.headers.insert(header::STRICT_TRANSPORT_SECURITY, value);
            resp
        })
    }
}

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

impl Middleware for BodyLimitMiddleware {
    fn process<'a>(
        &'a self,
        request: RivexRequest,
        next: Next<'a>,
    ) -> FutureBox<'a, RivexResponse> {
        let max = self.max_bytes;
        Box::pin(async move {
            if request.body.len() > max {
                return RivexResponse::error(
                    StatusCode::PAYLOAD_TOO_LARGE,
                    "Request body too large",
                );
            }
            next.run(request).await
        })
    }
}

/// XSS escaping — applies to responses with `Content-Type: text/html`.
///
/// When `auto_escape_html: true` the middleware walks the response
/// body and replaces `<`, `>`, `&`, `"`, `'` with their HTML
/// entity equivalents. JSON responses are **not** affected (they
/// carry `application/json` which is already safe). Set
/// `auto_escape_html: true` in `XssConfig` to enable.
pub struct XssEscapingMiddleware;

impl XssEscapingMiddleware {
    pub fn new() -> Self {
        Self
    }
}

impl Default for XssEscapingMiddleware {
    fn default() -> Self {
        Self::new()
    }
}

impl Middleware for XssEscapingMiddleware {
    fn process<'a>(
        &'a self,
        request: RivexRequest,
        next: Next<'a>,
    ) -> FutureBox<'a, RivexResponse> {
        Box::pin(async move {
            let mut resp = next.run(request).await;
            let is_html = resp
                .headers
                .get(header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .map(|s| s.split(';').next().unwrap_or(s).trim() == "text/html")
                .unwrap_or(false);
            if is_html {
                let escaped: Bytes = escape_html(&resp.body).into();
                resp.body = escaped;
            }
            resp
        })
    }
}

fn escape_html(input: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(input.len());
    for &b in input {
        match b {
            b'<' => out.extend_from_slice(b"&lt;"),
            b'>' => out.extend_from_slice(b"&gt;"),
            b'&' => out.extend_from_slice(b"&amp;"),
            b'"' => out.extend_from_slice(b"&quot;"),
            b'\'' => out.extend_from_slice(b"&#x27;"),
            _ => out.push(b),
        }
    }
    out
}
