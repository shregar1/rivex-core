//! HTTP/1.1 protocol abstraction.

use super::super::ProtocolTrait;

/// Trait for HTTP/1.1 server / connection components.
pub trait HTTP1ProtocolTrait: ProtocolTrait {
    /// Identifies the HTTP/1.1 variant (`server`, `connection`,
    /// `keep_alive`).
    fn http1_kind(&self) -> &'static str;
}
