use crate::abstraction::ConstantTrait;

use super::super::abstraction::GraphQlConstantTrait;
use super::abstraction::GraphQlResponseConstantTrait;

pub struct GraphQlResponseEntity;

impl GraphQlResponseEntity {
    pub const DATA: &str = "data";
    pub const ERRORS: &str = "errors";
    pub const EXTENSIONS: &str = "extensions";
    pub const PATH: &str = "path";
    pub const MESSAGE: &str = "message";
    pub const LOCATIONS: &str = "locations";
}

impl ConstantTrait for GraphQlResponseEntity {
    fn kind(&self) -> &'static str {
        "GraphQlResponseEntity"
    }
}

impl GraphQlConstantTrait for GraphQlResponseEntity {
    fn gql_kind(&self) -> &'static str {
        "response"
    }
}

impl GraphQlResponseConstantTrait for GraphQlResponseEntity {
    fn response_kind(&self) -> &'static str {
        "entity"
    }
}
