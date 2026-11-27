use crate::abstraction::ConstantTrait;

use super::super::abstraction::WebSocketConstantTrait;
use super::abstraction::WebSocketRequestConstantTrait;

pub struct WebSocketRequestHeader;

impl WebSocketRequestHeader {
    pub const UPGRADE: &str = "upgrade";
    pub const CONNECTION: &str = "connection";
    pub const SEC_WEBSOCKET_KEY: &str = "sec-websocket-key";
    pub const SEC_WEBSOCKET_VERSION: &str = "sec-websocket-version";
    pub const SEC_WEBSOCKET_EXTENSIONS: &str = "sec-websocket-extensions";
    pub const SEC_WEBSOCKET_PROTOCOL: &str = "sec-websocket-protocol";
    pub const ORIGIN: &str = "origin";
    pub const HOST: &str = "host";
}

impl ConstantTrait for WebSocketRequestHeader {
    fn kind(&self) -> &'static str {
        "WebSocketRequestHeader"
    }
}

impl WebSocketConstantTrait for WebSocketRequestHeader {
    fn ws_kind(&self) -> &'static str {
        "request"
    }
}

impl WebSocketRequestConstantTrait for WebSocketRequestHeader {
    fn request_kind(&self) -> &'static str {
        "header"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_request_headers() {
        assert_eq!(WebSocketRequestHeader::UPGRADE, "upgrade");
        assert_eq!(WebSocketRequestHeader::SEC_WEBSOCKET_KEY, "sec-websocket-key");
        assert_eq!(WebSocketRequestHeader::SEC_WEBSOCKET_VERSION, "sec-websocket-version");
    }
}
