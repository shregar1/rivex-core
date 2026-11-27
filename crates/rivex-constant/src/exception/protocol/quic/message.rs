use crate::abstraction::ConstantTrait;
use crate::exception::abstraction::ExceptionConstantTrait;
use crate::protocol::quic::abstraction::QuicConstantTrait;

use super::abstraction::QuicExceptionConstantTrait;

pub struct QuicExceptionMessage;

impl QuicExceptionMessage {
    pub const INTERNAL_ERROR: &str = "An internal QUIC error occurred.";
    pub const CONNECTION_REFUSED: &str = "The QUIC connection was refused.";
    pub const CONNECTION_CLOSED: &str = "The QUIC connection was closed.";
    pub const CONNECTION_RESET: &str = "The QUIC connection was reset.";
    pub const HANDSHAKE_FAILED: &str = "The QUIC handshake failed.";
    pub const TRANSPORT_PARAMETER_ERROR: &str = "The peer sent invalid transport parameters.";
    pub const PROTOCOL_VIOLATION: &str = "A QUIC protocol violation occurred.";
    pub const FLOW_CONTROL_ERROR: &str = "The peer violated flow-control limits.";
    pub const STREAM_LIMIT_ERROR: &str = "The stream limit was exceeded.";
    pub const CONNECTION_ID_LIMIT: &str = "The connection ID limit was exceeded.";
    pub const CRYPTO_ERROR: &str = "A QUIC cryptographic error occurred.";
    pub const TIMEOUT: &str = "The QUIC connection timed out.";
}

impl ConstantTrait for QuicExceptionMessage {
    fn kind(&self) -> &'static str {
        "QuicExceptionMessage"
    }
}

impl QuicConstantTrait for QuicExceptionMessage {
    fn quic_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for QuicExceptionMessage {
    fn exception_kind(&self) -> &'static str {
        "quic"
    }
}

impl QuicExceptionConstantTrait for QuicExceptionMessage {
    fn quic_exception_kind(&self) -> &'static str {
        "message"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_quic_messages() {
        assert!(!QuicExceptionMessage::CONNECTION_REFUSED.is_empty());
        assert!(!QuicExceptionMessage::TIMEOUT.is_empty());
    }
}
