//! Tier 1 security configuration for Rivex.
//!
//! Every field is optional. When unset the corresponding protection
//! is a no-op so existing apps keep their current behaviour byte-for-byte.
//! All six configs are designed to be wired in once at server-start
//! time and applied on every request without any per-request allocation
//! in the hot path (header values live in `Bytes`/string-slice form
//! after first request).
//!
//! # Examples
//!
//! ```rust,no_run
//! use rivex_server::security::{SecurityConfig, CorsConfig, HstsConfig, CsrfConfig};
//!
//! let sec = SecurityConfig::default()
//!     .with_cors(CorsConfig {
//!         allow_origins: vec!["https://example.com".into()],
//!         allow_methods: vec!["GET".into(), "POST".into()],
//!         allow_headers: vec!["content-type".into(), "authorization".into()],
//!         expose_headers: vec![],
//!         allow_credentials: true,
//!         max_age: 86400,
//!     })
//!     .with_hsts(HstsConfig {
//!         max_age: 31_536_000,
//!         include_subdomains: true,
//!         preload: true,
//!     })
//!     .with_trusted_hosts(vec!["example.com".into(), "*.example.com".into()])
//!     .with_max_body_size(1024 * 1024); // 1 MiB
//! ```

/// CORS (Cross-Origin Resource Sharing) policy.
///
/// A single `*` entry in `allow_origins` matches every origin.
/// `allow_credentials: true` with `*` is forbidden by the CORS spec —
/// the server reflects the request's `Origin` instead in that case.
#[derive(Debug, Clone, Default)]
pub struct CorsConfig {
    pub allow_origins: Vec<String>,
    pub allow_methods: Vec<String>,
    pub allow_headers: Vec<String>,
    pub expose_headers: Vec<String>,
    pub allow_credentials: bool,
    pub max_age: u32,
}

/// CSRF protection (Synchronizer Token Pattern + double-submit cookie).
///
/// `safe_methods` are the verbs that don't require a token (per
/// RFC 7231 §4.2.1). The framework looks for the token in the
/// request header named by `header_name` and validates it against
/// either the `XSRF-TOKEN` cookie (double-submit) or a server-side
/// store (token, not implemented yet — left to the app).
#[derive(Debug, Clone)]
pub struct CsrfConfig {
    pub header_name: String,
    pub cookie_name: String,
    pub safe_methods: Vec<String>,
    /// When `true`, requests without a matching token are rejected
    /// with 403. When `false`, the middleware only *adds* a token
    /// cookie to safe responses so the SPA can read it.
    pub enforce: bool,
}

impl Default for CsrfConfig {
    fn default() -> Self {
        Self {
            header_name: "X-CSRF-Token".into(),
            cookie_name: "XSRF-TOKEN".into(),
            safe_methods: vec!["GET".into(), "HEAD".into(), "OPTIONS".into()],
            enforce: true,
        }
    }
}

/// HSTS (HTTP Strict Transport Security) policy.
///
/// Sent as `Strict-Transport-Security: max-age=N; includeSubDomains; preload`.
/// `preload` should only be set after submitting to
/// <https://hstspreload.org>.
#[derive(Debug, Clone)]
pub struct HstsConfig {
    pub max_age: u32,
    pub include_subdomains: bool,
    pub preload: bool,
}

impl Default for HstsConfig {
    fn default() -> Self {
        Self {
            max_age: 31_536_000, // 1 year
            include_subdomains: true,
            preload: false,
        }
    }
}

/// Trusted-host validation (Host header allow-list).
///
/// `*` matches any host (do **not** use in production). Wildcard
/// sub-domains are supported via `*.example.com`.
#[derive(Debug, Clone, Default)]
pub struct TrustedHostsConfig {
    pub allowed: Vec<String>,
    /// When `true` and the Host header doesn't match, the server
    /// returns 421 Misdirected Request. When `false`, the request
    /// is allowed through with a warning header.
    pub enforce: bool,
}

/// XSS escaping options for HTML responses.
///
/// JSON responses are not affected (they're already safe — `<` is
/// valid JSON only as `\u003c`). For HTML, the framework provides
/// `HtmlSafe` wrappers via `rivex_http::response::html_safe()` that
/// escape `<`, `>`, `&`, `"`, `'` in user-supplied values.
#[derive(Debug, Clone, Default)]
pub struct XssConfig {
    /// When `true`, the framework inspects every response with
    /// `Content-Type: text/html` and escapes `body` through a
    /// recursive HTML escaper before writing. Use this only when
    /// your app actually serves raw HTML strings.
    pub auto_escape_html: bool,
}

/// All Tier 1 security knobs in one place.
///
/// Pass to [`Server::with_security`](crate::Server::with_security)
/// (and the sync equivalent) at startup.
#[derive(Debug, Clone, Default)]
pub struct SecurityConfig {
    pub cors: Option<CorsConfig>,
    pub csrf: Option<CsrfConfig>,
    pub hsts: Option<HstsConfig>,
    pub trusted_hosts: Option<TrustedHostsConfig>,
    pub xss: Option<XssConfig>,
    /// Default per-request body cap. Per-route overrides can be
    /// set via `RivexResponse::with_max_body_size()`.
    pub max_body_size: Option<usize>,
}

impl SecurityConfig {
    pub fn with_cors(mut self, c: CorsConfig) -> Self {
        self.cors = Some(c);
        self
    }
    pub fn with_csrf(mut self, c: CsrfConfig) -> Self {
        self.csrf = Some(c);
        self
    }
    pub fn with_hsts(mut self, c: HstsConfig) -> Self {
        self.hsts = Some(c);
        self
    }
    pub fn with_trusted_hosts(mut self, allowed: Vec<String>) -> Self {
        self.trusted_hosts = Some(TrustedHostsConfig {
            allowed,
            enforce: true,
        });
        self
    }
    pub fn with_xss(mut self, c: XssConfig) -> Self {
        self.xss = Some(c);
        self
    }
    pub fn with_max_body_size(mut self, bytes: usize) -> Self {
        self.max_body_size = Some(bytes);
        self
    }
    /// Returns `true` if any protection is enabled.
    pub fn is_active(&self) -> bool {
        self.cors.is_some()
            || self.csrf.is_some()
            || self.hsts.is_some()
            || self.trusted_hosts.is_some()
            || self.xss.is_some()
            || self.max_body_size.is_some()
    }
}
