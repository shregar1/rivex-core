use crate::abstraction::ConstantTrait;
use crate::exception::abstraction::ExceptionConstantTrait;
use crate::protocol::graphql::abstraction::GraphQlConstantTrait;

use super::abstraction::GraphQlExceptionConstantTrait;

pub struct GraphQlExceptionLabel;

impl GraphQlExceptionLabel {
    pub const SYNTAX_ERROR: &str = "Syntax Error";
    pub const VALIDATION_ERROR: &str = "Validation Error";
    pub const EXECUTION_ERROR: &str = "Execution Error";
    pub const RESOLVER_ERROR: &str = "Resolver Error";
    pub const INVALID_VARIABLES: &str = "Invalid Variables";
    pub const QUERY_DEPTH_EXCEEDED: &str = "Query Depth Exceeded";
    pub const QUERY_COMPLEXITY_EXCEEDED: &str = "Query Complexity Exceeded";
    pub const PERSISTED_QUERY_NOT_FOUND: &str = "Persisted Query Not Found";
    pub const UNAUTHENTICATED: &str = "Unauthenticated";
    pub const PERMISSION_DENIED: &str = "Permission Denied";
    pub const NOT_FOUND: &str = "Not Found";
    pub const BAD_REQUEST: &str = "Bad Request";
}

impl ConstantTrait for GraphQlExceptionLabel {
    fn kind(&self) -> &'static str {
        "GraphQlExceptionLabel"
    }
}

impl GraphQlConstantTrait for GraphQlExceptionLabel {
    fn gql_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for GraphQlExceptionLabel {
    fn exception_kind(&self) -> &'static str {
        "graphql"
    }
}

impl GraphQlExceptionConstantTrait for GraphQlExceptionLabel {
    fn gql_exception_kind(&self) -> &'static str {
        "label"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_graphql_labels() {
        assert_eq!(GraphQlExceptionLabel::SYNTAX_ERROR, "Syntax Error");
        assert_eq!(GraphQlExceptionLabel::VALIDATION_ERROR, "Validation Error");
    }
}
