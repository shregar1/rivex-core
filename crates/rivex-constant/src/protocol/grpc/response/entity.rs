use crate::abstraction::ConstantTrait;

use super::super::abstraction::GRPCConstantTrait;
use super::abstraction::GRPCResponseConstantTrait;

pub struct GRPCResponseEntity;

impl GRPCResponseEntity {
    pub const PROTOBUF: &str = "protobuf";
    pub const PROTO: &str = "proto";
    pub const MESSAGE: &str = "message";
    pub const PAYLOAD: &str = "payload";
}

impl ConstantTrait for GRPCResponseEntity {
    fn kind(&self) -> &'static str {
        "GRPCResponseEntity"
    }
}

impl GRPCConstantTrait for GRPCResponseEntity {
    fn grpc_kind(&self) -> &'static str {
        "response"
    }
}

impl GRPCResponseConstantTrait for GRPCResponseEntity {
    fn response_kind(&self) -> &'static str {
        "entity"
    }
}
