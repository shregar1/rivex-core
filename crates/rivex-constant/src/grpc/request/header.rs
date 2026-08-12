use crate::abstraction::ConstantTrait;

use super::super::abstraction::GrpcConstantTrait;
use super::abstraction::GrpcRequestConstantTrait;

pub struct GrpcRequestHeader;

impl GrpcRequestHeader {
    pub const CONTENT_TYPE: &str = "content-type";
    pub const TE: &str = "te";
    pub const GRPC_ENCODING: &str = "grpc-encoding";
    pub const GRPC_ACCEPT_ENCODING: &str = "grpc-accept-encoding";
    pub const GRPC_TIMEOUT: &str = "grpc-timeout";
    pub const USER_AGENT: &str = "user-agent";
    pub const AUTHORITY: &str = ":authority";
}

impl ConstantTrait for GrpcRequestHeader {
    fn kind(&self) -> &'static str {
        "GrpcRequestHeader"
    }
}

impl GrpcConstantTrait for GrpcRequestHeader {
    fn grpc_kind(&self) -> &'static str {
        "request"
    }
}

impl GrpcRequestConstantTrait for GrpcRequestHeader {
    fn request_kind(&self) -> &'static str {
        "header"
    }
}
