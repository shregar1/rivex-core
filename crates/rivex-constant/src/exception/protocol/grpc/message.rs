use crate::abstraction::ConstantTrait;
use crate::exception::abstraction::ExceptionConstantTrait;
use crate::protocol::grpc::abstraction::GRPCConstantTrait;

use super::abstraction::GRPCExceptionConstantTrait;

pub struct GRPCExceptionMessage;

impl GRPCExceptionMessage {
    pub const INTERNAL: &str = "An internal gRPC error occurred.";
    pub const INVALID_ARGUMENT: &str = "The request contains an invalid argument.";
    pub const UNAUTHENTICATED: &str = "Authentication is required for this operation.";
    pub const PERMISSION_DENIED: &str = "Permission denied for this operation.";
    pub const NOT_FOUND: &str = "The requested resource was not found.";
    pub const ALREADY_EXISTS: &str = "The resource already exists.";
    pub const DEADLINE_EXCEEDED: &str = "The operation exceeded its deadline.";
    pub const UNAVAILABLE: &str = "The service is temporarily unavailable.";
    pub const UNIMPLEMENTED: &str = "The operation is not implemented.";
    pub const RESOURCE_EXHAUSTED: &str = "The operation exhausted a resource limit.";
    pub const CANCELLED: &str = "The operation was cancelled.";
    pub const FAILED_PRECONDITION: &str = "The operation failed a precondition.";
    pub const ABORTED: &str = "The operation was aborted.";
    pub const OUT_OF_RANGE: &str = "The operation is out of range.";
    pub const DATA_LOSS: &str = "Unrecoverable data loss occurred.";
    pub const UNKNOWN: &str = "An unknown error occurred.";
}

impl ConstantTrait for GRPCExceptionMessage {
    fn kind(&self) -> &'static str {
        "GRPCExceptionMessage"
    }
}

impl GRPCConstantTrait for GRPCExceptionMessage {
    fn grpc_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for GRPCExceptionMessage {
    fn exception_kind(&self) -> &'static str {
        "grpc"
    }
}

impl GRPCExceptionConstantTrait for GRPCExceptionMessage {
    fn grpc_exception_kind(&self) -> &'static str {
        "message"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_grpc_messages() {
        assert!(!GRPCExceptionMessage::INTERNAL.is_empty());
        assert!(!GRPCExceptionMessage::UNAVAILABLE.is_empty());
    }
}
