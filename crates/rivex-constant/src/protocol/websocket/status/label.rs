use crate::abstraction::ConstantTrait;

use super::super::abstraction::WebSocketConstantTrait;
use super::abstraction::WebSocketStatusConstantTrait;

pub struct WebSocketStatusLabel;

impl WebSocketStatusLabel {
    pub const REASON_SWITCHING_PROTOCOLS: &str = "Switching Protocols";
    pub const REASON_UPGRADE_REQUIRED: &str = "Upgrade Required";
    pub const REASON_BAD_REQUEST: &str = "Bad Request";
    pub const REASON_UNAUTHORIZED: &str = "Unauthorized";
    pub const REASON_FORBIDDEN: &str = "Forbidden";
    pub const REASON_INTERNAL_SERVER_ERROR: &str = "Internal Server Error";
    pub const REASON_BAD_GATEWAY: &str = "Bad Gateway";
    pub const REASON_SERVICE_UNAVAILABLE: &str = "Service Unavailable";
}

pub fn ws_status_label_for_code(code: u16) -> &'static str {
    match code {
        101 => WebSocketStatusLabel::REASON_SWITCHING_PROTOCOLS,
        426 => WebSocketStatusLabel::REASON_UPGRADE_REQUIRED,
        400 => WebSocketStatusLabel::REASON_BAD_REQUEST,
        401 => WebSocketStatusLabel::REASON_UNAUTHORIZED,
        403 => WebSocketStatusLabel::REASON_FORBIDDEN,
        500 => WebSocketStatusLabel::REASON_INTERNAL_SERVER_ERROR,
        502 => WebSocketStatusLabel::REASON_BAD_GATEWAY,
        503 => WebSocketStatusLabel::REASON_SERVICE_UNAVAILABLE,
        _ => "",
    }
}

impl ConstantTrait for WebSocketStatusLabel {
    fn kind(&self) -> &'static str {
        "WebSocketStatusLabel"
    }
}

impl WebSocketConstantTrait for WebSocketStatusLabel {
    fn ws_kind(&self) -> &'static str {
        "status"
    }
}

impl WebSocketStatusConstantTrait for WebSocketStatusLabel {
    fn status_kind(&self) -> &'static str {
        "label"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_label_known() {
        assert_eq!(ws_status_label_for_code(101), "Switching Protocols");
        assert_eq!(ws_status_label_for_code(426), "Upgrade Required");
    }

    #[test]
    fn test_label_unknown() {
        assert_eq!(ws_status_label_for_code(999), "");
    }
}
