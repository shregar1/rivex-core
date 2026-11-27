use crate::abstraction::ConstantTrait;

use super::super::super::abstraction::WebSocketConstantTrait;
use super::abstraction::WebSocketOpenConstantTrait;

pub struct WebSocketOpcodeDescription;

impl WebSocketOpcodeDescription {
    pub const CONTINUATION: &str =
        "Continuation frame — payload continues a previous fragmented message.";
    pub const TEXT: &str =
        "Text frame — UTF-8 encoded text payload.";
    pub const BINARY: &str =
        "Binary frame — opaque binary payload.";
    pub const CLOSE: &str =
        "Close frame — initiates the WebSocket closing handshake; payload may carry a status code and reason.";
    pub const PING: &str =
        "Ping frame — heartbeat probe; the recipient must respond with a Pong containing the same payload.";
    pub const PONG: &str =
        "Pong frame — reply to a Ping, echoing the same payload.";
}

impl ConstantTrait for WebSocketOpcodeDescription {
    fn kind(&self) -> &'static str {
        "WebSocketOpcodeDescription"
    }
}

impl WebSocketConstantTrait for WebSocketOpcodeDescription {
    fn ws_kind(&self) -> &'static str {
        "frame"
    }
}

impl WebSocketOpenConstantTrait for WebSocketOpcodeDescription {
    fn open_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_descriptions_non_empty() {
        assert!(!WebSocketOpcodeDescription::TEXT.is_empty());
        assert!(!WebSocketOpcodeDescription::PING.is_empty());
        assert!(!WebSocketOpcodeDescription::PONG.is_empty());
    }
}
