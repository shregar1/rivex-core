//! webtransport response component abstractions.


pub mod abstraction;
pub mod status;
pub mod version;
pub mod header;
pub mod body;
pub mod extension;

pub use abstraction::ResponseTrait;
pub use status::{Status, StatusTrait};
pub use version::{Version, VersionTrait};
pub use header::{Header, HeaderTrait};
pub use body::{Body, BodyTrait};
pub use extension::{Extension, ExtensionTrait};
