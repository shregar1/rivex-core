//! Response header trait interfaces and abstractions.

use crate::request::RequestMiddlewareTrait;

/// Trait for response header middleware components.
///
/// Both [`RequestIdHeaderMiddleware`] and [`ReferenceHeaderMiddleware`]
/// stamp a value onto the outgoing response under a configurable header.
///
/// [`RequestIdHeaderMiddleware`]: super::request_id::RequestIdHeaderMiddleware
/// [`ReferenceHeaderMiddleware`]: super::reference_id::ReferenceHeaderMiddleware
pub trait HeaderMiddlewareTrait: RequestMiddlewareTrait {
    /// The response header this middleware writes to.
    fn header_name(&self) -> &str;
}
