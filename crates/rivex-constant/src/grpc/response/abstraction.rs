use super::super::abstraction::GrpcConstantTrait;

/// Trait for gRPC response constants.
pub trait GrpcResponseConstantTrait: GrpcConstantTrait {
    fn response_kind(&self) -> &'static str;
}
