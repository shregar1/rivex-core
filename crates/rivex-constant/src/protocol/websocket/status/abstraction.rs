use super::super::abstraction::WebSocketConstantTrait;

/// Trait for WebSocket-handshake status constants.
pub trait WebSocketStatusConstantTrait: WebSocketConstantTrait {
    fn status_kind(&self) -> &'static str;
}
