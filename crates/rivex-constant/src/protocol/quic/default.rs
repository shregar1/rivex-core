use crate::abstraction::ConstantTrait;

use super::abstraction::QuicConstantTrait;

pub struct QuicDefault;

impl QuicDefault {
    pub const MIN_IDLE_TIMEOUT_SECS: u64 = 1;
    pub const DEFAULT_IDLE_TIMEOUT_SECS: u64 = 30;
    pub const MAX_IDLE_TIMEOUT_SECS: u64 = 600;

    pub const MIN_MAX_STREAMS: u64 = 1;
    pub const DEFAULT_MAX_STREAMS: u64 = 100;
    pub const MAX_MAX_STREAMS: u64 = 10_000;

    pub const MIN_INITIAL_PACKET_SIZE: u64 = 1200;
    pub const DEFAULT_INITIAL_PACKET_SIZE: u64 = 1200;
    pub const MAX_INITIAL_PACKET_SIZE: u64 = 1500;

    pub const MIN_HANDSHAKE_TIMEOUT_SECS: u64 = 1;
    pub const DEFAULT_HANDSHAKE_TIMEOUT_SECS: u64 = 10;
    pub const MAX_HANDSHAKE_TIMEOUT_SECS: u64 = 60;
}

impl ConstantTrait for QuicDefault {
    fn kind(&self) -> &'static str {
        "QuicDefault"
    }
}

impl QuicConstantTrait for QuicDefault {
    fn quic_kind(&self) -> &'static str {
        "default"
    }
}
