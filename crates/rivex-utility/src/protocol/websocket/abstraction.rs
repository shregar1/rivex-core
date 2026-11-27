//! WebSocket protocol abstraction.

use super::super::ProtocolTrait;

/// Trait for WebSocket server / client / connection components.
pub trait WebSocketProtocolTrait: ProtocolTrait {
    /// Identifies the WebSocket variant (`server`, `client`,
    /// `connection`, `frame`).
    fn websocket_kind(&self) -> &'static str;
}
