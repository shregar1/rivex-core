use crate::abstraction::ConstantTrait;

use super::super::abstraction::HTTPConstantTrait;

/// Trait for HTTP response-direction constants.
///
/// Extends [`HTTPConstantTrait`] to mark a type as belonging to the
/// response side of an HTTP exchange, and exposes a `response_kind`
/// that identifies the role of the constant (status, header, entity, ...).
pub trait ResponseConstantTrait: HTTPConstantTrait {
    fn response_kind(&self) -> &'static str;
}
