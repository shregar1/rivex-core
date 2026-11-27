//! gRPC-Web protocol abstraction.

use super::super::ProtocolTrait;

/// Trait for gRPC-Web server / handler components.
pub trait GRPCProtocolTrait: ProtocolTrait {
    /// Identifies the gRPC-Web variant (`unary`, `server_streaming`,
    /// `bidi_streaming`).
    fn grpc_kind(&self) -> &'static str;
}
