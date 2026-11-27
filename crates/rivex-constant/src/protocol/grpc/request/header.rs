use crate::abstraction::ConstantTrait;

use super::super::abstraction::GRPCConstantTrait;
use super::abstraction::GRPCRequestConstantTrait;

pub struct GRPCRequestHeader;

impl GRPCRequestHeader {
    pub const CONTENT_TYPE: &str = "content-type";
    pub const TE: &str = "te";
    pub const GRPC_ENCODING: &str = "grpc-encoding";
    pub const GRPC_ACCEPT_ENCODING: &str = "grpc-accept-encoding";
    pub const GRPC_TIMEOUT: &str = "grpc-timeout";
    pub const USER_AGENT: &str = "user-agent";
    pub const AUTHORITY: &str = ":authority";
}

impl ConstantTrait for GRPCRequestHeader {
    fn kind(&self) -> &'static str {
        "GRPCRequestHeader"
    }
}

impl GRPCConstantTrait for GRPCRequestHeader {
    fn grpc_kind(&self) -> &'static str {
        "request"
    }
}

impl GRPCRequestConstantTrait for GRPCRequestHeader {
    fn request_kind(&self) -> &'static str {
        "header"
    }
}
