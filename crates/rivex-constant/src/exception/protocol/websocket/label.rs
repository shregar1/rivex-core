use crate::abstraction::ConstantTrait;
use crate::exception::abstraction::ExceptionConstantTrait;
use crate::protocol::websocket::abstraction::WebSocketConstantTrait;

use super::abstraction::WebSocketExceptionConstantTrait;

pub struct WebSocketExceptionLabel;

impl WebSocketExceptionLabel {
    pub const PROTOCOL_ERROR: &str = "Protocol Error";
    pub const INVALID_FRAME: &str = "Invalid Frame";
    pub const FRAME_TOO_LARGE: &str = "Frame Too Large";
    pub const MESSAGE_TOO_LARGE: &str = "Message Too Large";
    pub const HANDSHAKE_FAILED: &str = "Handshake Failed";
    pub const CONNECTION_CLOSED: &str = "Connection Closed";
    pub const CLOSE_TIMEOUT: &str = "Close Timeout";
    pub const PONG_TIMEOUT: &str = "Pong Timeout";
}

impl ConstantTrait for WebSocketExceptionLabel {
    fn kind(&self) -> &'static str {
        "WebSocketExceptionLabel"
    }
}

impl WebSocketConstantTrait for WebSocketExceptionLabel {
    fn ws_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for WebSocketExceptionLabel {
    fn exception_kind(&self) -> &'static str {
        "websocket"
    }
}

impl WebSocketExceptionConstantTrait for WebSocketExceptionLabel {
    fn ws_exception_kind(&self) -> &'static str {
        "label"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_websocket_labels() {
        assert_eq!(WebSocketExceptionLabel::PROTOCOL_ERROR, "Protocol Error");
        assert_eq!(WebSocketExceptionLabel::HANDSHAKE_FAILED, "Handshake Failed");
    }
}
