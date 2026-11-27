use super::super::super::abstraction::WebSocketConstantTrait;

/// Trait for WebSocket-open-frame constants (opcodes, descriptions).
pub trait WebSocketOpenConstantTrait: WebSocketConstantTrait {
    fn open_kind(&self) -> &'static str;
}
