//! WebTransport protocol abstraction.

use super::super::ProtocolTrait;

/// Trait for WebTransport session / stream components.
pub trait WebTransportProtocolTrait: ProtocolTrait {
    /// Identifies the WebTransport variant (`server`, `session`,
    /// `stream`).
    fn webtransport_kind(&self) -> &'static str;
}
