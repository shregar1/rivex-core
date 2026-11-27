//! CORS utilities.
//!
//! Split into:
//! - [`abstraction`] — [`CorsUtil`] facade (implements
//!   `UtilityTrait`).
//! - [`config`] — [`CorsConfig`] struct.
//! - [`origin`] — [`OriginMatcher::is_allowed`] for CORS
//!   origin matching (with `*` wildcard support).
//! - [`headers`] — [`HeadersBuilder::build`] for building
//!   the CORS response headers.

pub mod abstraction;
pub mod config;
pub mod headers;
pub mod origin;

pub use abstraction::CorsUtil;
pub use config::CorsConfig;
pub use headers::HeadersBuilder;
pub use origin::OriginMatcher;
