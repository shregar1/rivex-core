use crate::http::abstraction::HTTPConstantTrait;

use super::super::abstraction::MimeConstantTrait;

pub trait SubtitleConstantTrait: MimeConstantTrait {
    fn subtitle_kind(&self) -> &'static str;
}

