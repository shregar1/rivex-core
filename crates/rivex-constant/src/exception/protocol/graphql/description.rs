use crate::abstraction::ConstantTrait;
use crate::exception::abstraction::ExceptionConstantTrait;
use crate::protocol::graphql::abstraction::GraphQlConstantTrait;

use super::abstraction::GraphQlExceptionConstantTrait;

pub struct GraphQlExceptionDescription;

impl GraphQlExceptionDescription {
    pub const SYNTAX_ERROR: &str =
        "The GraphQL document could not be parsed into an abstract syntax tree.";
    pub const VALIDATION_ERROR: &str =
        "The GraphQL document failed semantic validation rules.";
    pub const EXECUTION_ERROR: &str =
        "The query could not be executed by the GraphQL runtime.";
    pub const RESOLVER_ERROR: &str =
        "A field resolver returned an error while producing its value.";
    pub const INVALID_VARIABLES: &str =
        "The variables supplied with the query do not match the declared types or constraints.";
    pub const QUERY_DEPTH_EXCEEDED: &str =
        "The query nests deeper than the configured maximum depth.";
    pub const QUERY_COMPLEXITY_EXCEEDED: &str =
        "The estimated cost of the query exceeds the configured complexity budget.";
    pub const PERSISTED_QUERY_NOT_FOUND: &str =
        "The client referenced a persisted query hash that does not exist on the server.";
    pub const UNAUTHENTICATED: &str =
        "The request is missing or has invalid authentication credentials.";
    pub const PERMISSION_DENIED: &str =
        "The authenticated caller is not allowed to access the requested field or operation.";
    pub const NOT_FOUND: &str =
        "The requested resource or field was not found.";
    pub const BAD_REQUEST: &str =
        "The GraphQL request itself is malformed or otherwise unacceptable.";
}

impl ConstantTrait for GraphQlExceptionDescription {
    fn kind(&self) -> &'static str {
        "GraphQlExceptionDescription"
    }
}

impl GraphQlConstantTrait for GraphQlExceptionDescription {
    fn gql_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for GraphQlExceptionDescription {
    fn exception_kind(&self) -> &'static str {
        "graphql"
    }
}

impl GraphQlExceptionConstantTrait for GraphQlExceptionDescription {
    fn gql_exception_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_graphql_descriptions() {
        assert!(!GraphQlExceptionDescription::SYNTAX_ERROR.is_empty());
        assert!(!GraphQlExceptionDescription::QUERY_DEPTH_EXCEEDED.is_empty());
    }
}
