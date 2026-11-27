use crate::abstraction::ConstantTrait;
use crate::exception::abstraction::ExceptionConstantTrait;
use crate::protocol::grpc::abstraction::GRPCConstantTrait;

use super::abstraction::GRPCExceptionConstantTrait;

pub struct GRPCExceptionCode;

impl GRPCExceptionCode {
    pub const INTERNAL: &str = "internal";
    pub const INVALID_ARGUMENT: &str = "invalid_argument";
    pub const UNAUTHENTICATED: &str = "unauthenticated";
    pub const PERMISSION_DENIED: &str = "permission_denied";
    pub const NOT_FOUND: &str = "not_found";
    pub const ALREADY_EXISTS: &str = "already_exists";
    pub const DEADLINE_EXCEEDED: &str = "deadline_exceeded";
    pub const UNAVAILABLE: &str = "unavailable";
    pub const UNIMPLEMENTED: &str = "unimplemented";
    pub const RESOURCE_EXHAUSTED: &str = "resource_exhausted";
    pub const CANCELLED: &str = "cancelled";
    pub const FAILED_PRECONDITION: &str = "failed_precondition";
    pub const ABORTED: &str = "aborted";
    pub const OUT_OF_RANGE: &str = "out_of_range";
    pub const DATA_LOSS: &str = "data_loss";
    pub const UNKNOWN: &str = "unknown";
}

impl ConstantTrait for GRPCExceptionCode {
    fn kind(&self) -> &'static str {
        "GRPCExceptionCode"
    }
}

impl GRPCConstantTrait for GRPCExceptionCode {
    fn grpc_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for GRPCExceptionCode {
    fn exception_kind(&self) -> &'static str {
        "grpc"
    }
}

impl GRPCExceptionConstantTrait for GRPCExceptionCode {
    fn grpc_exception_kind(&self) -> &'static str {
        "code"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_grpc_codes() {
        assert_eq!(GRPCExceptionCode::INTERNAL, "internal");
        assert_eq!(GRPCExceptionCode::NOT_FOUND, "not_found");
        assert_eq!(GRPCExceptionCode::DEADLINE_EXCEEDED, "deadline_exceeded");
        assert_eq!(GRPCExceptionCode::UNAVAILABLE, "unavailable");
    }
}
