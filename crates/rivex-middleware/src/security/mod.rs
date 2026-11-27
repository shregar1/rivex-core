//! Tier 1 security middleware for Rivex.
//!
//! One file per security control. The protections are wired in once at
//! server start and applied on every request in O(1) (no per-request
//! allocation in the hot path). A typical pipeline order —
//! `TrustedHosts` → `CORS` → `CSRF` → `BodyLimit` → `XSS` → handler —
//! rejects a request as early as possible. `HSTS` and the security
//! headers middleware are response-side so they run on the way out.

pub mod abstraction;
pub mod body_limit;
pub mod cors;
pub mod csrf;
pub mod headers;
pub mod hsts;
pub mod redirect;
pub mod trusted_hosts;
pub mod xss;

pub use abstraction::SecurityMiddlewareTrait;
pub use body_limit::BodyLimitMiddleware;
pub use cors::CORSMiddleware;
pub use csrf::CSRFMiddleware;
pub use headers::{SecurityHeadersBuilder, SecurityHeadersConfig, SecurityHeadersMiddleware};
pub use hsts::HSTSMiddleware;
pub use redirect::HTTPSRedirectMiddleware;
pub use trusted_hosts::TrustedHostsMiddleware;
pub use xss::XSSEscapingMiddleware;
