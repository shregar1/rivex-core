use super::super::abstraction::WebRTCConstantTrait;

/// Trait for WebRTC-signaling request constants.
pub trait WebRTCRequestConstantTrait: WebRTCConstantTrait {
    fn request_kind(&self) -> &'static str;
}
