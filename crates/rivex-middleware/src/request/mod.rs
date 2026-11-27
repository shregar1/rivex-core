//! Request-scoped middleware: identifiers, context stamps and
//! request-shape enforcement.
//!
//! One file per middleware. Each middleware owns exactly one
//! concern and communicates with downstream layers through typed
//! request extensions (``RequestId``, ``CorrelationId``,
//! ``ReferenceUrn``, ``StartedAt``, ``RequestContext``) and
//! response extensions (``EndedAt``).

pub mod abstraction;
pub mod context;
pub mod ended_at;
pub mod header;
pub mod id;
pub mod started_at;
pub mod timeout;
pub mod validation;

pub use abstraction::RequestMiddlewareTrait;

pub use context::{RequestContext, RequestContextMiddleware};
pub use ended_at::{EndedAt, EndedAtMiddleware};
pub use header::{ReferenceHeaderMiddleware, ReferenceUrn, RequestIdHeaderMiddleware};
pub use id::{
    CorrelationId, CorrelationIdMiddleware, RequestId, RequestIdMiddleware, SubjectId, TenantId,
};
pub use started_at::{StartedAt, StartedAtMiddleware};
pub use timeout::RequestTimeoutMiddleware;
pub use validation::{RequestValidationConfig, RequestValidationMiddleware};