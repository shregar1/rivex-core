use crate::abstraction::ConstantTrait;

use super::super::abstraction::GraphQlConstantTrait;
use super::abstraction::GraphQlResponseConstantTrait;

pub struct GraphQlResponseHeader;

impl GraphQlResponseHeader {
    pub const CONTENT_TYPE: &str = "content-type";
    pub const CACHE_CONTROL: &str = "cache-control";
}

impl ConstantTrait for GraphQlResponseHeader {
    fn kind(&self) -> &'static str {
        "GraphQlResponseHeader"
    }
}

impl GraphQlConstantTrait for GraphQlResponseHeader {
    fn gql_kind(&self) -> &'static str {
        "response"
    }
}

impl GraphQlResponseConstantTrait for GraphQlResponseHeader {
    fn response_kind(&self) -> &'static str {
        "header"
    }
}
