use crate::abstraction::ConstantTrait;

use super::super::abstraction::GRPCConstantTrait;
use super::abstraction::GRPCStatusConstantTrait;

pub struct GRPCStatusLabel;

impl GRPCStatusLabel {
    pub const REASON_OK: &str = "OK";
    pub const REASON_CANCELLED: &str = "Cancelled";
    pub const REASON_UNKNOWN: &str = "Unknown";
    pub const REASON_INVALID_ARGUMENT: &str = "Invalid argument";
    pub const REASON_DEADLINE_EXCEEDED: &str = "Deadline exceeded";
    pub const REASON_NOT_FOUND: &str = "Not found";
    pub const REASON_ALREADY_EXISTS: &str = "Already exists";
    pub const REASON_PERMISSION_DENIED: &str = "Permission denied";
    pub const REASON_RESOURCE_EXHAUSTED: &str = "Resource exhausted";
    pub const REASON_FAILED_PRECONDITION: &str = "Failed precondition";
    pub const REASON_ABORTED: &str = "Aborted";
    pub const REASON_OUT_OF_RANGE: &str = "Out of range";
    pub const REASON_UNIMPLEMENTED: &str = "Unimplemented";
    pub const REASON_INTERNAL: &str = "Internal";
    pub const REASON_UNAVAILABLE: &str = "Unavailable";
    pub const REASON_DATA_LOSS: &str = "Data loss";
    pub const REASON_UNAUTHENTICATED: &str = "Unauthenticated";
}

impl ConstantTrait for GRPCStatusLabel {
    fn kind(&self) -> &'static str {
        "GRPCStatusLabel"
    }
}

impl GRPCConstantTrait for GRPCStatusLabel {
    fn grpc_kind(&self) -> &'static str {
        "status"
    }
}

impl GRPCStatusConstantTrait for GRPCStatusLabel {
    fn status_kind(&self) -> &'static str {
        "label"
    }
}
