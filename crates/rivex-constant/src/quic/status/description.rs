use crate::abstraction::ConstantTrait;

use super::super::abstraction::QuicConstantTrait;
use super::abstraction::QuicStatusConstantTrait;

pub struct QuicStatusDescription;

impl QuicStatusDescription {
    pub const NO_ERROR: &str = "No error — graceful close of the connection.";
    pub const INTERNAL_ERROR: &str = "Endpoint encountered an internal error and cannot continue.";
    pub const CONNECTION_REFUSED: &str = "Server refused the connection.";
    pub const FLOW_CONTROL_ERROR: &str = "Peer violated flow-control limits.";
    pub const STREAM_LIMIT_ERROR: &str = "Peer opened more streams than allowed.";
    pub const STREAM_STATE_ERROR: &str = "Peer sent a frame in an invalid stream state.";
    pub const FINAL_SIZE_ERROR: &str = "Received a STREAM frame with data beyond the final size.";
    pub const FRAME_ENCODING_ERROR: &str = "Frame encoding error — frame could not be parsed.";
    pub const TRANSPORT_PARAMETER_ERROR: &str = "Transport parameter error during the handshake.";
    pub const CONNECTION_ID_LIMIT_ERROR: &str = "Peer exceeded the connection ID limit.";
    pub const PROTOCOL_VIOLATION: &str = "Generic protocol violation detected.";
    pub const INVALID_TOKEN: &str = "Retry token provided by the server was invalid.";
    pub const APPLICATION_ERROR: &str = "Application-layer error reported by the peer.";
    pub const CRYPTO_BUFFER_EXCEEDED: &str = "TLS handshake could not complete within the cryptographic buffer limit.";
    pub const KEY_UPDATE_ERROR: &str = "Key update failed during the connection.";
    pub const AEAD_LIMIT_REACHED: &str = "AEAD usage limit was reached before the key phase could be updated.";
    pub const NO_VIABLE_PATH: &str = "The endpoint has no viable network path for the connection.";
}

impl ConstantTrait for QuicStatusDescription {
    fn kind(&self) -> &'static str {
        "QuicStatusDescription"
    }
}

impl QuicConstantTrait for QuicStatusDescription {
    fn quic_kind(&self) -> &'static str {
        "status"
    }
}

impl QuicStatusConstantTrait for QuicStatusDescription {
    fn status_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_descriptions_non_empty() {
        assert!(!QuicStatusDescription::NO_ERROR.is_empty());
        assert!(!QuicStatusDescription::INTERNAL_ERROR.is_empty());
        assert!(!QuicStatusDescription::NO_VIABLE_PATH.is_empty());
    }
}
