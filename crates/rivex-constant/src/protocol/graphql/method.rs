use crate::abstraction::ConstantTrait;

use super::abstraction::GraphQlConstantTrait;

pub struct GraphQlMethod;

impl GraphQlMethod {
    pub const POST: &str = "POST";
    pub const GET: &str = "GET";
}

impl ConstantTrait for GraphQlMethod {
    fn kind(&self) -> &'static str {
        "GraphQlMethod"
    }
}

impl GraphQlConstantTrait for GraphQlMethod {
    fn gql_kind(&self) -> &'static str {
        "method"
    }
}
