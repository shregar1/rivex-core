//! Exception-specific constant trait interfaces and abstractions.

use crate::abstraction::ConstantTrait;

use crate::http::abstraction::HTTPConstantTrait;

/// Trait for exception-code constants.
///
/// Extends [`HTTPConstantTrait`] to mark a type as belonging to the
/// exception subsystem, and exposes an `exception_kind` identifying the
/// category of exception (http, db, misc, header, ...).
pub trait ExceptionConstantTrait: HTTPConstantTrait {
    fn exception_kind(&self) -> &'static str;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExceptionCategory {
    Client,
    Server,
    Network,
    Database,
    Protocol,
    Internal,
}

pub fn classify(code: &str) -> ExceptionCategory {
    use super::db::DbException;
    use super::header::HeaderException;
    use super::http::HTTPException;
    use super::miscellaneous::MiscellaneousException;

    match code {
        HTTPException::INTERNAL
        | DbException::CONNECTION
        | DbException::QUERY
        | DbException::TIMEOUT
        | DbException::INTEGRITY
        | DbException::DUPLICATE
        | MiscellaneousException::CRYPTO
        | MiscellaneousException::IO
        | MiscellaneousException::SERIALIZATION
        | MiscellaneousException::DESERIALIZATION => ExceptionCategory::Internal,
        HTTPException::INVALID_REQUEST
        | HTTPException::VALIDATION
        | HTTPException::UNAUTHORIZED
        | HTTPException::FORBIDDEN
        | HTTPException::NOT_FOUND
        | HTTPException::METHOD_NOT_ALLOWED
        | HTTPException::CONFLICT
        | HTTPException::GONE
        | HTTPException::PAYLOAD_TOO_LARGE
        | HTTPException::UNSUPPORTED_MEDIA_TYPE
        | HTTPException::RATE_LIMITED
        | MiscellaneousException::PARSE
        | MiscellaneousException::ROUTING => ExceptionCategory::Client,
        HTTPException::TIMEOUT
        | HTTPException::SERVICE_UNAVAILABLE
        | HTTPException::GATEWAY_TIMEOUT
        | HTTPException::BAD_GATEWAY => ExceptionCategory::Network,
        HTTPException::PROTOCOL
        | HTTPException::HTTP_VERSION
        | HTTPException::NOT_IMPLEMENTED => ExceptionCategory::Protocol,
        MiscellaneousException::CONFIG => ExceptionCategory::Internal,
        HeaderException::CODE | HeaderException::REQUEST_ID => ExceptionCategory::Internal,
        _ => ExceptionCategory::Internal,
    }
}

impl ConstantTrait for ExceptionCategory {
    fn kind(&self) -> &'static str {
        "exception_category"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_classify_client() {
        assert_eq!(classify("not_found"), ExceptionCategory::Client);
        assert_eq!(classify("validation_error"), ExceptionCategory::Client);
        assert_eq!(classify("rate_limited"), ExceptionCategory::Client);
    }

    #[test]
    fn test_classify_network() {
        assert_eq!(classify("timeout"), ExceptionCategory::Network);
        assert_eq!(classify("service_unavailable"), ExceptionCategory::Network);
    }

    #[test]
    fn test_classify_unknown_defaults_internal() {
        assert_eq!(classify("not_a_real_code"), ExceptionCategory::Internal);
    }
}
