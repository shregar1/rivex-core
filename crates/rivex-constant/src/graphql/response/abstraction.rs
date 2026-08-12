use super::super::abstraction::GraphQlConstantTrait;

/// Trait for GraphQL response constants.
pub trait GraphQlResponseConstantTrait: GraphQlConstantTrait {
    fn response_kind(&self) -> &'static str;
}
