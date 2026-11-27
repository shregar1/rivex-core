use crate::abstraction::ConstantTrait;

use super::super::abstraction::GRPCConstantTrait;
use super::abstraction::GRPCResponseConstantTrait;

pub struct GRPCResponseHeader;

impl GRPCResponseHeader {
    pub const CONTENT_TYPE: &str = "content-type";
    pub const GRPC_ENCODING: &str = "grpc-encoding";
    pub const GRPC_ACCEPT_ENCODING: &str = "grpc-accept-encoding";
    pub const GRPC_STATUS: &str = "grpc-status";
    pub const GRPC_MESSAGE: &str = "grpc-message";
}

impl ConstantTrait for GRPCResponseHeader {
    fn kind(&self) -> &'static str {
        "GRPCResponseHeader"
    }
}

impl GRPCConstantTrait for GRPCResponseHeader {
    fn grpc_kind(&self) -> &'static str {
        "response"
    }
}

impl GRPCResponseConstantTrait for GRPCResponseHeader {
    fn response_kind(&self) -> &'static str {
        "header"
    }
}
