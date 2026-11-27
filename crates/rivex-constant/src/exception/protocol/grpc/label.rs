use crate::abstraction::ConstantTrait;
use crate::exception::abstraction::ExceptionConstantTrait;
use crate::protocol::grpc::abstraction::GRPCConstantTrait;

use super::abstraction::GRPCExceptionConstantTrait;

pub struct GRPCExceptionLabel;

impl GRPCExceptionLabel {
    pub const INTERNAL: &str = "Internal";
    pub const INVALID_ARGUMENT: &str = "Invalid Argument";
    pub const UNAUTHENTICATED: &str = "Unauthenticated";
    pub const PERMISSION_DENIED: &str = "Permission Denied";
    pub const NOT_FOUND: &str = "Not Found";
    pub const ALREADY_EXISTS: &str = "Already Exists";
    pub const DEADLINE_EXCEEDED: &str = "Deadline Exceeded";
    pub const UNAVAILABLE: &str = "Unavailable";
    pub const UNIMPLEMENTED: &str = "Unimplemented";
    pub const RESOURCE_EXHAUSTED: &str = "Resource Exhausted";
    pub const CANCELLED: &str = "Cancelled";
    pub const FAILED_PRECONDITION: &str = "Failed Precondition";
    pub const ABORTED: &str = "Aborted";
    pub const OUT_OF_RANGE: &str = "Out of Range";
    pub const DATA_LOSS: &str = "Data Loss";
    pub const UNKNOWN: &str = "Unknown";
}

impl ConstantTrait for GRPCExceptionLabel {
    fn kind(&self) -> &'static str {
        "GRPCExceptionLabel"
    }
}

impl GRPCConstantTrait for GRPCExceptionLabel {
    fn grpc_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for GRPCExceptionLabel {
    fn exception_kind(&self) -> &'static str {
        "grpc"
    }
}

impl GRPCExceptionConstantTrait for GRPCExceptionLabel {
    fn grpc_exception_kind(&self) -> &'static str {
        "label"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_grpc_labels() {
        assert_eq!(GRPCExceptionLabel::INTERNAL, "Internal");
        assert_eq!(GRPCExceptionLabel::NOT_FOUND, "Not Found");
        assert_eq!(GRPCExceptionLabel::DEADLINE_EXCEEDED, "Deadline Exceeded");
    }
}
