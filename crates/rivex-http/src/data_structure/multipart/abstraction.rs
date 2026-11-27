//! Multipart abstraction.

use crate::abstraction::HTTPTrait;

/// Trait for any multipart concern (incoming parsed form or
/// outgoing builder).
pub trait MultipartTrait: HTTPTrait {
    /// Identifies the multipart side (`"incoming"` for a
    /// parsed `multipart/form-data` body, `"outgoing"` for a
    /// `multipart/form-data` body being constructed to send).
    fn multipart_side(&self) -> &'static str;
}
