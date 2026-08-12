use crate::http::abstraction::HTTPConstantTrait;

use super::super::abstraction::MimeConstantTrait;

/// Trait for image MIME constants.
pub trait ImageConstantTrait: MimeConstantTrait {
    fn image_kind(&self) -> &'static str;
}

