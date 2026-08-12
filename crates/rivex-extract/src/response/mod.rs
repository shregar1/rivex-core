//! Response construction and `IntoResponse` conversions.

pub mod into_response;
pub mod json;

pub use json::{Html, Json, Redirect, StatusResponse};
