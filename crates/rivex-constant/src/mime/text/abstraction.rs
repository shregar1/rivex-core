use crate::http::abstraction::HTTPConstantTrait;

use super::super::abstraction::MimeConstantTrait;

/// Trait for text MIME constants.
pub trait TextConstantTrait: MimeConstantTrait {
    fn text_kind(&self) -> &'static str;
}

