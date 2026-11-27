use crate::abstraction::ConstantTrait;

use super::abstraction::GRPCConstantTrait;

pub struct GRPCMethod;

impl GRPCMethod {
    pub const POST: &str = "POST";
}

impl ConstantTrait for GRPCMethod {
    fn kind(&self) -> &'static str {
        "GRPCMethod"
    }
}

impl GRPCConstantTrait for GRPCMethod {
    fn grpc_kind(&self) -> &'static str {
        "method"
    }
}
