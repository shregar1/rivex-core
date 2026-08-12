use crate::http::abstraction::HTTPConstantTrait;

use super::super::abstraction::MimeConstantTrait;

/// Trait for document MIME constants.
pub trait DocumentConstantTrait: MimeConstantTrait {
    fn document_kind(&self) -> &'static str;
}

