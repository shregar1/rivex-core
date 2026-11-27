use crate::abstraction::ConstantTrait;
use crate::exception::abstraction::ExceptionConstantTrait;
use crate::protocol::grpc::abstraction::GRPCConstantTrait;

use super::abstraction::GRPCExceptionConstantTrait;

pub struct GRPCExceptionDescription;

impl GRPCExceptionDescription {
    pub const INTERNAL: &str =
        "The server encountered an unexpected condition that prevented it from fulfilling the request.";
    pub const INVALID_ARGUMENT: &str =
        "The client specified an invalid argument or payload for the request.";
    pub const UNAUTHENTICATED: &str =
        "The request lacks valid authentication credentials for the operation.";
    pub const PERMISSION_DENIED: &str =
        "The caller does not have permission to execute the specified operation.";
    pub const NOT_FOUND: &str =
        "The requested resource or operation was not found on the server.";
    pub const ALREADY_EXISTS: &str =
        "The entity that the client attempted to create already exists.";
    pub const DEADLINE_EXCEEDED: &str =
        "The operation did not complete before the deadline configured by the client.";
    pub const UNAVAILABLE: &str =
        "The service is currently unavailable; the request is likely safe to retry.";
    pub const UNIMPLEMENTED: &str =
        "The server does not support the method or operation requested by the client.";
    pub const RESOURCE_EXHAUSTED: &str =
        "A resource (quota, rate limit, memory) has been exhausted on the server.";
    pub const CANCELLED: &str =
        "The operation was cancelled, typically by the caller, before completion.";
    pub const FAILED_PRECONDITION: &str =
        "The system is not in a state required for the operation to execute.";
    pub const ABORTED: &str =
        "The operation was aborted due to a concurrency conflict, such as a failed optimistic lock.";
    pub const OUT_OF_RANGE: &str =
        "The operation attempted to access an index or value outside the valid range.";
    pub const DATA_LOSS: &str =
        "Unrecoverable data loss or corruption occurred while processing the request.";
    pub const UNKNOWN: &str =
        "An unknown error occurred; the error is not one of the standard gRPC status codes.";
}

impl ConstantTrait for GRPCExceptionDescription {
    fn kind(&self) -> &'static str {
        "GRPCExceptionDescription"
    }
}

impl GRPCConstantTrait for GRPCExceptionDescription {
    fn grpc_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for GRPCExceptionDescription {
    fn exception_kind(&self) -> &'static str {
        "grpc"
    }
}

impl GRPCExceptionConstantTrait for GRPCExceptionDescription {
    fn grpc_exception_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_grpc_descriptions() {
        assert!(!GRPCExceptionDescription::INTERNAL.is_empty());
        assert!(!GRPCExceptionDescription::DEADLINE_EXCEEDED.is_empty());
        assert!(!GRPCExceptionDescription::DATA_LOSS.is_empty());
    }
}
