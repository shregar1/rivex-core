use super::super::abstraction::GRPCConstantTrait;

/// Trait for gRPC request constants.
pub trait GRPCRequestConstantTrait: GRPCConstantTrait {
    fn request_kind(&self) -> &'static str;
}
