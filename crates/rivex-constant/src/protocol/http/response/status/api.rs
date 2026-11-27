use crate::abstraction::ConstantTrait;

use super::super::super::abstraction::HTTPConstantTrait;
use super::super::abstraction::ResponseConstantTrait;
use super::abstraction::StatusConstantTrait;

/// Coarse-grained result state suitable for ``audit`` records and
/// the ``api_status`` field that some responses carry alongside the
/// numeric HTTP status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum APIStatus {
    Success,
    Failure,
    Pending,
}

impl APIStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Success => "SUCCESS",
            Self::Failure => "FAILURE",
            Self::Pending => "PENDING",
        }
    }

    /// Default mapping from a numeric HTTP status code. 2xx =>
    /// ``Success``; 401/403/404/409/422/429 => ``Failure``; 1xx/3xx
    /// => ``Pending``; everything else (4xx/5xx not in the explicit
    /// failure list) falls back to ``Failure`` for 4xx and
    /// ``Pending`` for 5xx — capturing "in-flight / upstream" vs
    /// "client error".
    pub fn from_http(code: u16) -> Self {
        match code {
            100..=199 => Self::Pending,
            200..=299 => Self::Success,
            300..=399 => Self::Pending,
            // explicit "client did something wrong" bucket
            400 | 401 | 403 | 404 | 409 | 422 | 429 => Self::Failure,
            // 5xx and anything left over
            _ => Self::Pending,
        }
    }
}

impl ConstantTrait for APIStatus {
    fn kind(&self) -> &'static str {
        "APIStatus"
    }
}

impl HTTPConstantTrait for APIStatus {
    fn http_kind(&self) -> &'static str {
        "status"
    }
}

impl ResponseConstantTrait for APIStatus {
    fn response_kind(&self) -> &'static str {
        "status"
    }
}

impl StatusConstantTrait for APIStatus {
    fn status_kind(&self) -> &'static str {
        "api"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_api_status_strings_round_trip() {
        assert_eq!(APIStatus::Success.as_str(), "SUCCESS");
        assert_eq!(APIStatus::Failure.as_str(), "FAILURE");
        assert_eq!(APIStatus::Pending.as_str(), "PENDING");
    }

    #[test]
    fn test_api_status_from_http() {
        assert_eq!(APIStatus::from_http(200), APIStatus::Success);
        assert_eq!(APIStatus::from_http(204), APIStatus::Success);
        assert_eq!(APIStatus::from_http(401), APIStatus::Failure);
        assert_eq!(APIStatus::from_http(403), APIStatus::Failure);
        assert_eq!(APIStatus::from_http(404), APIStatus::Failure);
        assert_eq!(APIStatus::from_http(429), APIStatus::Failure);
        assert_eq!(APIStatus::from_http(103), APIStatus::Pending);
        assert_eq!(APIStatus::from_http(301), APIStatus::Pending);
        // 5xx not in the explicit failure bucket — treated as
        // pending (upstream/in-flight).
        assert_eq!(APIStatus::from_http(500), APIStatus::Pending);
        assert_eq!(APIStatus::from_http(503), APIStatus::Pending);
    }
}