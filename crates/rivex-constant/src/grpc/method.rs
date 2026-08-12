use crate::abstraction::ConstantTrait;

use super::abstraction::GrpcConstantTrait;

pub struct GrpcMethod;

impl GrpcMethod {
    pub const POST: &str = "POST";
}

impl ConstantTrait for GrpcMethod {
    fn kind(&self) -> &'static str {
        "GrpcMethod"
    }
}

impl GrpcConstantTrait for GrpcMethod {
    fn grpc_kind(&self) -> &'static str {
        "method"
    }
}
