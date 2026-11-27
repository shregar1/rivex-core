//! HTTP/2 protocol abstraction.

use super::super::ProtocolTrait;

/// Trait for HTTP/2 server / connection / stream components.
pub trait HTTP2ProtocolTrait: ProtocolTrait {
    /// Identifies the HTTP/2 variant (`server`, `connection`,
    /// `stream`, `prioritized`).
    fn http2_kind(&self) -> &'static str;
}
