//! websocket request umbrella trait.

use crate::protocol::ProtocolTrait;

/// Umbrella trait for any websocket request component.
pub trait RequestTrait: ProtocolTrait {
    /// Identifies the request component surface.
    fn request_kind(&self) -> &'static str;
}
