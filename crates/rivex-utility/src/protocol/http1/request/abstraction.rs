//! http1 request umbrella trait.

use crate::protocol::ProtocolTrait;

/// Umbrella trait for any http1 request component.
pub trait RequestTrait: ProtocolTrait {
    /// Identifies the request component surface.
    fn request_kind(&self) -> &'static str;
}
