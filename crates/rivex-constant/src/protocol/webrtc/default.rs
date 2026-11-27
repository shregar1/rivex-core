use crate::abstraction::ConstantTrait;

use super::abstraction::WebRTCConstantTrait;

pub struct WebRTCDefault;

impl WebRTCDefault {
    pub const MIN_ICE_GATHERING_TIMEOUT_SECS: u64 = 1;
    pub const DEFAULT_ICE_GATHERING_TIMEOUT_SECS: u64 = 10;
    pub const MAX_ICE_GATHERING_TIMEOUT_SECS: u64 = 60;

    pub const MIN_STUN_RETRANSMIT_MS: u64 = 50;
    pub const DEFAULT_STUN_RETRANSMIT_MS: u64 = 500;
    pub const MAX_STUN_RETRANSMIT_MS: u64 = 5000;

    pub const MIN_DTLS_HANDSHAKE_TIMEOUT_SECS: u64 = 1;
    pub const DEFAULT_DTLS_HANDSHAKE_TIMEOUT_SECS: u64 = 30;
    pub const MAX_DTLS_HANDSHAKE_TIMEOUT_SECS: u64 = 120;
}

impl ConstantTrait for WebRTCDefault {
    fn kind(&self) -> &'static str {
        "WebRTCDefault"
    }
}

impl WebRTCConstantTrait for WebRTCDefault {
    fn rtc_kind(&self) -> &'static str {
        "default"
    }
}
