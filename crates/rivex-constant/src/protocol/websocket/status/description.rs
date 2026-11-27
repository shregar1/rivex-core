use crate::abstraction::ConstantTrait;

use super::super::abstraction::WebSocketConstantTrait;
use super::abstraction::WebSocketStatusConstantTrait;

pub struct WebSocketStatusDescription;

impl WebSocketStatusDescription {
    pub const SWITCHING_PROTOCOLS: &str =
        "Server agrees to switch protocols as requested by the client; the WebSocket handshake succeeds.";
    pub const UPGRADE_REQUIRED: &str =
        "Server refuses the connection because the client did not request an upgrade to WebSocket.";
    pub const BAD_REQUEST: &str =
        "Server rejects the upgrade because the request was malformed or missing required headers.";
    pub const UNAUTHORIZED: &str =
        "Server requires authentication before completing the WebSocket handshake.";
    pub const FORBIDDEN: &str =
        "Server understands the request but refuses to allow the WebSocket connection.";
    pub const INTERNAL_SERVER_ERROR: &str =
        "Server encountered an unexpected error while processing the WebSocket handshake.";
    pub const BAD_GATEWAY: &str =
        "Server acting as a gateway or proxy received an invalid response during the WebSocket handshake.";
    pub const SERVICE_UNAVAILABLE: &str =
        "Server is temporarily unable to accept new WebSocket connections.";
}

impl ConstantTrait for WebSocketStatusDescription {
    fn kind(&self) -> &'static str {
        "WebSocketStatusDescription"
    }
}

impl WebSocketConstantTrait for WebSocketStatusDescription {
    fn ws_kind(&self) -> &'static str {
        "status"
    }
}

impl WebSocketStatusConstantTrait for WebSocketStatusDescription {
    fn status_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_descriptions_non_empty() {
        assert!(!WebSocketStatusDescription::SWITCHING_PROTOCOLS.is_empty());
        assert!(!WebSocketStatusDescription::UPGRADE_REQUIRED.is_empty());
    }
}
