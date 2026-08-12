use crate::http::abstraction::HTTPConstantTrait;

use super::super::abstraction::MimeConstantTrait;

/// Trait for audio MIME constants.
pub trait AudioConstantTrait: MimeConstantTrait {
    fn audio_kind(&self) -> &'static str;
}

