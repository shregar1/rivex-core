//! GraphQL protocol abstraction.

use super::super::ProtocolTrait;

/// Trait for GraphQL server / gateway components.
pub trait GraphQLProtocolTrait: ProtocolTrait {
    /// Identifies the GraphQL variant (`query`, `mutation`,
    /// `subscription`, `gateway`).
    fn graphql_kind(&self) -> &'static str;
}
