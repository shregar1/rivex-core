//! GraphQL-specific constant trait interfaces and abstractions.

use crate::protocol::abstraction::ProtocolConstantTrait;

/// Trait for GraphQL-layer constants.
///
/// Exposes a `gql_kind` identifying the role of the constant
/// (default, description, method, status, request, response, ...).
pub trait GraphQlConstantTrait: ProtocolConstantTrait {
    fn gql_kind(&self) -> &'static str;
}
