use crate::abstraction::ConstantTrait;
use crate::exception::abstraction::ExceptionConstantTrait;
use crate::protocol::quic::abstraction::QuicConstantTrait;

use super::abstraction::QuicExceptionConstantTrait;

pub struct QuicExceptionCode;

impl QuicExceptionCode {
    pub const INTERNAL_ERROR: &str = "internal_error";
    pub const CONNECTION_REFUSED: &str = "connection_refused";
    pub const CONNECTION_CLOSED: &str = "connection_closed";
    pub const CONNECTION_RESET: &str = "connection_reset";
    pub const HANDSHAKE_FAILED: &str = "handshake_failed";
    pub const TRANSPORT_PARAMETER_ERROR: &str = "transport_parameter_error";
    pub const PROTOCOL_VIOLATION: &str = "protocol_violation";
    pub const FLOW_CONTROL_ERROR: &str = "flow_control_error";
    pub const STREAM_LIMIT_ERROR: &str = "stream_limit_error";
    pub const CONNECTION_ID_LIMIT: &str = "connection_id_limit";
    pub const CRYPTO_ERROR: &str = "crypto_error";
    pub const TIMEOUT: &str = "timeout";
}

impl ConstantTrait for QuicExceptionCode {
    fn kind(&self) -> &'static str {
        "QuicExceptionCode"
    }
}

impl QuicConstantTrait for QuicExceptionCode {
    fn quic_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for QuicExceptionCode {
    fn exception_kind(&self) -> &'static str {
        "quic"
    }
}

impl QuicExceptionConstantTrait for QuicExceptionCode {
    fn quic_exception_kind(&self) -> &'static str {
        "code"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_quic_codes() {
        assert_eq!(QuicExceptionCode::CONNECTION_REFUSED, "connection_refused");
        assert_eq!(QuicExceptionCode::PROTOCOL_VIOLATION, "protocol_violation");
        assert_eq!(QuicExceptionCode::HANDSHAKE_FAILED, "handshake_failed");
    }
}
