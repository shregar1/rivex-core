//! webtransport response umbrella trait.

use crate::protocol::ProtocolTrait;

/// Umbrella trait for any webtransport response component.
pub trait ResponseTrait: ProtocolTrait {
    /// Identifies the response component surface.
    fn response_kind(&self) -> &'static str;
}
