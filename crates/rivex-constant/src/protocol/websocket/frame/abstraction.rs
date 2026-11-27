use super::super::abstraction::WebSocketConstantTrait;

/// Trait for WebSocket-frame constants.
pub trait WebSocketFrameConstantTrait: WebSocketConstantTrait {
    fn frame_kind(&self) -> &'static str;
}
