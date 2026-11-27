use crate::abstraction::ConstantTrait;

use super::abstraction::GraphQlConstantTrait;

pub struct GraphQlDescription;

impl GraphQlDescription {
    pub const QUERY: &str = "Read-only fetch operation against a GraphQL schema.";
    pub const MUTATION: &str = "Write operation that creates, updates, or deletes data.";
    pub const SUBSCRIPTION: &str = "Long-lived operation that streams results to the client.";
    pub const VARIABLES: &str = "Named values supplied alongside an operation to parameterize execution.";
    pub const OPERATION_NAME: &str = "Optional identifier that selects a specific operation in the document.";
    pub const INTROSPECTION: &str = "Special query that asks the server for its own schema.";
}

impl ConstantTrait for GraphQlDescription {
    fn kind(&self) -> &'static str {
        "GraphQlDescription"
    }
}

impl GraphQlConstantTrait for GraphQlDescription {
    fn gql_kind(&self) -> &'static str {
        "description"
    }
}
