//! Typed domain exception hierarchy.
//!
//! Every subclass carries a stable `status_code`, a stable
//! `code` string (machine-readable, snake-cased), a human
//! `message` and an optional `errors[]` list for per-field
//! validation feedback. The exception-handler middleware in
//! `rivex-middleware::exception_handler` consumes these and
//! turns them into a `RivexResponse` via `to_response()`.
//!
//! Mirrors `rivex/exceptions.py` on the Python side. Status
//! codes mirror `rivex_middleware::constants::HttpStatus`.
use crate::response::RivexResponse;
use http::{header, StatusCode};
use serde::Serialize;
use std::fmt;

/// Single field-validation entry inside `BaseException::errors`.
#[derive(Clone, Debug, Serialize)]
pub struct ValidationErrorItem {
    pub field: String,
    pub code: String,
    pub message: String,
}

impl ValidationErrorItem {
    pub fn new(field: &str, code: &str, message: &str) -> Self {
        Self {
            field: field.to_string(),
            code: code.to_string(),
            message: message.to_string(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct BaseException {
    pub status_code: StatusCode,
    pub code: &'static str,
    pub message: String,
    pub errors: Vec<ValidationErrorItem>,
    pub details: Option<serde_json::Value>,
}

impl BaseException {
    pub fn new(
        status_code: StatusCode,
        code: &'static str,
        message: impl Into<String>,
    ) -> Self {
        Self {
            status_code,
            code,
            message: message.into(),
            errors: Vec::new(),
            details: None,
        }
    }

    pub fn with_errors(mut self, errors: Vec<ValidationErrorItem>) -> Self {
        self.errors = errors;
        self
    }

    pub fn with_details(mut self, details: serde_json::Value) -> Self {
        self.details = Some(details);
        self
    }

    /// Render as the standardised envelope. The shape mirrors
    /// `BaseResponseEnvelopeDTO` on the Python side.
    pub fn to_response(&self) -> RivexResponse {
        let body = serde_json::json!({
            "transactionUrn": crate::request::mint_urn(),
            "referenceUrn": "",
            "status": "FAILURE",
            "responseMessage": self.message,
            "responseKey": self.code,
            "errors": self.errors,
            "timestamp": crate::response::iso8601_now(),
            "metadata": self.details.clone().unwrap_or(serde_json::json!({})),
            "data": serde_json::Value::Null,
        });
        let mut resp = RivexResponse::new(self.status_code).with_json(&body);
        resp.headers.insert(
            header::CONTENT_TYPE,
            http::HeaderValue::from_static("application/json"),
        );
        resp
    }
}

impl fmt::Display for BaseException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}: {}", self.status_code.as_u16(), self.code, self.message)
    }
}

impl std::error::Error for BaseException {}

// ── Concrete subclasses ────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct BadRequestException(pub BaseException);
impl BadRequestException {
    pub fn new(message: impl Into<String>) -> Self {
        Self(BaseException::new(StatusCode::BAD_REQUEST, "BAD_REQUEST", message))
    }
}
impl std::fmt::Display for BadRequestException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "BadRequestException: {}", self.0.message)
    }
}
impl std::error::Error for BadRequestException {}

#[derive(Debug, Clone)]
pub struct UnauthorizedException(pub BaseException);
impl UnauthorizedException {
    pub fn new(message: impl Into<String>) -> Self {
        Self(BaseException::new(StatusCode::UNAUTHORIZED, "UNAUTHORIZED", message))
    }
}
impl std::fmt::Display for UnauthorizedException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "UnauthorizedException: {}", self.0.message)
    }
}
impl std::error::Error for UnauthorizedException {}

#[derive(Debug, Clone)]
pub struct UnauthenticatedException(pub BaseException);
impl UnauthenticatedException {
    pub fn new(message: impl Into<String>) -> Self {
        Self(BaseException::new(StatusCode::UNAUTHORIZED, "UNAUTHENTICATED", message))
    }
}
impl std::fmt::Display for UnauthenticatedException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "UnauthenticatedException: {}", self.0.message)
    }
}
impl std::error::Error for UnauthenticatedException {}

#[derive(Debug, Clone)]
pub struct ForbiddenException(pub BaseException);
impl ForbiddenException {
    pub fn new(message: impl Into<String>) -> Self {
        Self(BaseException::new(StatusCode::FORBIDDEN, "FORBIDDEN", message))
    }
}
impl std::fmt::Display for ForbiddenException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ForbiddenException: {}", self.0.message)
    }
}
impl std::error::Error for ForbiddenException {}

#[derive(Debug, Clone)]
pub struct NotFoundException(pub BaseException);
impl NotFoundException {
    pub fn new(message: impl Into<String>) -> Self {
        Self(BaseException::new(
            StatusCode::NOT_FOUND,
            "RESOURCE_NOT_FOUND",
            message,
        ))
    }
}
impl std::fmt::Display for NotFoundException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "NotFoundException: {}", self.0.message)
    }
}
impl std::error::Error for NotFoundException {}

#[derive(Debug, Clone)]
pub struct ConflictException(pub BaseException);
impl ConflictException {
    pub fn new(message: impl Into<String>) -> Self {
        Self(BaseException::new(StatusCode::CONFLICT, "CONFLICT", message))
    }
}
impl std::fmt::Display for ConflictException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ConflictException: {}", self.0.message)
    }
}
impl std::error::Error for ConflictException {}

#[derive(Debug, Clone)]
pub struct UnprocessableEntityException(pub BaseException);
impl UnprocessableEntityException {
    pub fn new(message: impl Into<String>) -> Self {
        Self(BaseException::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "UNPROCESSABLE_ENTITY",
            message,
        ))
    }
}
impl std::fmt::Display for UnprocessableEntityException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "UnprocessableEntityException: {}", self.0.message)
    }
}
impl std::error::Error for UnprocessableEntityException {}

#[derive(Debug, Clone)]
pub struct TimeoutException(pub BaseException);
impl TimeoutException {
    pub fn new(message: impl Into<String>) -> Self {
        Self(BaseException::new(
            StatusCode::GATEWAY_TIMEOUT,
            "REQUEST_TIMEOUT",
            message,
        ))
    }
}
impl std::fmt::Display for TimeoutException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TimeoutException: {}", self.0.message)
    }
}
impl std::error::Error for TimeoutException {}

#[derive(Debug, Clone)]
pub struct ConcurrencyConflictException(pub BaseException);
impl ConcurrencyConflictException {
    pub fn new(message: impl Into<String>) -> Self {
        Self(BaseException::new(
            StatusCode::CONFLICT,
            "CONCURRENCY_CONFLICT",
            message,
        ))
    }
}
impl std::fmt::Display for ConcurrencyConflictException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ConcurrencyConflictException: {}", self.0.message)
    }
}
impl std::error::Error for ConcurrencyConflictException {}

#[derive(Debug, Clone)]
pub struct DatabaseTimeoutException(pub BaseException);
impl DatabaseTimeoutException {
    pub fn new(message: impl Into<String>) -> Self {
        Self(BaseException::new(
            StatusCode::GATEWAY_TIMEOUT,
            "DATABASE_TIMEOUT",
            message,
        ))
    }
}
impl std::fmt::Display for DatabaseTimeoutException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "DatabaseTimeoutException: {}", self.0.message)
    }
}
impl std::error::Error for DatabaseTimeoutException {}

#[derive(Debug, Clone)]
pub struct DuplicateKeyException(pub BaseException);
impl DuplicateKeyException {
    pub fn new(message: impl Into<String>) -> Self {
        Self(BaseException::new(StatusCode::CONFLICT, "DUPLICATE_KEY", message))
    }
}
impl std::fmt::Display for DuplicateKeyException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "DuplicateKeyException: {}", self.0.message)
    }
}
impl std::error::Error for DuplicateKeyException {}

#[derive(Debug, Clone)]
pub struct ConstraintViolationException(pub BaseException);
impl ConstraintViolationException {
    pub fn new(message: impl Into<String>) -> Self {
        Self(BaseException::new(
            StatusCode::BAD_REQUEST,
            "CONSTRAINT_VIOLATION",
            message,
        ))
    }
}
impl std::fmt::Display for ConstraintViolationException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ConstraintViolationException: {}", self.0.message)
    }
}
impl std::error::Error for ConstraintViolationException {}

#[derive(Debug, Clone)]
pub struct ConnectionFailureException(pub BaseException);
impl ConnectionFailureException {
    pub fn new(message: impl Into<String>) -> Self {
        Self(BaseException::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "CONNECTION_FAILURE",
            message,
        ))
    }
}
impl std::fmt::Display for ConnectionFailureException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ConnectionFailureException: {}", self.0.message)
    }
}
impl std::error::Error for ConnectionFailureException {}

#[derive(Debug, Clone)]
pub struct InternalServerException(pub BaseException);
impl InternalServerException {
    pub fn new(message: impl Into<String>) -> Self {
        Self(BaseException::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "INTERNAL_ERROR",
            message,
        ))
    }
}
impl std::fmt::Display for InternalServerException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "InternalServerException: {}", self.0.message)
    }
}
impl std::error::Error for InternalServerException {}

/// Trait shared by every Rivex-typed exception. The
/// exception-handler middleware in `rivex-middleware` uses
/// this trait to extract a `RivexResponse` and to downcast
/// any raised error back to its concrete subclass when
/// possible.
pub trait RivexException: std::error::Error {
    fn status_code(&self) -> StatusCode;
    fn code(&self) -> &str;
    fn message(&self) -> &str;
    fn field_errors(&self) -> &[ValidationErrorItem];
    fn details(&self) -> Option<&serde_json::Value>;
    fn to_response(&self) -> RivexResponse;
}

impl RivexException for BaseException {
    fn status_code(&self) -> StatusCode {
        self.status_code
    }
    fn code(&self) -> &str {
        self.code
    }
    fn message(&self) -> &str {
        &self.message
    }
    fn field_errors(&self) -> &[ValidationErrorItem] {
        &self.errors
    }
    fn details(&self) -> Option<&serde_json::Value> {
        self.details.as_ref()
    }
    fn to_response(&self) -> RivexResponse {
        BaseException::to_response(self)
    }
}

macro_rules! impl_rivex_exception_for_tuple {
    ($($t:ident),*) => {
        $(impl RivexException for $t {
            fn status_code(&self) -> StatusCode {
                self.0.status_code
            }
            fn code(&self) -> &str {
                self.0.code
            }
            fn message(&self) -> &str {
                &self.0.message
            }
            fn field_errors(&self) -> &[ValidationErrorItem] {
                &self.0.errors
            }
            fn details(&self) -> Option<&serde_json::Value> {
                self.0.details.as_ref()
            }
            fn to_response(&self) -> RivexResponse {
                self.0.to_response()
            }
        })*
    };
}

impl_rivex_exception_for_tuple!(
    BadRequestException,
    UnauthorizedException,
    UnauthenticatedException,
    ForbiddenException,
    NotFoundException,
    ConflictException,
    UnprocessableEntityException,
    TimeoutException,
    ConcurrencyConflictException,
    DatabaseTimeoutException,
    DuplicateKeyException,
    ConstraintViolationException,
    ConnectionFailureException,
    InternalServerException
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bad_request_status_and_code_match_table() {
        let e = BadRequestException::new("missing field");
        assert_eq!(e.0.status_code, StatusCode::BAD_REQUEST);
        assert_eq!(e.0.code, "BAD_REQUEST");
        assert_eq!(e.0.message, "missing field");
    }

    #[test]
    fn with_errors_round_trips() {
        let items = vec![ValidationErrorItem::new("name", "REQUIRED", "must be set")];
        let inner = BaseException::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "UNPROCESSABLE_ENTITY",
            "invalid",
        )
        .with_errors(items);
        let e = UnprocessableEntityException(inner);
        assert_eq!(e.0.errors.len(), 1);
        assert_eq!(e.0.errors[0].field, "name");
    }

    #[test]
    fn to_response_carries_status_and_envelope() {
        let e = NotFoundException::new("user not found");
        let r = e.to_response();
        assert_eq!(r.status, StatusCode::NOT_FOUND);
        let body = std::str::from_utf8(r.body.as_ref()).unwrap();
        assert!(body.contains("\"responseKey\":\"RESOURCE_NOT_FOUND\""));
        assert!(body.contains("\"status\":\"FAILURE\""));
    }

    #[test]
    fn all_typed_exceptions_dispatch_through_trait() {
        let exceptions: Vec<Box<dyn RivexException>> = vec![
            Box::new(BadRequestException::new("")),
            Box::new(UnauthorizedException::new("")),
            Box::new(ForbiddenException::new("")),
            Box::new(NotFoundException::new("")),
            Box::new(ConflictException::new("")),
            Box::new(UnprocessableEntityException::new("")),
            Box::new(TimeoutException::new("")),
            Box::new(DuplicateKeyException::new("")),
            Box::new(InternalServerException::new("")),
        ];
        let expected = [
            StatusCode::BAD_REQUEST,
            StatusCode::UNAUTHORIZED,
            StatusCode::FORBIDDEN,
            StatusCode::NOT_FOUND,
            StatusCode::CONFLICT,
            StatusCode::UNPROCESSABLE_ENTITY,
            StatusCode::GATEWAY_TIMEOUT,
            StatusCode::CONFLICT,
            StatusCode::INTERNAL_SERVER_ERROR,
        ];
        for (e, want) in exceptions.iter().zip(expected.iter()) {
            assert_eq!(e.status_code(), *want);
        }
    }
}
