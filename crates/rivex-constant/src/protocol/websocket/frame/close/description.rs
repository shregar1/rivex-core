use crate::abstraction::ConstantTrait;

use super::super::super::abstraction::WebSocketConstantTrait;
use super::abstraction::WebSocketCloseConstantTrait;

pub struct WebSocketCloseDescription;

impl WebSocketCloseDescription {
    pub const NORMAL: &str =
        "Normal closure — the connection was successfully closed with no error.";
    pub const GOING_AWAY: &str =
        "Going away — the endpoint is going away (server shutdown or browser navigating away).";
    pub const PROTOCOL_ERROR: &str =
        "Protocol error — the endpoint terminated the connection due to a WebSocket protocol error.";
    pub const UNSUPPORTED_DATA: &str =
        "Unsupported data — the endpoint received a message of a type it cannot accept.";
    pub const NO_STATUS_RECEIVED: &str =
        "No status received — reserved status code that must not be set on close frames.";
    pub const ABNORMAL_CLOSURE: &str =
        "Abnormal closure — reserved status code indicating the connection was closed without a close frame.";
    pub const INVALID_FRAME_PAYLOAD_DATA: &str =
        "Invalid frame payload data — the endpoint received a message with inconsistent data (e.g. non-UTF-8 in a text message).";
    pub const POLICY_VIOLATION: &str =
        "Policy violation — the endpoint received a message that violates its policy.";
    pub const MESSAGE_TOO_BIG: &str =
        "Message too big — the endpoint received a message that exceeds its size limit.";
    pub const MANDATORY_EXTENSION: &str =
        "Mandatory extension — the client expected the server to negotiate one or more extensions, but the server did not.";
    pub const INTERNAL_SERVER_ERROR: &str =
        "Internal server error — the server encountered an unexpected condition that prevented it from fulfilling the request.";
    pub const TLS_HANDSHAKE: &str =
        "TLS handshake — reserved status code that must not be set on close frames; indicates the connection was closed due to a TLS handshake failure.";
}

impl ConstantTrait for WebSocketCloseDescription {
    fn kind(&self) -> &'static str {
        "WebSocketCloseDescription"
    }
}

impl WebSocketConstantTrait for WebSocketCloseDescription {
    fn ws_kind(&self) -> &'static str {
        "frame"
    }
}

impl WebSocketCloseConstantTrait for WebSocketCloseDescription {
    fn close_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_descriptions_non_empty() {
        assert!(!WebSocketCloseDescription::NORMAL.is_empty());
        assert!(!WebSocketCloseDescription::PROTOCOL_ERROR.is_empty());
    }
}
