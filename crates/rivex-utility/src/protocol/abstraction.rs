//! Cross-protocol abstraction.

/// Trait for any protocol implementation (server, client,
/// bridge, or signalling component).
///
/// The marker `protocol_kind()` lets callers classify protocol
/// values uniformly (e.g. for logging, metrics, or registration
/// with a multi-protocol server). Concrete protocol-specific
/// traits (e.g. [`crate::protocol::graphql::GraphQLProtocolTrait`])
/// extend this one.
pub trait ProtocolTrait: Send + Sync {
    /// Identifies the protocol (`graphql`, `grpc`, `mqtt`,
    /// `socketio`, `webrtc`, `webtransport`).
    fn protocol_kind(&self) -> &'static str;
}
