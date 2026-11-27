use crate::abstraction::ConstantTrait;
use crate::exception::abstraction::ExceptionConstantTrait;
use crate::protocol::quic::abstraction::QuicConstantTrait;

use super::abstraction::QuicExceptionConstantTrait;

pub struct QuicExceptionLabel;

impl QuicExceptionLabel {
    pub const INTERNAL_ERROR: &str = "Internal Error";
    pub const CONNECTION_REFUSED: &str = "Connection Refused";
    pub const CONNECTION_CLOSED: &str = "Connection Closed";
    pub const CONNECTION_RESET: &str = "Connection Reset";
    pub const HANDSHAKE_FAILED: &str = "Handshake Failed";
    pub const TRANSPORT_PARAMETER_ERROR: &str = "Transport Parameter Error";
    pub const PROTOCOL_VIOLATION: &str = "Protocol Violation";
    pub const FLOW_CONTROL_ERROR: &str = "Flow Control Error";
    pub const STREAM_LIMIT_ERROR: &str = "Stream Limit Error";
    pub const CONNECTION_ID_LIMIT: &str = "Connection ID Limit";
    pub const CRYPTO_ERROR: &str = "Crypto Error";
    pub const TIMEOUT: &str = "Timeout";
}

impl ConstantTrait for QuicExceptionLabel {
    fn kind(&self) -> &'static str {
        "QuicExceptionLabel"
    }
}

impl QuicConstantTrait for QuicExceptionLabel {
    fn quic_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for QuicExceptionLabel {
    fn exception_kind(&self) -> &'static str {
        "quic"
    }
}

impl QuicExceptionConstantTrait for QuicExceptionLabel {
    fn quic_exception_kind(&self) -> &'static str {
        "label"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_quic_labels() {
        assert_eq!(QuicExceptionLabel::CONNECTION_REFUSED, "Connection Refused");
        assert_eq!(QuicExceptionLabel::PROTOCOL_VIOLATION, "Protocol Violation");
        assert_eq!(QuicExceptionLabel::HANDSHAKE_FAILED, "Handshake Failed");
    }
}
