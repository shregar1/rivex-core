//! Exception-specific constant trait interfaces and abstractions.

use crate::abstraction::ConstantTrait;
use crate::protocol::abstraction::ProtocolConstantTrait;

/// Trait for exception-code constants.
///
/// Extends [`ProtocolConstantTrait`] to mark a type as belonging to
/// the exception subsystem, and exposes an `exception_kind`
/// identifying the category of exception (http, db, misc, header,
/// grpc, quic, ...).
pub trait ExceptionConstantTrait: ProtocolConstantTrait {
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
    use super::db::code::DbExceptionCode;
    use super::header::code::HeaderExceptionCode;
    use super::protocol::http::code::HTTPExceptionCode;
    use super::miscellaneous::code::MiscellaneousExceptionCode;

    match code {
        HTTPExceptionCode::INTERNAL
        | DbExceptionCode::CONNECTION
        | DbExceptionCode::QUERY
        | DbExceptionCode::TIMEOUT
        | DbExceptionCode::INTEGRITY
        | DbExceptionCode::DUPLICATE
        | MiscellaneousExceptionCode::CRYPTO
        | MiscellaneousExceptionCode::IO
        | MiscellaneousExceptionCode::SERIALIZATION
        | MiscellaneousExceptionCode::DESERIALIZATION => ExceptionCategory::Internal,
        HTTPExceptionCode::INVALID_REQUEST
        | HTTPExceptionCode::VALIDATION
        | HTTPExceptionCode::UNAUTHORIZED
        | HTTPExceptionCode::FORBIDDEN
        | HTTPExceptionCode::NOT_FOUND
        | HTTPExceptionCode::METHOD_NOT_ALLOWED
        | HTTPExceptionCode::CONFLICT
        | HTTPExceptionCode::GONE
        | HTTPExceptionCode::PAYLOAD_TOO_LARGE
        | HTTPExceptionCode::UNSUPPORTED_MEDIA_TYPE
        | HTTPExceptionCode::RATE_LIMITED
        | MiscellaneousExceptionCode::PARSE
        | MiscellaneousExceptionCode::ROUTING => ExceptionCategory::Client,
        HTTPExceptionCode::TIMEOUT
        | HTTPExceptionCode::SERVICE_UNAVAILABLE
        | HTTPExceptionCode::GATEWAY_TIMEOUT
        | HTTPExceptionCode::BAD_GATEWAY => ExceptionCategory::Network,
        HTTPExceptionCode::PROTOCOL
        | HTTPExceptionCode::HTTP_VERSION
        | HTTPExceptionCode::NOT_IMPLEMENTED => ExceptionCategory::Protocol,
        MiscellaneousExceptionCode::CONFIG => ExceptionCategory::Internal,
        HeaderExceptionCode::CODE | HeaderExceptionCode::REQUEST_ID => ExceptionCategory::Internal,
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
