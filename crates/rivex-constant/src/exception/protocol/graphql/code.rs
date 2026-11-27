use crate::abstraction::ConstantTrait;
use crate::exception::abstraction::ExceptionConstantTrait;
use crate::protocol::graphql::abstraction::GraphQlConstantTrait;

use super::abstraction::GraphQlExceptionConstantTrait;

pub struct GraphQlExceptionCode;

impl GraphQlExceptionCode {
    pub const SYNTAX_ERROR: &str = "syntax_error";
    pub const VALIDATION_ERROR: &str = "validation_error";
    pub const EXECUTION_ERROR: &str = "execution_error";
    pub const RESOLVER_ERROR: &str = "resolver_error";
    pub const INVALID_VARIABLES: &str = "invalid_variables";
    pub const QUERY_DEPTH_EXCEEDED: &str = "query_depth_exceeded";
    pub const QUERY_COMPLEXITY_EXCEEDED: &str = "query_complexity_exceeded";
    pub const PERSISTED_QUERY_NOT_FOUND: &str = "persisted_query_not_found";
    pub const UNAUTHENTICATED: &str = "unauthenticated";
    pub const PERMISSION_DENIED: &str = "permission_denied";
    pub const NOT_FOUND: &str = "not_found";
    pub const BAD_REQUEST: &str = "bad_request";
}

impl ConstantTrait for GraphQlExceptionCode {
    fn kind(&self) -> &'static str {
        "GraphQlExceptionCode"
    }
}

impl GraphQlConstantTrait for GraphQlExceptionCode {
    fn gql_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for GraphQlExceptionCode {
    fn exception_kind(&self) -> &'static str {
        "graphql"
    }
}

impl GraphQlExceptionConstantTrait for GraphQlExceptionCode {
    fn gql_exception_kind(&self) -> &'static str {
        "code"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_graphql_codes() {
        assert_eq!(GraphQlExceptionCode::SYNTAX_ERROR, "syntax_error");
        assert_eq!(GraphQlExceptionCode::VALIDATION_ERROR, "validation_error");
        assert_eq!(
            GraphQlExceptionCode::QUERY_DEPTH_EXCEEDED,
            "query_depth_exceeded"
        );
    }
}
