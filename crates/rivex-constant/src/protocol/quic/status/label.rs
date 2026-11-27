use crate::abstraction::ConstantTrait;

use super::super::abstraction::QuicConstantTrait;
use super::abstraction::QuicStatusConstantTrait;

pub struct QuicStatusLabel;

impl QuicStatusLabel {
    pub const REASON_NO_ERROR: &str = "No error";
    pub const REASON_INTERNAL_ERROR: &str = "Internal error";
    pub const REASON_CONNECTION_REFUSED: &str = "Server refused the connection";
    pub const REASON_FLOW_CONTROL_ERROR: &str = "Flow control error";
    pub const REASON_STREAM_LIMIT_ERROR: &str = "Too many streams opened";
    pub const REASON_STREAM_STATE_ERROR: &str = "Frame received in invalid stream state";
    pub const REASON_FINAL_SIZE_ERROR: &str = "Final size error";
    pub const REASON_FRAME_ENCODING_ERROR: &str = "Frame encoding error";
    pub const REASON_TRANSPORT_PARAMETER_ERROR: &str = "Transport parameter error";
    pub const REASON_CONNECTION_ID_LIMIT_ERROR: &str = "Too many connection IDs";
    pub const REASON_PROTOCOL_VIOLATION: &str = "Generic protocol violation";
    pub const REASON_INVALID_TOKEN: &str = "Invalid retry token";
    pub const REASON_APPLICATION_ERROR: &str = "Application-layer error";
    pub const REASON_CRYPTO_BUFFER_EXCEEDED: &str = "Crypto buffer exceeded";
    pub const REASON_KEY_UPDATE_ERROR: &str = "Key update error";
    pub const REASON_AEAD_LIMIT_REACHED: &str = "AEAD limit reached";
    pub const REASON_NO_VIABLE_PATH: &str = "No viable path";
}

impl ConstantTrait for QuicStatusLabel {
    fn kind(&self) -> &'static str {
        "QuicStatusLabel"
    }
}

impl QuicConstantTrait for QuicStatusLabel {
    fn quic_kind(&self) -> &'static str {
        "status"
    }
}

impl QuicStatusConstantTrait for QuicStatusLabel {
    fn status_kind(&self) -> &'static str {
        "label"
    }
}
