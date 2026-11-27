use crate::abstraction::ConstantTrait;

use super::abstraction::WebSocketConstantTrait;

pub struct WebSocketDescription;

impl WebSocketDescription {
    pub const FRAME_SIZE: &str =
        "Maximum size of a single WebSocket frame; larger messages must be fragmented across multiple frames.";
    pub const MESSAGE_SIZE: &str =
        "Maximum size of an assembled WebSocket message; controls memory usage for buffering fragmented messages.";
    pub const PING_INTERVAL: &str =
        "Interval at which the server emits ping frames to verify the connection is still alive.";
    pub const PONG_TIMEOUT: &str =
        "Maximum time to wait for a pong reply before considering the peer dead.";
    pub const HANDSHAKE_TIMEOUT: &str =
        "Maximum time allowed to complete the initial HTTP upgrade handshake before failing the connection.";
}

impl ConstantTrait for WebSocketDescription {
    fn kind(&self) -> &'static str {
        "WebSocketDescription"
    }
}

impl WebSocketConstantTrait for WebSocketDescription {
    fn ws_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_descriptions_non_empty() {
        assert!(!WebSocketDescription::FRAME_SIZE.is_empty());
        assert!(!WebSocketDescription::HANDSHAKE_TIMEOUT.is_empty());
    }
}
