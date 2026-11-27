//! HTTP exception types for Rivex.
//!
//! All concrete exception types live under the [`http`] submodule.
//! Re-exported here so `rivex_exception::BadRequestException` etc.
//! keep working as a flat import.

pub mod http;

pub use http::*;