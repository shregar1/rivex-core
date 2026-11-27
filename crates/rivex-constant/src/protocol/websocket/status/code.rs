use crate::abstraction::ConstantTrait;

use super::super::abstraction::WebSocketConstantTrait;
use super::abstraction::WebSocketStatusConstantTrait;

pub struct WebSocketStatusCode;

impl WebSocketStatusCode {
    pub const SWITCHING_PROTOCOLS: u16 = 101;
    pub const UPGRADE_REQUIRED: u16 = 426;
    pub const BAD_REQUEST: u16 = 400;
    pub const UNAUTHORIZED: u16 = 401;
    pub const FORBIDDEN: u16 = 403;
    pub const INTERNAL_SERVER_ERROR: u16 = 500;
    pub const BAD_GATEWAY: u16 = 502;
    pub const SERVICE_UNAVAILABLE: u16 = 503;
}

impl ConstantTrait for WebSocketStatusCode {
    fn kind(&self) -> &'static str {
        "WebSocketStatusCode"
    }
}

impl WebSocketConstantTrait for WebSocketStatusCode {
    fn ws_kind(&self) -> &'static str {
        "status"
    }
}

impl WebSocketStatusConstantTrait for WebSocketStatusCode {
    fn status_kind(&self) -> &'static str {
        "code"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_handshake_codes() {
        assert_eq!(WebSocketStatusCode::SWITCHING_PROTOCOLS, 101);
        assert_eq!(WebSocketStatusCode::UPGRADE_REQUIRED, 426);
    }
}
