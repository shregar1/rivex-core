//! HTTP exception types.
//!
//! One file per exception type, each with the 5 standard
//! fields (message / key / code / api_status / http_status)
//! and a `BaseException` payload accessible via
//! `HttpExceptionBase::base()`.
//!
//! The umbrella [`HTTPExceptionTrait`] trait lets generic
//! exception-handler middleware pull the fields out of any
//! concrete type.

pub mod abstraction;

mod bad_request;
mod concurrency_conflict;
mod conflict;
mod connection_failure;
mod constraint_violation;
mod database_timeout;
mod duplicate_key;
mod forbidden;
mod internal_server;
mod not_found;
mod timeout;
mod unauthenticated;
mod unauthorized;
mod unprocessable_entity;

pub use abstraction::{BaseException, HTTPExceptionTrait, HttpExceptionBase};
pub use bad_request::BadRequestException;
pub use concurrency_conflict::ConcurrencyConflictException;
pub use conflict::ConflictException;
pub use connection_failure::ConnectionFailureException;
pub use constraint_violation::ConstraintViolationException;
pub use database_timeout::DatabaseTimeoutException;
pub use duplicate_key::DuplicateKeyException;
pub use forbidden::ForbiddenException;
pub use internal_server::InternalServerException;
pub use not_found::NotFoundException;
pub use timeout::TimeoutException;
pub use unauthenticated::UnauthenticatedException;
pub use unauthorized::UnauthorizedException;
pub use unprocessable_entity::UnprocessableEntityException;

#[cfg(test)]
mod tests {
    use super::*;
    use http::StatusCode;

    #[test]
    fn bad_request_status_and_code_match() {
        let e = BadRequestException::new("missing field");
        assert_eq!(e.0.http_status, 400);
        assert_eq!(e.0.code.as_deref(), Some("BAD_REQUEST"));
        assert_eq!(e.0.message, "missing field");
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
        use std::sync::Arc;
        let exceptions: Vec<Arc<dyn HTTPExceptionTrait>> = vec![
            Arc::new(BadRequestException::new("")),
            Arc::new(UnauthorizedException::new("")),
            Arc::new(ForbiddenException::new("")),
            Arc::new(NotFoundException::new("")),
            Arc::new(ConflictException::new("")),
            Arc::new(UnprocessableEntityException::new("")),
            Arc::new(TimeoutException::new("")),
            Arc::new(DuplicateKeyException::new("")),
            Arc::new(InternalServerException::new("")),
        ];
        let expected = [
            400u16, 401, 403, 404, 409, 422, 504, 409, 500,
        ];
        for (e, want) in exceptions.iter().zip(expected.iter()) {
            assert_eq!(e.http_status(), *want);
        }
    }
}
