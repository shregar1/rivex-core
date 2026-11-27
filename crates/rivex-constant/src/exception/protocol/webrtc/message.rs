use crate::abstraction::ConstantTrait;
use crate::exception::abstraction::ExceptionConstantTrait;
use crate::protocol::webrtc::abstraction::WebRTCConstantTrait;

use super::abstraction::WebRTCExceptionConstantTrait;

pub struct WebRTCExceptionMessage;

impl WebRTCExceptionMessage {
    pub const ICE_CONNECTION_FAILED: &str = "The ICE connection failed.";
    pub const DTLS_HANDSHAKE_FAILED: &str = "The DTLS handshake failed.";
    pub const SDP_INVALID: &str = "The SDP description is invalid.";
    pub const STUN_ERROR: &str = "A STUN request failed.";
    pub const TURN_FAILURE: &str = "The TURN relay failed.";
    pub const MEDIA_NEGOTIATION_FAILED: &str = "Media negotiation failed.";
    pub const CODEC_UNSUPPORTED: &str = "The codec is not supported.";
    pub const DATA_CHANNEL_FAILED: &str = "The data channel failed.";
}

impl ConstantTrait for WebRTCExceptionMessage {
    fn kind(&self) -> &'static str {
        "WebRTCExceptionMessage"
    }
}

impl WebRTCConstantTrait for WebRTCExceptionMessage {
    fn rtc_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for WebRTCExceptionMessage {
    fn exception_kind(&self) -> &'static str {
        "webrtc"
    }
}

impl WebRTCExceptionConstantTrait for WebRTCExceptionMessage {
    fn rtc_exception_kind(&self) -> &'static str {
        "message"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_webrtc_messages() {
        assert!(!WebRTCExceptionMessage::ICE_CONNECTION_FAILED.is_empty());
        assert!(!WebRTCExceptionMessage::TURN_FAILURE.is_empty());
    }
}
