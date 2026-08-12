use crate::http::abstraction::HTTPConstantTrait;

use super::super::abstraction::MimeConstantTrait;

pub trait FontConstantTrait: MimeConstantTrait {
    fn font_kind(&self) -> &'static str;
}

