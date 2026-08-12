use crate::abstraction::ConstantTrait;

use super::super::abstraction::GrpcConstantTrait;
use super::abstraction::GrpcResponseConstantTrait;

pub struct GrpcResponseEntity;

impl GrpcResponseEntity {
    pub const PROTOBUF: &str = "protobuf";
    pub const PROTO: &str = "proto";
    pub const MESSAGE: &str = "message";
    pub const PAYLOAD: &str = "payload";
}

impl ConstantTrait for GrpcResponseEntity {
    fn kind(&self) -> &'static str {
        "GrpcResponseEntity"
    }
}

impl GrpcConstantTrait for GrpcResponseEntity {
    fn grpc_kind(&self) -> &'static str {
        "response"
    }
}

impl GrpcResponseConstantTrait for GrpcResponseEntity {
    fn response_kind(&self) -> &'static str {
        "entity"
    }
}
