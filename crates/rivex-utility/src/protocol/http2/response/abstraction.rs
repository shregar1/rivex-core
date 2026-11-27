//! http2 response umbrella trait.

use crate::protocol::ProtocolTrait;

/// Umbrella trait for any http2 response component.
pub trait ResponseTrait: ProtocolTrait {
    /// Identifies the response component surface.
    fn response_kind(&self) -> &'static str;
}
