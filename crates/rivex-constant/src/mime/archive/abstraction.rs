use crate::http::abstraction::HTTPConstantTrait;

use super::super::abstraction::MimeConstantTrait;

/// Trait for archive MIME constants.
pub trait ArchiveConstantTrait: MimeConstantTrait {
    fn archive_kind(&self) -> &'static str;
}

