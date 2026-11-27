use crate::abstraction::ConstantTrait;
use crate::exception::abstraction::ExceptionConstantTrait;
use crate::protocol::graphql::abstraction::GraphQlConstantTrait;

use super::abstraction::GraphQlExceptionConstantTrait;

pub struct GraphQlExceptionMessage;

impl GraphQlExceptionMessage {
    pub const SYNTAX_ERROR: &str = "The GraphQL document could not be parsed.";
    pub const VALIDATION_ERROR: &str = "The GraphQL document failed validation.";
    pub const EXECUTION_ERROR: &str = "The GraphQL query could not be executed.";
    pub const RESOLVER_ERROR: &str = "A field resolver failed.";
    pub const INVALID_VARIABLES: &str = "The query variables are invalid.";
    pub const QUERY_DEPTH_EXCEEDED: &str = "The query exceeds the maximum depth.";
    pub const QUERY_COMPLEXITY_EXCEEDED: &str = "The query exceeds the complexity budget.";
    pub const PERSISTED_QUERY_NOT_FOUND: &str = "The persisted query was not found.";
    pub const UNAUTHENTICATED: &str = "Authentication is required for this request.";
    pub const PERMISSION_DENIED: &str = "Permission denied for this operation.";
    pub const NOT_FOUND: &str = "The requested resource was not found.";
    pub const BAD_REQUEST: &str = "The GraphQL request is malformed.";
}

impl ConstantTrait for GraphQlExceptionMessage {
    fn kind(&self) -> &'static str {
        "GraphQlExceptionMessage"
    }
}

impl GraphQlConstantTrait for GraphQlExceptionMessage {
    fn gql_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for GraphQlExceptionMessage {
    fn exception_kind(&self) -> &'static str {
        "graphql"
    }
}

impl GraphQlExceptionConstantTrait for GraphQlExceptionMessage {
    fn gql_exception_kind(&self) -> &'static str {
        "message"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_graphql_messages() {
        assert!(!GraphQlExceptionMessage::SYNTAX_ERROR.is_empty());
        assert!(!GraphQlExceptionMessage::RESOLVER_ERROR.is_empty());
    }
}
