//! MIME-specific constant trait interfaces and abstractions.

/// Trait for MIME-type constants.
///
/// Exposes a `mime_kind` identifying the category of MIME constant
/// (text, image, audio, app, video, format, content_type, description, ...).
pub trait MimeConstantTrait {
    fn mime_kind(&self) -> &'static str;
}
