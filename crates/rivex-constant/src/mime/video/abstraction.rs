use crate::http::abstraction::HTTPConstantTrait;

use super::super::abstraction::MimeConstantTrait;

/// Trait for video MIME constants.
pub trait VideoConstantTrait: MimeConstantTrait {
    fn video_kind(&self) -> &'static str;
}

