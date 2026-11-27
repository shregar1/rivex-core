//! Security trait interfaces and abstractions.

use crate::abstraction::MiddlewareTrait;

/// Trait for security middleware components.
///
/// Each component implements its own operations as inherent methods
/// ([`TrustedHostsMiddleware`] gates on the Host header,
/// [`CORSMiddleware`]s manage cross-origin policy, [`CSRFMiddleware`]
/// enforces the double-submit cookie pattern, [`HSTSMiddleware`] and
/// [`SecurityHeadersMiddleware`] are response-side, [`BodyLimitMiddleware`]
/// caps request size, [`XSSEscapingMiddleware`] escapes HTML output)
/// and implements this trait as a common identity marker.
///
/// [`TrustedHostsMiddleware`]: super::trusted_hosts::TrustedHostsMiddleware
/// [`CORSMiddleware`]: super::cors::CORSMiddleware
/// [`CSRFMiddleware`]: super::csrf::CSRFMiddleware
/// [`HSTSMiddleware`]: super::hsts::HSTSMiddleware
/// [`SecurityHeadersMiddleware`]: super::headers::SecurityHeadersMiddleware
/// [`BodyLimitMiddleware`]: super::body_limit::BodyLimitMiddleware
/// [`XSSEscapingMiddleware`]: super::xss::XSSEscapingMiddleware
pub trait SecurityMiddlewareTrait: MiddlewareTrait {
    /// Identifies the security control
    /// (trusted_hosts, cors, csrf, hsts, body_limit, xss, headers).
    fn security_kind(&self) -> &'static str;
}
