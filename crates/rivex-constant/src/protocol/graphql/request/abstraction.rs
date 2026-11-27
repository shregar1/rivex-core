use super::super::abstraction::GraphQlConstantTrait;

/// Trait for GraphQL request constants.
pub trait GraphQlRequestConstantTrait: GraphQlConstantTrait {
    fn request_kind(&self) -> &'static str;
}
