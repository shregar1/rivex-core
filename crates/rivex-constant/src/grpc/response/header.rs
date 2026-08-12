use crate::abstraction::ConstantTrait;

use super::super::abstraction::GrpcConstantTrait;
use super::abstraction::GrpcResponseConstantTrait;

pub struct GrpcResponseHeader;

impl GrpcResponseHeader {
    pub const CONTENT_TYPE: &str = "content-type";
    pub const GRPC_ENCODING: &str = "grpc-encoding";
    pub const GRPC_ACCEPT_ENCODING: &str = "grpc-accept-encoding";
    pub const GRPC_STATUS: &str = "grpc-status";
    pub const GRPC_MESSAGE: &str = "grpc-message";
}

impl ConstantTrait for GrpcResponseHeader {
    fn kind(&self) -> &'static str {
        "GrpcResponseHeader"
    }
}

impl GrpcConstantTrait for GrpcResponseHeader {
    fn grpc_kind(&self) -> &'static str {
        "response"
    }
}

impl GrpcResponseConstantTrait for GrpcResponseHeader {
    fn response_kind(&self) -> &'static str {
        "header"
    }
}
