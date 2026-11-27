//! gRPC exception constant trait interfaces and abstractions.

use crate::exception::abstraction::ExceptionConstantTrait;
use crate::protocol::grpc::abstraction::GRPCConstantTrait;

/// Trait for gRPC exception constants.
///
/// Exposes a `grpc_exception_kind` identifying the role of the
/// constant (code, label, description, message, ...).
pub trait GRPCExceptionConstantTrait: ExceptionConstantTrait + GRPCConstantTrait {
    fn grpc_exception_kind(&self) -> &'static str;
}