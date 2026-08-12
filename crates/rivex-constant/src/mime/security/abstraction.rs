use crate::http::abstraction::HTTPConstantTrait;

use super::super::abstraction::MimeConstantTrait;

pub trait SecurityConstantTrait: MimeConstantTrait {
    fn security_kind(&self) -> &'static str;
}

