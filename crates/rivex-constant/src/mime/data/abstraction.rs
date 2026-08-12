use crate::http::abstraction::HTTPConstantTrait;

use super::super::abstraction::MimeConstantTrait;

pub trait DataConstantTrait: MimeConstantTrait {
    fn data_kind(&self) -> &'static str;
}

