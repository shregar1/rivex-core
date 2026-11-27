use crate::abstraction::ConstantTrait;

use super::super::abstraction::QuicConstantTrait;
use super::abstraction::QuicStatusConstantTrait;

pub struct QuicStatusCode;

impl QuicStatusCode {
    pub const NO_ERROR: u64 = 0x0;
    pub const INTERNAL_ERROR: u64 = 0x1;
    pub const CONNECTION_REFUSED: u64 = 0x2;
    pub const FLOW_CONTROL_ERROR: u64 = 0x3;
    pub const STREAM_LIMIT_ERROR: u64 = 0x4;
    pub const STREAM_STATE_ERROR: u64 = 0x5;
    pub const FINAL_SIZE_ERROR: u64 = 0x6;
    pub const FRAME_ENCODING_ERROR: u64 = 0x7;
    pub const TRANSPORT_PARAMETER_ERROR: u64 = 0x8;
    pub const CONNECTION_ID_LIMIT_ERROR: u64 = 0x9;
    pub const PROTOCOL_VIOLATION: u64 = 0xA;
    pub const INVALID_TOKEN: u64 = 0xB;
    pub const APPLICATION_ERROR: u64 = 0xC;
    pub const CRYPTO_BUFFER_EXCEEDED: u64 = 0xD;
    pub const KEY_UPDATE_ERROR: u64 = 0xE;
    pub const AEAD_LIMIT_REACHED: u64 = 0xF;
    pub const NO_VIABLE_PATH: u64 = 0x10;
}

impl ConstantTrait for QuicStatusCode {
    fn kind(&self) -> &'static str {
        "QuicStatusCode"
    }
}

impl QuicConstantTrait for QuicStatusCode {
    fn quic_kind(&self) -> &'static str {
        "status"
    }
}

impl QuicStatusConstantTrait for QuicStatusCode {
    fn status_kind(&self) -> &'static str {
        "code"
    }
}
