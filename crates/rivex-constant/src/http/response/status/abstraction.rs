use crate::abstraction::ConstantTrait;

use super::super::super::abstraction::HTTPConstantTrait;
use super::super::abstraction::ResponseConstantTrait;

/// Trait for HTTP response status constants.
///
/// Extends [`ResponseConstantTrait`] and exposes a `status_kind`
/// identifying whether the type holds numeric codes or string labels.
pub trait StatusConstantTrait: ResponseConstantTrait {
    fn status_kind(&self) -> &'static str;
}
