//! gRPC-specific constant trait interfaces and abstractions.

use crate::protocol::abstraction::ProtocolConstantTrait;

/// Trait for gRPC-layer constants.
///
/// Exposes a `grpc_kind` identifying the role of the constant
/// (default, description, method, status, request, response, ...).
pub trait GRPCConstantTrait: ProtocolConstantTrait {
    fn grpc_kind(&self) -> &'static str;
}
