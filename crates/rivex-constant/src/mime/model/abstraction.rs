use crate::http::abstraction::HTTPConstantTrait;

use super::super::abstraction::MimeConstantTrait;

pub trait ModelConstantTrait: MimeConstantTrait {
    fn model_kind(&self) -> &'static str;
}

