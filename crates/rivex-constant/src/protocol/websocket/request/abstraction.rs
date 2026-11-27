use super::super::abstraction::WebSocketConstantTrait;

/// Trait for WebSocket-upgrade request constants.
pub trait WebSocketRequestConstantTrait: WebSocketConstantTrait {
    fn request_kind(&self) -> &'static str;
}
