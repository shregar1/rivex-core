//! Request identifier extensions: a per-request id (minted when
//! the inbound header is absent or invalid), the optional
//! correlation id carried across services, and the tenant /
//! subject identifiers installed from the verified auth identity.

pub mod abstraction;
pub mod correlation;
pub mod request;
pub mod subject;
pub mod tenant;

pub use abstraction::RequestIdMiddlewareTrait;
pub use correlation::{CorrelationId, CorrelationIdMiddleware};
pub use request::{RequestId, RequestIdMiddleware};
pub use subject::SubjectId;
pub use tenant::TenantId;