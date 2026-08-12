//! Constant trait interfaces and abstractions.

#[allow(dead_code)]
pub trait ConstantTrait {
    fn kind(&self) -> &'static str;
}
