use crate::http::abstraction::HTTPConstantTrait;

use super::super::abstraction::MimeConstantTrait;

pub trait MetadataConstantTrait: MimeConstantTrait {
    fn metadata_kind(&self) -> &'static str;
}

