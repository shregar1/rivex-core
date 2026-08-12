use crate::abstraction::ConstantTrait;

use super::abstraction::GrpcConstantTrait;

pub struct GrpcDefault;

impl GrpcDefault {
    pub const MIN_TIMEOUT_SECS: u64 = 1;
    pub const DEFAULT_TIMEOUT_SECS: u64 = 30;
    pub const MAX_TIMEOUT_SECS: u64 = 3600;

    pub const MIN_MESSAGE_SIZE: usize = 1024;
    pub const DEFAULT_MESSAGE_SIZE: usize = 4 * 1024 * 1024;
    pub const MAX_MESSAGE_SIZE: usize = 1024 * 1024 * 1024;

    pub const MIN_CONNECT_TIMEOUT_SECS: u64 = 1;
    pub const DEFAULT_CONNECT_TIMEOUT_SECS: u64 = 10;
    pub const MAX_CONNECT_TIMEOUT_SECS: u64 = 120;
}

impl ConstantTrait for GrpcDefault {
    fn kind(&self) -> &'static str {
        "GrpcDefault"
    }
}

impl GrpcConstantTrait for GrpcDefault {
    fn grpc_kind(&self) -> &'static str {
        "default"
    }
}
