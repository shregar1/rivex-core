use crate::abstraction::ConstantTrait;

use super::super::abstraction::WebRTCConstantTrait;
use super::abstraction::WebRTCStatusConstantTrait;

pub struct WebRTCStatusDescription;

impl WebRTCStatusDescription {
    pub const SWITCHING_PROTOCOLS: &str =
        "WebSocket subprotocol upgrade succeeded — WebRTC signaling can proceed.";
    pub const OK: &str = "Signaling exchange completed successfully.";
    pub const BAD_REQUEST: &str = "The SDP offer or answer was malformed or missing required fields.";
    pub const UNAUTHORIZED: &str = "Signaling endpoint requires authentication credentials.";
    pub const FORBIDDEN: &str = "The authenticated client is not allowed to initiate a WebRTC session.";
    pub const NOT_FOUND: &str = "The signaling room or session identifier was not found.";
    pub const METHOD_NOT_ALLOWED: &str =
        "An HTTP method other than POST or OPTIONS was used for the signaling exchange.";
    pub const UNSUPPORTED_MEDIA_TYPE: &str =
        "The signaling body did not use application/sdp or application/json as required.";
    pub const INTERNAL_SERVER_ERROR: &str = "Server failed to allocate signaling resources or process the offer.";
    pub const SERVICE_UNAVAILABLE: &str = "TURN/STUN relay server is unreachable or rate-limited.";
}

impl ConstantTrait for WebRTCStatusDescription {
    fn kind(&self) -> &'static str {
        "WebRTCStatusDescription"
    }
}

impl WebRTCConstantTrait for WebRTCStatusDescription {
    fn rtc_kind(&self) -> &'static str {
        "status"
    }
}

impl WebRTCStatusConstantTrait for WebRTCStatusDescription {
    fn status_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_descriptions_non_empty() {
        assert!(!WebRTCStatusDescription::SWITCHING_PROTOCOLS.is_empty());
        assert!(!WebRTCStatusDescription::BAD_REQUEST.is_empty());
        assert!(!WebRTCStatusDescription::SERVICE_UNAVAILABLE.is_empty());
    }
}
