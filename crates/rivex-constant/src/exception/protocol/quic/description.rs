use crate::abstraction::ConstantTrait;
use crate::exception::abstraction::ExceptionConstantTrait;
use crate::protocol::quic::abstraction::QuicConstantTrait;

use super::abstraction::QuicExceptionConstantTrait;

pub struct QuicExceptionDescription;

impl QuicExceptionDescription {
    pub const INTERNAL_ERROR: &str =
        "The QUIC stack encountered an internal error it could not recover from.";
    pub const CONNECTION_REFUSED: &str =
        "The peer refused the connection, typically due to policy or overload.";
    pub const CONNECTION_CLOSED: &str =
        "The connection was closed by the peer with a normal close frame.";
    pub const CONNECTION_RESET: &str =
        "The connection was reset unexpectedly, without a normal close sequence.";
    pub const HANDSHAKE_FAILED: &str =
        "The TLS handshake over QUIC failed before the connection was established.";
    pub const TRANSPORT_PARAMETER_ERROR: &str =
        "A transport parameter supplied by the peer was invalid or unacceptable.";
    pub const PROTOCOL_VIOLATION: &str =
        "The peer violated the QUIC transport protocol, causing the connection to fail.";
    pub const FLOW_CONTROL_ERROR: &str =
        "The peer exceeded the advertised flow-control limits of a stream or connection.";
    pub const STREAM_LIMIT_ERROR: &str =
        "The peer exceeded the maximum number of concurrently open streams.";
    pub const CONNECTION_ID_LIMIT: &str =
        "The peer exceeded the limit of active connection IDs.";
    pub const CRYPTO_ERROR: &str =
        "A cryptographic operation or TLS error occurred during the connection.";
    pub const TIMEOUT: &str =
        "The connection or stream failed to receive expected data within the timeout.";
}

impl ConstantTrait for QuicExceptionDescription {
    fn kind(&self) -> &'static str {
        "QuicExceptionDescription"
    }
}

impl QuicConstantTrait for QuicExceptionDescription {
    fn quic_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for QuicExceptionDescription {
    fn exception_kind(&self) -> &'static str {
        "quic"
    }
}

impl QuicExceptionConstantTrait for QuicExceptionDescription {
    fn quic_exception_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_quic_descriptions() {
        assert!(!QuicExceptionDescription::HANDSHAKE_FAILED.is_empty());
        assert!(!QuicExceptionDescription::FLOW_CONTROL_ERROR.is_empty());
    }
}
