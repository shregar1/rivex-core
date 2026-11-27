//! webtransport request component abstractions.


pub mod abstraction;
pub mod method;
pub mod uri;
pub mod version;
pub mod header;
pub mod body;
pub mod extension;

pub use abstraction::RequestTrait;
pub use method::{Method, MethodTrait};
pub use uri::{Uri, UriTrait};
pub use version::{Version, VersionTrait};
pub use header::{Header, HeaderTrait};
pub use body::{Body, BodyTrait};
pub use extension::{Extension, ExtensionTrait};
