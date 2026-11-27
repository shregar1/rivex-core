use crate::abstraction::ConstantTrait;
use crate::exception::abstraction::ExceptionConstantTrait;
use crate::protocol::websocket::abstraction::WebSocketConstantTrait;

use super::abstraction::WebSocketExceptionConstantTrait;

pub struct WebSocketExceptionMessage;

impl WebSocketExceptionMessage {
    pub const PROTOCOL_ERROR: &str = "The WebSocket protocol was violated.";
    pub const INVALID_FRAME: &str = "An invalid WebSocket frame was received.";
    pub const FRAME_TOO_LARGE: &str = "The WebSocket frame exceeds the maximum size.";
    pub const MESSAGE_TOO_LARGE: &str = "The WebSocket message exceeds the maximum size.";
    pub const HANDSHAKE_FAILED: &str = "The WebSocket handshake failed.";
    pub const CONNECTION_CLOSED: &str = "The WebSocket connection was closed.";
    pub const CLOSE_TIMEOUT: &str = "The WebSocket close handshake timed out.";
    pub const PONG_TIMEOUT: &str = "The WebSocket peer did not respond to a ping.";
}

impl ConstantTrait for WebSocketExceptionMessage {
    fn kind(&self) -> &'static str {
        "WebSocketExceptionMessage"
    }
}

impl WebSocketConstantTrait for WebSocketExceptionMessage {
    fn ws_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for WebSocketExceptionMessage {
    fn exception_kind(&self) -> &'static str {
        "websocket"
    }
}

impl WebSocketExceptionConstantTrait for WebSocketExceptionMessage {
    fn ws_exception_kind(&self) -> &'static str {
        "message"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_websocket_messages() {
        assert!(!WebSocketExceptionMessage::PROTOCOL_ERROR.is_empty());
        assert!(!WebSocketExceptionMessage::PONG_TIMEOUT.is_empty());
    }
}
