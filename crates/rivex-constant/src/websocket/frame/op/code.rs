use crate::abstraction::ConstantTrait;

use super::super::super::abstraction::WebSocketConstantTrait;
use super::abstraction::WebSocketOpenConstantTrait;

pub struct WebSocketOpcode;

impl WebSocketOpcode {
    pub const CONTINUATION: u8 = 0x0;
    pub const TEXT: u8 = 0x1;
    pub const BINARY: u8 = 0x2;
    pub const CLOSE: u8 = 0x8;
    pub const PING: u8 = 0x9;
    pub const PONG: u8 = 0xA;
}

impl ConstantTrait for WebSocketOpcode {
    fn kind(&self) -> &'static str {
        "WebSocketOpcode"
    }
}

impl WebSocketConstantTrait for WebSocketOpcode {
    fn ws_kind(&self) -> &'static str {
        "frame"
    }
}

impl WebSocketOpenConstantTrait for WebSocketOpcode {
    fn open_kind(&self) -> &'static str {
        "opcode"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_opcodes() {
        assert_eq!(WebSocketOpcode::TEXT, 0x1);
        assert_eq!(WebSocketOpcode::BINARY, 0x2);
        assert_eq!(WebSocketOpcode::CLOSE, 0x8);
        assert_eq!(WebSocketOpcode::PING, 0x9);
        assert_eq!(WebSocketOpcode::PONG, 0xA);
    }
}
