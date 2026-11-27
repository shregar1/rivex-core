//! File-type trait interface.

use crate::abstraction::UtilityTrait;

/// Trait for any file-type utility. Extends [`UtilityTrait`] so
/// every file utility carries the workspace-wide utility kind
/// identifier and an extra `file_kind` for the surface.
pub trait FileTypeTrait: UtilityTrait {
    /// Identifies the file-type surface (`image`, `audio`,
    /// `video`, `text`).
    fn file_kind(&self) -> &'static str;
}
