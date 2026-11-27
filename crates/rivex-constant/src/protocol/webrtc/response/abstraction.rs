use super::super::abstraction::WebRTCConstantTrait;

/// Trait for WebRTC-signaling response constants.
pub trait WebRTCResponseConstantTrait: WebRTCConstantTrait {
    fn response_kind(&self) -> &'static str;
}
