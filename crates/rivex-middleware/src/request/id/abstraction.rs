//! Request identifier trait interfaces and abstractions.

use crate::request::RequestMiddlewareTrait;

/// Trait for request identifier middleware components.
///
/// Both [`RequestIdMiddleware`] and [`CorrelationIdMiddleware`] read a
/// per-request identifier from a configurable inbound header and install
/// it as a typed request extension.
///
/// [`RequestIdMiddleware`]: super::request::RequestIdMiddleware
/// [`CorrelationIdMiddleware`]: super::correlation::CorrelationIdMiddleware
pub trait RequestIdMiddlewareTrait: RequestMiddlewareTrait {
    /// The inbound header this middleware reads the identifier from.
    fn inbound_header(&self) -> &str;
}
