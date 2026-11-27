use super::super::abstraction::WebRTCConstantTrait;

/// Trait for WebRTC-handshake status constants.
pub trait WebRTCStatusConstantTrait: WebRTCConstantTrait {
    fn status_kind(&self) -> &'static str;
}
