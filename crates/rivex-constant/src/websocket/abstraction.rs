//! WebSocket-specific constant trait interfaces and abstractions.

use crate::abstraction::ConstantTrait;

/// Trait for WebSocket-layer constants.
///
/// Exposes a `ws_kind` identifying the role of the constant
/// (default, description, method, status, frame, request, response, ...).
pub trait WebSocketConstantTrait: ConstantTrait {
    fn ws_kind(&self) -> &'static str;
}
