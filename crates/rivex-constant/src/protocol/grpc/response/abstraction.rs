use super::super::abstraction::GRPCConstantTrait;

/// Trait for gRPC response constants.
pub trait GRPCResponseConstantTrait: GRPCConstantTrait {
    fn response_kind(&self) -> &'static str;
}
