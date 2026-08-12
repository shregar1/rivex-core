//! gRPC-specific constant trait interfaces and abstractions.

use crate::abstraction::ConstantTrait;

/// Trait for gRPC-layer constants.
///
/// Exposes a `grpc_kind` identifying the role of the constant
/// (default, description, method, status, request, response, ...).
pub trait GrpcConstantTrait: ConstantTrait {
    fn grpc_kind(&self) -> &'static str;
}
