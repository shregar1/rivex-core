use crate::abstraction::ConstantTrait;

use super::super::abstraction::GrpcConstantTrait;
use super::abstraction::GrpcRequestConstantTrait;

pub struct GrpcRequestEntity;

impl GrpcRequestEntity {
    pub const PROTOBUF: &str = "protobuf";
    pub const PROTO: &str = "proto";
    pub const MESSAGE: &str = "message";
    pub const PAYLOAD: &str = "payload";
}

impl ConstantTrait for GrpcRequestEntity {
    fn kind(&self) -> &'static str {
        "GrpcRequestEntity"
    }
}

impl GrpcConstantTrait for GrpcRequestEntity {
    fn grpc_kind(&self) -> &'static str {
        "request"
    }
}

impl GrpcRequestConstantTrait for GrpcRequestEntity {
    fn request_kind(&self) -> &'static str {
        "entity"
    }
}
