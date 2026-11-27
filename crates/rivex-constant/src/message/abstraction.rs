//! Message-specific constant trait interfaces and abstractions.

use crate::protocol::http::abstraction::HTTPConstantTrait;

/// Trait for error-message constants.
///
/// Extends [`HTTPConstantTrait`] to mark a type as belonging to the
/// message subsystem, and exposes a `message_kind` identifying the
/// category of message (http, db, misc, header, ...).
pub trait MessageConstantTrait: HTTPConstantTrait {
    fn message_kind(&self) -> &'static str;
}
