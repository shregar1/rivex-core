use crate::abstraction::ConstantTrait;

use super::super::abstraction::GRPCConstantTrait;
use super::abstraction::GRPCStatusConstantTrait;

pub struct GRPCStatusDescription;

impl GRPCStatusDescription {
    pub const OK: &str = "Not an error; returned on success.";
    pub const CANCELLED: &str = "The operation was cancelled, typically by the caller.";
    pub const UNKNOWN: &str = "Unknown error — for example, an error from a different version of the API.";
    pub const INVALID_ARGUMENT: &str = "The client specified an invalid argument.";
    pub const DEADLINE_EXCEEDED: &str = "The deadline expired before the operation could complete.";
    pub const NOT_FOUND: &str = "Some requested entity (e.g. a file or directory) was not found.";
    pub const ALREADY_EXISTS: &str = "The entity a client attempted to create already exists.";
    pub const PERMISSION_DENIED: &str = "The caller does not have permission to execute the specified operation.";
    pub const RESOURCE_EXHAUSTED: &str = "A resource has been exhausted (quota, disk space, etc.).";
    pub const FAILED_PRECONDITION: &str = "The system is not in a state required for the operation's execution.";
    pub const ABORTED: &str = "The operation was aborted, typically due to a concurrency conflict.";
    pub const OUT_OF_RANGE: &str = "An attempted operation past the valid range (e.g. seeking past end-of-file).";
    pub const UNIMPLEMENTED: &str = "The operation is not implemented or is not supported in this service.";
    pub const INTERNAL: &str = "Internal server errors — reserved for serious invariants broken.";
    pub const UNAVAILABLE: &str = "The service is currently unavailable; most likely a transient condition.";
    pub const DATA_LOSS: &str = "Unrecoverable data loss or corruption.";
    pub const UNAUTHENTICATED: &str = "The request does not have valid authentication credentials for the operation.";
}

impl ConstantTrait for GRPCStatusDescription {
    fn kind(&self) -> &'static str {
        "GRPCStatusDescription"
    }
}

impl GRPCConstantTrait for GRPCStatusDescription {
    fn grpc_kind(&self) -> &'static str {
        "status"
    }
}

impl GRPCStatusConstantTrait for GRPCStatusDescription {
    fn status_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_descriptions_non_empty() {
        assert!(!GRPCStatusDescription::OK.is_empty());
        assert!(!GRPCStatusDescription::DEADLINE_EXCEEDED.is_empty());
        assert!(!GRPCStatusDescription::UNAUTHENTICATED.is_empty());
    }
}
