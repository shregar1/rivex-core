//! WebRTC protocol abstraction.

use super::super::ProtocolTrait;

/// Trait for WebRTC signalling / peer-connection components.
pub trait WebRTCProtocolTrait: ProtocolTrait {
    /// Identifies the WebRTC variant (`signaling`, `peer`,
    /// `datachannel`, `media`).
    fn webrtc_kind(&self) -> &'static str;
}
