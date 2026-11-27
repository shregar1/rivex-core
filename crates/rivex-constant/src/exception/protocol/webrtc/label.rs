use crate::abstraction::ConstantTrait;
use crate::exception::abstraction::ExceptionConstantTrait;
use crate::protocol::webrtc::abstraction::WebRTCConstantTrait;

use super::abstraction::WebRTCExceptionConstantTrait;

pub struct WebRTCExceptionLabel;

impl WebRTCExceptionLabel {
    pub const ICE_CONNECTION_FAILED: &str = "ICE Connection Failed";
    pub const DTLS_HANDSHAKE_FAILED: &str = "DTLS Handshake Failed";
    pub const SDP_INVALID: &str = "Invalid SDP";
    pub const STUN_ERROR: &str = "STUN Error";
    pub const TURN_FAILURE: &str = "TURN Failure";
    pub const MEDIA_NEGOTIATION_FAILED: &str = "Media Negotiation Failed";
    pub const CODEC_UNSUPPORTED: &str = "Codec Unsupported";
    pub const DATA_CHANNEL_FAILED: &str = "Data Channel Failed";
}

impl ConstantTrait for WebRTCExceptionLabel {
    fn kind(&self) -> &'static str {
        "WebRTCExceptionLabel"
    }
}

impl WebRTCConstantTrait for WebRTCExceptionLabel {
    fn rtc_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for WebRTCExceptionLabel {
    fn exception_kind(&self) -> &'static str {
        "webrtc"
    }
}

impl WebRTCExceptionConstantTrait for WebRTCExceptionLabel {
    fn rtc_exception_kind(&self) -> &'static str {
        "label"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_webrtc_labels() {
        assert_eq!(
            WebRTCExceptionLabel::ICE_CONNECTION_FAILED,
            "ICE Connection Failed"
        );
        assert_eq!(
            WebRTCExceptionLabel::DTLS_HANDSHAKE_FAILED,
            "DTLS Handshake Failed"
        );
    }
}
