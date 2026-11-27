use crate::abstraction::ConstantTrait;

use super::super::abstraction::GraphQlConstantTrait;
use super::abstraction::GraphQlStatusConstantTrait;

pub struct GraphQlStatusLabel;

impl GraphQlStatusLabel {
    pub const REASON_OK: &str = "OK";
    pub const REASON_BAD_REQUEST: &str = "Bad Request";
    pub const REASON_UNAUTHORIZED: &str = "Unauthorized";
    pub const REASON_FORBIDDEN: &str = "Forbidden";
    pub const REASON_NOT_FOUND: &str = "Not Found";
    pub const REASON_METHOD_NOT_ALLOWED: &str = "Method Not Allowed";
    pub const REASON_NOT_ACCEPTABLE: &str = "Not Acceptable";
    pub const REASON_REQUEST_TIMEOUT: &str = "Request Timeout";
    pub const REASON_PAYLOAD_TOO_LARGE: &str = "Payload Too Large";
    pub const REASON_UNSUPPORTED_MEDIA_TYPE: &str = "Unsupported Media Type";
    pub const REASON_TOO_MANY_REQUESTS: &str = "Too Many Requests";
    pub const REASON_INTERNAL_SERVER_ERROR: &str = "Internal Server Error";
    pub const REASON_BAD_GATEWAY: &str = "Bad Gateway";
    pub const REASON_SERVICE_UNAVAILABLE: &str = "Service Unavailable";
    pub const REASON_GATEWAY_TIMEOUT: &str = "Gateway Timeout";
}

impl ConstantTrait for GraphQlStatusLabel {
    fn kind(&self) -> &'static str {
        "GraphQlStatusLabel"
    }
}

impl GraphQlConstantTrait for GraphQlStatusLabel {
    fn gql_kind(&self) -> &'static str {
        "status"
    }
}

impl GraphQlStatusConstantTrait for GraphQlStatusLabel {
    fn status_kind(&self) -> &'static str {
        "label"
    }
}
