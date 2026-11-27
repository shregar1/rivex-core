//! WebRTC exception constant trait interfaces and abstractions.

use crate::exception::abstraction::ExceptionConstantTrait;
use crate::protocol::webrtc::abstraction::WebRTCConstantTrait;

/// Trait for WebRTC exception constants.
///
/// Exposes an `rtc_exception_kind` identifying the role of the
/// constant (code, label, description, message, ...).
pub trait WebRTCExceptionConstantTrait: ExceptionConstantTrait + WebRTCConstantTrait {
    fn rtc_exception_kind(&self) -> &'static str;
}