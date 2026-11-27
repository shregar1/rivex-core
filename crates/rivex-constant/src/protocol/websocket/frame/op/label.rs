use crate::abstraction::ConstantTrait;

use super::super::super::abstraction::WebSocketConstantTrait;
use super::abstraction::WebSocketOpenConstantTrait;

pub struct WebSocketOpcodeLabel;

impl WebSocketOpcodeLabel {
    pub const CONTINUATION: &str = "Continuation";
    pub const TEXT: &str = "Text";
    pub const BINARY: &str = "Binary";
    pub const CLOSE: &str = "Close";
    pub const PING: &str = "Ping";
    pub const PONG: &str = "Pong";
}

pub fn label_for_opcode(opcode: u8) -> &'static str {
    match opcode & 0x0F {
        0x0 => WebSocketOpcodeLabel::CONTINUATION,
        0x1 => WebSocketOpcodeLabel::TEXT,
        0x2 => WebSocketOpcodeLabel::BINARY,
        0x8 => WebSocketOpcodeLabel::CLOSE,
        0x9 => WebSocketOpcodeLabel::PING,
        0xA => WebSocketOpcodeLabel::PONG,
        _ => "",
    }
}

impl ConstantTrait for WebSocketOpcodeLabel {
    fn kind(&self) -> &'static str {
        "WebSocketOpcodeLabel"
    }
}

impl WebSocketConstantTrait for WebSocketOpcodeLabel {
    fn ws_kind(&self) -> &'static str {
        "frame"
    }
}

impl WebSocketOpenConstantTrait for WebSocketOpcodeLabel {
    fn open_kind(&self) -> &'static str {
        "label"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_labels() {
        assert_eq!(label_for_opcode(0x1), "Text");
        assert_eq!(label_for_opcode(0x2), "Binary");
        assert_eq!(label_for_opcode(0x9), "Ping");
    }

    #[test]
    fn test_label_unknown() {
        assert_eq!(label_for_opcode(0xF), "");
    }
}
