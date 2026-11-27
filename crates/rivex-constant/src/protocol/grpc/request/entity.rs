use crate::abstraction::ConstantTrait;

use super::super::abstraction::GRPCConstantTrait;
use super::abstraction::GRPCRequestConstantTrait;

pub struct GRPCRequestEntity;

impl GRPCRequestEntity {
    pub const PROTOBUF: &str = "protobuf";
    pub const PROTO: &str = "proto";
    pub const MESSAGE: &str = "message";
    pub const PAYLOAD: &str = "payload";
}

impl ConstantTrait for GRPCRequestEntity {
    fn kind(&self) -> &'static str {
        "GRPCRequestEntity"
    }
}

impl GRPCConstantTrait for GRPCRequestEntity {
    fn grpc_kind(&self) -> &'static str {
        "request"
    }
}

impl GRPCRequestConstantTrait for GRPCRequestEntity {
    fn request_kind(&self) -> &'static str {
        "entity"
    }
}
