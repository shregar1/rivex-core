use super::super::abstraction::WebSocketConstantTrait;

/// Trait for WebSocket-upgrade response constants.
pub trait WebSocketResponseConstantTrait: WebSocketConstantTrait {
    fn response_kind(&self) -> &'static str;
}
