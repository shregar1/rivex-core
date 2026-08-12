use crate::http::abstraction::HTTPConstantTrait;

use super::super::abstraction::MimeConstantTrait;

pub trait ApplicationConstantTrait: MimeConstantTrait {
    fn application_kind(&self) -> &'static str;
}

