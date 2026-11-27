use crate::abstraction::ConstantTrait;
use crate::exception::abstraction::ExceptionConstantTrait;
use crate::protocol::websocket::abstraction::WebSocketConstantTrait;

use super::abstraction::WebSocketExceptionConstantTrait;

pub struct WebSocketExceptionCode;

impl WebSocketExceptionCode {
    pub const PROTOCOL_ERROR: &str = "protocol_error";
    pub const INVALID_FRAME: &str = "invalid_frame";
    pub const FRAME_TOO_LARGE: &str = "frame_too_large";
    pub const MESSAGE_TOO_LARGE: &str = "message_too_large";
    pub const HANDSHAKE_FAILED: &str = "handshake_failed";
    pub const CONNECTION_CLOSED: &str = "connection_closed";
    pub const CLOSE_TIMEOUT: &str = "close_timeout";
    pub const PONG_TIMEOUT: &str = "pong_timeout";
}

impl ConstantTrait for WebSocketExceptionCode {
    fn kind(&self) -> &'static str {
        "WebSocketExceptionCode"
    }
}

impl WebSocketConstantTrait for WebSocketExceptionCode {
    fn ws_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for WebSocketExceptionCode {
    fn exception_kind(&self) -> &'static str {
        "websocket"
    }
}

impl WebSocketExceptionConstantTrait for WebSocketExceptionCode {
    fn ws_exception_kind(&self) -> &'static str {
        "code"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_websocket_codes() {
        assert_eq!(WebSocketExceptionCode::PROTOCOL_ERROR, "protocol_error");
        assert_eq!(WebSocketExceptionCode::INVALID_FRAME, "invalid_frame");
        assert_eq!(WebSocketExceptionCode::HANDSHAKE_FAILED, "handshake_failed");
    }
}
