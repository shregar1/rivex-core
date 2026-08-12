use crate::abstraction::ConstantTrait;

use super::super::super::abstraction::WebSocketConstantTrait;
use super::abstraction::WebSocketCloseConstantTrait;

pub struct WebSocketCloseLabel;

impl WebSocketCloseLabel {
    pub const NORMAL: &str = "Normal closure";
    pub const GOING_AWAY: &str = "Going away";
    pub const PROTOCOL_ERROR: &str = "Protocol error";
    pub const UNSUPPORTED_DATA: &str = "Unsupported data";
    pub const NO_STATUS_RECEIVED: &str = "No status received";
    pub const ABNORMAL_CLOSURE: &str = "Abnormal closure";
    pub const INVALID_FRAME_PAYLOAD_DATA: &str = "Invalid frame payload data";
    pub const POLICY_VIOLATION: &str = "Policy violation";
    pub const MESSAGE_TOO_BIG: &str = "Message too big";
    pub const MANDATORY_EXTENSION: &str = "Mandatory extension";
    pub const INTERNAL_SERVER_ERROR: &str = "Internal server error";
    pub const TLS_HANDSHAKE: &str = "TLS handshake";
}

pub fn close_label_for_code(code: u16) -> &'static str {
    match code {
        1000 => WebSocketCloseLabel::NORMAL,
        1001 => WebSocketCloseLabel::GOING_AWAY,
        1002 => WebSocketCloseLabel::PROTOCOL_ERROR,
        1003 => WebSocketCloseLabel::UNSUPPORTED_DATA,
        1005 => WebSocketCloseLabel::NO_STATUS_RECEIVED,
        1006 => WebSocketCloseLabel::ABNORMAL_CLOSURE,
        1007 => WebSocketCloseLabel::INVALID_FRAME_PAYLOAD_DATA,
        1008 => WebSocketCloseLabel::POLICY_VIOLATION,
        1009 => WebSocketCloseLabel::MESSAGE_TOO_BIG,
        1010 => WebSocketCloseLabel::MANDATORY_EXTENSION,
        1011 => WebSocketCloseLabel::INTERNAL_SERVER_ERROR,
        1015 => WebSocketCloseLabel::TLS_HANDSHAKE,
        _ => "",
    }
}

impl ConstantTrait for WebSocketCloseLabel {
    fn kind(&self) -> &'static str {
        "WebSocketCloseLabel"
    }
}

impl WebSocketConstantTrait for WebSocketCloseLabel {
    fn ws_kind(&self) -> &'static str {
        "frame"
    }
}

impl WebSocketCloseConstantTrait for WebSocketCloseLabel {
    fn close_kind(&self) -> &'static str {
        "label"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_close_labels() {
        assert_eq!(close_label_for_code(1000), "Normal closure");
        assert_eq!(close_label_for_code(1011), "Internal server error");
    }
}
