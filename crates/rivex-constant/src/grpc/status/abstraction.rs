use super::super::abstraction::GrpcConstantTrait;

/// Trait for gRPC status constants.
pub trait GrpcStatusConstantTrait: GrpcConstantTrait {
    fn status_kind(&self) -> &'static str;
}
