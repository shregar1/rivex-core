use crate::abstraction::ConstantTrait;
use crate::exception::abstraction::ExceptionConstantTrait;
use crate::protocol::webrtc::abstraction::WebRTCConstantTrait;

use super::abstraction::WebRTCExceptionConstantTrait;

pub struct WebRTCExceptionDescription;

impl WebRTCExceptionDescription {
    pub const ICE_CONNECTION_FAILED: &str =
        "Interactive Connectivity Establishment failed; no usable candidate pair was found.";
    pub const DTLS_HANDSHAKE_FAILED: &str =
        "The DTLS handshake protecting the media transport failed to complete.";
    pub const SDP_INVALID: &str =
        "The Session Description Protocol payload was malformed or unsupported.";
    pub const STUN_ERROR: &str =
        "A Session Traversal Utilities for NAT request failed or returned an error response.";
    pub const TURN_FAILURE: &str =
        "The Traversal Using Relays around NAT server could not relay the media.";
    pub const MEDIA_NEGOTIATION_FAILED: &str =
        "The peers could not agree on a common media configuration (codecs, directions).";
    pub const CODEC_UNSUPPORTED: &str =
        "The negotiated codec is not supported by the local implementation.";
    pub const DATA_CHANNEL_FAILED: &str =
        "The WebRTC data channel could not be established or failed during use.";
}

impl ConstantTrait for WebRTCExceptionDescription {
    fn kind(&self) -> &'static str {
        "WebRTCExceptionDescription"
    }
}

impl WebRTCConstantTrait for WebRTCExceptionDescription {
    fn rtc_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for WebRTCExceptionDescription {
    fn exception_kind(&self) -> &'static str {
        "webrtc"
    }
}

impl WebRTCExceptionConstantTrait for WebRTCExceptionDescription {
    fn rtc_exception_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_webrtc_descriptions() {
        assert!(!WebRTCExceptionDescription::ICE_CONNECTION_FAILED.is_empty());
        assert!(!WebRTCExceptionDescription::SDP_INVALID.is_empty());
    }
}
