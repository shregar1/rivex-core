use crate::abstraction::ConstantTrait;

use super::abstraction::GraphQlConstantTrait;

pub struct GraphQlDefault;

impl GraphQlDefault {
    pub const MIN_QUERY_DEPTH: u32 = 1;
    pub const DEFAULT_QUERY_DEPTH: u32 = 15;
    pub const MAX_QUERY_DEPTH: u32 = 64;

    pub const MIN_QUERY_COMPLEXITY: u32 = 1;
    pub const DEFAULT_QUERY_COMPLEXITY: u32 = 1000;
    pub const MAX_QUERY_COMPLEXITY: u32 = 100_000;

    pub const DEFAULT_BATCH_SIZE: usize = 10;
    pub const MAX_BATCH_SIZE: usize = 100;
}

impl ConstantTrait for GraphQlDefault {
    fn kind(&self) -> &'static str {
        "GraphQlDefault"
    }
}

impl GraphQlConstantTrait for GraphQlDefault {
    fn gql_kind(&self) -> &'static str {
        "default"
    }
}
