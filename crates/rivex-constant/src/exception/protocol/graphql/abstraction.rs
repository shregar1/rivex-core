//! GraphQL exception constant trait interfaces and abstractions.

use crate::exception::abstraction::ExceptionConstantTrait;
use crate::protocol::graphql::abstraction::GraphQlConstantTrait;

/// Trait for GraphQL exception constants.
///
/// Exposes a `gql_exception_kind` identifying the role of the
/// constant (code, label, description, message, ...).
pub trait GraphQlExceptionConstantTrait: ExceptionConstantTrait + GraphQlConstantTrait {
    fn gql_exception_kind(&self) -> &'static str;
}