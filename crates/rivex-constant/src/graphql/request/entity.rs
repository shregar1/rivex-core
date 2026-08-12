use crate::abstraction::ConstantTrait;

use super::super::abstraction::GraphQlConstantTrait;
use super::abstraction::GraphQlRequestConstantTrait;

pub struct GraphQlRequestEntity;

impl GraphQlRequestEntity {
    pub const QUERY: &str = "query";
    pub const MUTATION: &str = "mutation";
    pub const SUBSCRIPTION: &str = "subscription";
    pub const VARIABLES: &str = "variables";
    pub const OPERATION_NAME: &str = "operationName";
    pub const EXTENSIONS: &str = "extensions";
}

impl ConstantTrait for GraphQlRequestEntity {
    fn kind(&self) -> &'static str {
        "GraphQlRequestEntity"
    }
}

impl GraphQlConstantTrait for GraphQlRequestEntity {
    fn gql_kind(&self) -> &'static str {
        "request"
    }
}

impl GraphQlRequestConstantTrait for GraphQlRequestEntity {
    fn request_kind(&self) -> &'static str {
        "entity"
    }
}
