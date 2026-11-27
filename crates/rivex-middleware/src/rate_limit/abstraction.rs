//! Rate limit trait interfaces and abstractions.

use crate::abstraction::MiddlewareTrait;

/// Trait for rate limiting middleware components.
///
/// Every rate limiter implements its own operations (token bucket backed,
/// key selection) as inherent methods on the concrete types
/// ([`IpRateLimiter`] limits per client IP, [`RequestRateLimiter`] limits
/// the whole server) and implements this trait as a common identity marker.
///
/// [`IpRateLimiter`]: super::ip::IpRateLimiter
/// [`RequestRateLimiter`]: super::request::RequestRateLimiter
pub trait RateLimiterTrait: MiddlewareTrait {
    /// Check if a request is allowed for a key. Returns (allowed, remaining).
    fn check(&self, key: &str) -> (bool, u32);

    /// The configured maximum number of requests per window.
    fn max_requests(&self) -> u32;
}
