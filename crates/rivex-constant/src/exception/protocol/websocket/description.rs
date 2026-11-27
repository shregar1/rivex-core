use crate::abstraction::ConstantTrait;
use crate::exception::abstraction::ExceptionConstantTrait;
use crate::protocol::websocket::abstraction::WebSocketConstantTrait;

use super::abstraction::WebSocketExceptionConstantTrait;

pub struct WebSocketExceptionDescription;

impl WebSocketExceptionDescription {
    pub const PROTOCOL_ERROR: &str =
        "The peer sent a frame that violates the WebSocket protocol.";
    pub const INVALID_FRAME: &str =
        "A frame with an invalid opcode, reserved bit, or fragmentation sequence was received.";
    pub const FRAME_TOO_LARGE: &str =
        "A single WebSocket frame exceeded the configured maximum frame size.";
    pub const MESSAGE_TOO_LARGE: &str =
        "A WebSocket message exceeded the configured maximum message size.";
    pub const HANDSHAKE_FAILED: &str =
        "The WebSocket opening handshake could not be completed successfully.";
    pub const CONNECTION_CLOSED: &str =
        "The WebSocket connection was closed, with or without a close frame.";
    pub const CLOSE_TIMEOUT: &str =
        "The peer did not respond to a close frame within the configured timeout.";
    pub const PONG_TIMEOUT: &str =
        "The peer did not answer a ping with a pong within the configured timeout.";
}

impl ConstantTrait for WebSocketExceptionDescription {
    fn kind(&self) -> &'static str {
        "WebSocketExceptionDescription"
    }
}

impl WebSocketConstantTrait for WebSocketExceptionDescription {
    fn ws_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for WebSocketExceptionDescription {
    fn exception_kind(&self) -> &'static str {
        "websocket"
    }
}

impl WebSocketExceptionConstantTrait for WebSocketExceptionDescription {
    fn ws_exception_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_websocket_descriptions() {
        assert!(!WebSocketExceptionDescription::PROTOCOL_ERROR.is_empty());
        assert!(!WebSocketExceptionDescription::PONG_TIMEOUT.is_empty());
    }
}
