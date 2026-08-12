use crate::abstraction::ConstantTrait;

use super::super::super::abstraction::WebSocketConstantTrait;
use super::abstraction::WebSocketCloseConstantTrait;

pub struct WebSocketCloseCode;

impl WebSocketCloseCode {
    pub const NORMAL: u16 = 1000;
    pub const GOING_AWAY: u16 = 1001;
    pub const PROTOCOL_ERROR: u16 = 1002;
    pub const UNSUPPORTED_DATA: u16 = 1003;
    pub const NO_STATUS_RECEIVED: u16 = 1005;
    pub const ABNORMAL_CLOSURE: u16 = 1006;
    pub const INVALID_FRAME_PAYLOAD_DATA: u16 = 1007;
    pub const POLICY_VIOLATION: u16 = 1008;
    pub const MESSAGE_TOO_BIG: u16 = 1009;
    pub const MANDATORY_EXTENSION: u16 = 1010;
    pub const INTERNAL_SERVER_ERROR: u16 = 1011;
    pub const TLS_HANDSHAKE: u16 = 1015;
}

impl ConstantTrait for WebSocketCloseCode {
    fn kind(&self) -> &'static str {
        "WebSocketCloseCode"
    }
}

impl WebSocketConstantTrait for WebSocketCloseCode {
    fn ws_kind(&self) -> &'static str {
        "frame"
    }
}

impl WebSocketCloseConstantTrait for WebSocketCloseCode {
    fn close_kind(&self) -> &'static str {
        "code"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_close_codes() {
        assert_eq!(WebSocketCloseCode::NORMAL, 1000);
        assert_eq!(WebSocketCloseCode::GOING_AWAY, 1001);
        assert_eq!(WebSocketCloseCode::PROTOCOL_ERROR, 1002);
    }
}
