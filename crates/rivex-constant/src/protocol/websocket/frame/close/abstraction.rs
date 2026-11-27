use super::super::super::abstraction::WebSocketConstantTrait;

/// Trait for WebSocket-close-frame constants (close codes, labels, descriptions).
pub trait WebSocketCloseConstantTrait: WebSocketConstantTrait {
    fn close_kind(&self) -> &'static str;
}
