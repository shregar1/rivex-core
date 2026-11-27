use crate::abstraction::ConstantTrait;

use super::super::abstraction::GraphQlConstantTrait;
use super::abstraction::GraphQlStatusConstantTrait;

pub struct GraphQlStatusCode;

impl GraphQlStatusCode {
    pub const OK: u16 = 200;
    pub const BAD_REQUEST: u16 = 400;
    pub const UNAUTHORIZED: u16 = 401;
    pub const FORBIDDEN: u16 = 403;
    pub const NOT_FOUND: u16 = 404;
    pub const METHOD_NOT_ALLOWED: u16 = 405;
    pub const NOT_ACCEPTABLE: u16 = 406;
    pub const REQUEST_TIMEOUT: u16 = 408;
    pub const PAYLOAD_TOO_LARGE: u16 = 413;
    pub const UNSUPPORTED_MEDIA_TYPE: u16 = 415;
    pub const TOO_MANY_REQUESTS: u16 = 429;
    pub const INTERNAL_SERVER_ERROR: u16 = 500;
    pub const BAD_GATEWAY: u16 = 502;
    pub const SERVICE_UNAVAILABLE: u16 = 503;
    pub const GATEWAY_TIMEOUT: u16 = 504;
}

impl ConstantTrait for GraphQlStatusCode {
    fn kind(&self) -> &'static str {
        "GraphQlStatusCode"
    }
}

impl GraphQlConstantTrait for GraphQlStatusCode {
    fn gql_kind(&self) -> &'static str {
        "status"
    }
}

impl GraphQlStatusConstantTrait for GraphQlStatusCode {
    fn status_kind(&self) -> &'static str {
        "code"
    }
}
