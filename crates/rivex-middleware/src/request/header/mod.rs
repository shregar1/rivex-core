//! Response header middleware: echoes the request id back on
//! the outgoing response and stamps an optional reference URN.

pub mod abstraction;
pub mod reference_id;
pub mod request_id;

pub use abstraction::HeaderMiddlewareTrait;
pub use reference_id::{ReferenceHeaderMiddleware, ReferenceUrn};
pub use request_id::RequestIdHeaderMiddleware;