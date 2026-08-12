use super::super::abstraction::GrpcConstantTrait;

/// Trait for gRPC request constants.
pub trait GrpcRequestConstantTrait: GrpcConstantTrait {
    fn request_kind(&self) -> &'static str;
}
