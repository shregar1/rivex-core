//! socketio response umbrella trait.

use crate::protocol::ProtocolTrait;

/// Umbrella trait for any socketio response component.
pub trait ResponseTrait: ProtocolTrait {
    /// Identifies the response component surface.
    fn response_kind(&self) -> &'static str;
}
