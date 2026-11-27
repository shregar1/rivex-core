//! HTTP data-structure abstractions.
//!
//! Houses the umbrella [`HTTPDatastructureTrait`] used by
//! request, response, header, cookie, multipart, and other
//! concrete HTTP data structures to expose a common
//! `data_structure_kind()` identifier.

pub mod abstraction;
pub mod body;
pub mod cache;
pub mod cookie;
pub mod date_header;
pub mod form;
pub mod header;
pub mod multipart;
pub mod negotiate;
pub mod path;
pub mod query;
pub mod url;

pub use abstraction::HTTPDatastructureTrait;
pub use body::Body;
pub use cache::Cache;
pub use cookie::Cookie;
pub use date_header::{DateHeader, DateHeaderBuilder};
pub use form::Form;
pub use header::Header;
pub use multipart::{
    FormField, IncomingMultipart, IncomingMultipartBuilder, MultipartParseError,
    MultipartTrait, OutgoingMultipart, OutgoingMultipartBuilder, OutgoingPart,
};
pub use negotiate::{Negotiate, NegotiateBuilder};
pub use path::PathParam;
pub use query::QueryParam;
pub use url::Url;
