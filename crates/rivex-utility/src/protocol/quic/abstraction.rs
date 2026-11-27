//! HTTP/3 protocol abstraction (HTTP over QUIC).

use super::super::ProtocolTrait;

/// Trait for HTTP/3 server / connection / stream components.
pub trait QUICProtocolTrait: ProtocolTrait {
    /// Identifies the HTTP/3 variant (`server`, `connection`,
    /// `stream`, `quic`).
    fn quic_kind(&self) -> &'static str;
}
