//! Server-Sent Events (SSE) protocol abstraction.

use super::super::ProtocolTrait;

/// Trait for Server-Sent Events server / stream components.
pub trait SSEProtocolTrait: ProtocolTrait {
    /// Identifies the SSE variant (`server`, `stream`,
    /// `event_source`, `retry`).
    fn sse_kind(&self) -> &'static str;
}
