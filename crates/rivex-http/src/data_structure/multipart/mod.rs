//! Multipart abstractions.
//!
//! Splits the two directions of `multipart/form-data` into
//! separate files:
//!
//! - [`incoming`] — parse a `multipart/form-data` request body
//!   into a flat list of [`incoming::FormField`]s.
//! - [`outgoing`] — build a `multipart/form-data` body to send
//!   (webhook payloads, file uploads, …).
//!
//! Both directions share the umbrella [`MultipartTrait`] so
//! generic code can classify them uniformly.

pub mod abstraction;
pub mod incoming;
pub mod outgoing;

pub use abstraction::MultipartTrait;
pub use incoming::{FormField, IncomingMultipart, IncomingMultipartBuilder, MultipartParseError};
pub use outgoing::{Multipart, OutgoingMultipart, OutgoingMultipartBuilder, OutgoingPart};
