use crate::http::abstraction::HTTPConstantTrait;

use super::super::abstraction::MimeConstantTrait;

pub trait MessageMimeConstantTrait: MimeConstantTrait {
    fn message_kind(&self) -> &'static str;
}

