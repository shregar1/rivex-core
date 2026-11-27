use crate::abstraction::ConstantTrait;

use super::super::abstraction::WebSocketConstantTrait;
use super::abstraction::WebSocketResponseConstantTrait;

pub struct WebSocketResponseHeader;

impl WebSocketResponseHeader {
    pub const UPGRADE: &str = "upgrade";
    pub const CONNECTION: &str = "connection";
    pub const SEC_WEBSOCKET_ACCEPT: &str = "sec-websocket-accept";
    pub const SEC_WEBSOCKET_EXTENSIONS: &str = "sec-websocket-extensions";
    pub const SEC_WEBSOCKET_PROTOCOL: &str = "sec-websocket-protocol";
}

impl ConstantTrait for WebSocketResponseHeader {
    fn kind(&self) -> &'static str {
        "WebSocketResponseHeader"
    }
}

impl WebSocketConstantTrait for WebSocketResponseHeader {
    fn ws_kind(&self) -> &'static str {
        "response"
    }
}

impl WebSocketResponseConstantTrait for WebSocketResponseHeader {
    fn response_kind(&self) -> &'static str {
        "header"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_response_headers() {
        assert_eq!(WebSocketResponseHeader::UPGRADE, "upgrade");
        assert_eq!(WebSocketResponseHeader::SEC_WEBSOCKET_ACCEPT, "sec-websocket-accept");
    }
}
