//! WebRTC-specific constant trait interfaces and abstractions.

use crate::protocol::abstraction::ProtocolConstantTrait;

/// Trait for WebRTC-layer constants.
///
/// Exposes a `rtc_kind` identifying the role of the constant
/// (default, description, method, status, request, response, ...).
pub trait WebRTCConstantTrait: ProtocolConstantTrait {
    fn rtc_kind(&self) -> &'static str;
}
