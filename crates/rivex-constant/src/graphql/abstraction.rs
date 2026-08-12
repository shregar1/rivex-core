//! GraphQL-specific constant trait interfaces and abstractions.

use crate::abstraction::ConstantTrait;

/// Trait for GraphQL-layer constants.
///
/// Exposes a `gql_kind` identifying the role of the constant
/// (default, description, method, status, request, response, ...).
pub trait GraphQlConstantTrait: ConstantTrait {
    fn gql_kind(&self) -> &'static str;
}
