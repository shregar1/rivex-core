//! WebSocket-specific constant trait interfaces and abstractions.

use crate::protocol::abstraction::ProtocolConstantTrait;

/// Trait for WebSocket-layer constants.
///
/// Exposes a `ws_kind` identifying the role of the constant
/// (default, description, method, status, frame, request, response, ...).
pub trait WebSocketConstantTrait: ProtocolConstantTrait {
    fn ws_kind(&self) -> &'static str;
}
