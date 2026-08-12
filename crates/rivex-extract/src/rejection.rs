//! Rejection types — what extractors return when they fail.

use rivex_http::{RivexResponse, StatusCode};
use crate::response::into_response::IntoResponse;

/// The kind of rejection.
#[derive(Debug)]
pub enum RejectionKind {
    /// Path parameter missing or failed to deserialize.
    PathRejection(String),
    /// Query string failed to deserialize.
    QueryRejection(String),
    /// JSON body failed to parse or deserialize.
    JsonRejection(String),
    /// Form body failed to parse or deserialize.
    FormRejection(String),
    /// Header missing or invalid.
    HeaderRejection(String),
    /// State type not registered.
    StateRejection(String),
    /// Extension not found.
    ExtensionRejection(String),
    /// Custom rejection with HTTP status and message.
    Custom(StatusCode, String),
}

/// A rejection returned by an extractor, convertible to `RivexResponse`.
#[derive(Debug)]
pub struct Rejection {
    pub kind: RejectionKind,
}

impl Rejection {
    pub fn path(msg: impl Into<String>) -> Self {
        Self { kind: RejectionKind::PathRejection(msg.into()) }
    }
    pub fn query(msg: impl Into<String>) -> Self {
        Self { kind: RejectionKind::QueryRejection(msg.into()) }
    }
    pub fn json(msg: impl Into<String>) -> Self {
        Self { kind: RejectionKind::JsonRejection(msg.into()) }
    }
    pub fn form(msg: impl Into<String>) -> Self {
        Self { kind: RejectionKind::FormRejection(msg.into()) }
    }
    pub fn header(msg: impl Into<String>) -> Self {
        Self { kind: RejectionKind::HeaderRejection(msg.into()) }
    }
    pub fn state(msg: impl Into<String>) -> Self {
        Self { kind: RejectionKind::StateRejection(msg.into()) }
    }
    pub fn extension(msg: impl Into<String>) -> Self {
        Self { kind: RejectionKind::ExtensionRejection(msg.into()) }
    }
    pub fn custom(status: StatusCode, msg: impl Into<String>) -> Self {
        Self { kind: RejectionKind::Custom(status, msg.into()) }
    }

    fn status(&self) -> StatusCode {
        match &self.kind {
            RejectionKind::PathRejection(_)      => StatusCode::BAD_REQUEST,
            RejectionKind::QueryRejection(_)     => StatusCode::BAD_REQUEST,
            RejectionKind::JsonRejection(_)      => StatusCode::UNPROCESSABLE_ENTITY,
            RejectionKind::FormRejection(_)      => StatusCode::UNPROCESSABLE_ENTITY,
            RejectionKind::HeaderRejection(_)    => StatusCode::BAD_REQUEST,
            RejectionKind::StateRejection(_)     => StatusCode::INTERNAL_SERVER_ERROR,
            RejectionKind::ExtensionRejection(_) => StatusCode::INTERNAL_SERVER_ERROR,
            RejectionKind::Custom(s, _)          => *s,
        }
    }

    fn message(&self) -> &str {
        match &self.kind {
            RejectionKind::PathRejection(m)      => m,
            RejectionKind::QueryRejection(m)     => m,
            RejectionKind::JsonRejection(m)      => m,
            RejectionKind::FormRejection(m)      => m,
            RejectionKind::HeaderRejection(m)    => m,
            RejectionKind::StateRejection(m)     => m,
            RejectionKind::ExtensionRejection(m) => m,
            RejectionKind::Custom(_, m)          => m,
        }
    }
}

impl IntoResponse for Rejection {
    fn into_response(self) -> RivexResponse {
        RivexResponse::error(self.status(), self.message())
    }
}
