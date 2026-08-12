use crate::abstraction::ConstantTrait;

use super::abstraction::WebSocketConstantTrait;

pub struct WebSocketDefault;

impl WebSocketDefault {
    pub const MIN_FRAME_SIZE: usize = 64;
    pub const DEFAULT_FRAME_SIZE: usize = 16 * 1024;
    pub const MAX_FRAME_SIZE: usize = 16 * 1024 * 1024;

    pub const MIN_MESSAGE_SIZE: usize = 64;
    pub const DEFAULT_MESSAGE_SIZE: usize = 64 * 1024;
    pub const MAX_MESSAGE_SIZE: usize = 64 * 1024 * 1024;

    pub const MIN_PING_INTERVAL_SECS: u64 = 1;
    pub const DEFAULT_PING_INTERVAL_SECS: u64 = 30;
    pub const MAX_PING_INTERVAL_SECS: u64 = 600;

    pub const MIN_PONG_TIMEOUT_SECS: u64 = 1;
    pub const DEFAULT_PONG_TIMEOUT_SECS: u64 = 10;
    pub const MAX_PONG_TIMEOUT_SECS: u64 = 120;

    pub const MIN_HANDSHAKE_TIMEOUT_SECS: u64 = 1;
    pub const DEFAULT_HANDSHAKE_TIMEOUT_SECS: u64 = 10;
    pub const MAX_HANDSHAKE_TIMEOUT_SECS: u64 = 120;
}

impl ConstantTrait for WebSocketDefault {
    fn kind(&self) -> &'static str {
        "WebSocketDefault"
    }
}

impl WebSocketConstantTrait for WebSocketDefault {
    fn ws_kind(&self) -> &'static str {
        "default"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ws_bounds_ordered() {
        assert!(WebSocketDefault::MIN_FRAME_SIZE <= WebSocketDefault::DEFAULT_FRAME_SIZE);
        assert!(WebSocketDefault::DEFAULT_FRAME_SIZE <= WebSocketDefault::MAX_FRAME_SIZE);
        assert!(WebSocketDefault::MIN_MESSAGE_SIZE <= WebSocketDefault::DEFAULT_MESSAGE_SIZE);
        assert!(WebSocketDefault::DEFAULT_MESSAGE_SIZE <= WebSocketDefault::MAX_MESSAGE_SIZE);
    }
}
