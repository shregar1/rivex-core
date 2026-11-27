use super::super::abstraction::GRPCConstantTrait;

/// Trait for gRPC status constants.
pub trait GRPCStatusConstantTrait: GRPCConstantTrait {
    fn status_kind(&self) -> &'static str;
}
