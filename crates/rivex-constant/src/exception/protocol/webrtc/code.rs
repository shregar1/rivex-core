use crate::abstraction::ConstantTrait;
use crate::exception::abstraction::ExceptionConstantTrait;
use crate::protocol::webrtc::abstraction::WebRTCConstantTrait;

use super::abstraction::WebRTCExceptionConstantTrait;

pub struct WebRTCExceptionCode;

impl WebRTCExceptionCode {
    pub const ICE_CONNECTION_FAILED: &str = "ice_connection_failed";
    pub const DTLS_HANDSHAKE_FAILED: &str = "dtls_handshake_failed";
    pub const SDP_INVALID: &str = "sdp_invalid";
    pub const STUN_ERROR: &str = "stun_error";
    pub const TURN_FAILURE: &str = "turn_failure";
    pub const MEDIA_NEGOTIATION_FAILED: &str = "media_negotiation_failed";
    pub const CODEC_UNSUPPORTED: &str = "codec_unsupported";
    pub const DATA_CHANNEL_FAILED: &str = "data_channel_failed";
}

impl ConstantTrait for WebRTCExceptionCode {
    fn kind(&self) -> &'static str {
        "WebRTCExceptionCode"
    }
}

impl WebRTCConstantTrait for WebRTCExceptionCode {
    fn rtc_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for WebRTCExceptionCode {
    fn exception_kind(&self) -> &'static str {
        "webrtc"
    }
}

impl WebRTCExceptionConstantTrait for WebRTCExceptionCode {
    fn rtc_exception_kind(&self) -> &'static str {
        "code"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_webrtc_codes() {
        assert_eq!(
            WebRTCExceptionCode::ICE_CONNECTION_FAILED,
            "ice_connection_failed"
        );
        assert_eq!(
            WebRTCExceptionCode::DTLS_HANDSHAKE_FAILED,
            "dtls_handshake_failed"
        );
        assert_eq!(WebRTCExceptionCode::SDP_INVALID, "sdp_invalid");
    }
}
