use super::super::abstraction::GraphQlConstantTrait;

/// Trait for GraphQL status constants.
pub trait GraphQlStatusConstantTrait: GraphQlConstantTrait {
    fn status_kind(&self) -> &'static str;
}
