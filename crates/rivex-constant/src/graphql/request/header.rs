use crate::abstraction::ConstantTrait;

use super::super::abstraction::GraphQlConstantTrait;
use super::abstraction::GraphQlRequestConstantTrait;

pub struct GraphQlRequestHeader;

impl GraphQlRequestHeader {
    pub const CONTENT_TYPE: &str = "content-type";
    pub const ACCEPT: &str = "accept";
    pub const AUTHORIZATION: &str = "authorization";
    pub const APOLLO_REQUIRE_PREFLIGHT: &str = "x-apollo-require-preflight";
}

impl ConstantTrait for GraphQlRequestHeader {
    fn kind(&self) -> &'static str {
        "GraphQlRequestHeader"
    }
}

impl GraphQlConstantTrait for GraphQlRequestHeader {
    fn gql_kind(&self) -> &'static str {
        "request"
    }
}

impl GraphQlRequestConstantTrait for GraphQlRequestHeader {
    fn request_kind(&self) -> &'static str {
        "header"
    }
}
