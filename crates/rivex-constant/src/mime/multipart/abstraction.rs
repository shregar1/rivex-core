use crate::http::abstraction::HTTPConstantTrait;

use super::super::abstraction::MimeConstantTrait;

pub trait MultipartConstantTrait: MimeConstantTrait {
    fn multipart_kind(&self) -> &'static str;
}

