//! Helper response types: Json, Html, Redirect, StatusResponse.

use rivex_http::{HeaderValue, RivexResponse, StatusCode};
use serde::Serialize;
use super::into_response::IntoResponse;

/// Return JSON responses easily.
pub struct Json<T>(pub T);

impl<T: Serialize + Send> IntoResponse for Json<T> {
    fn into_response(self) -> RivexResponse {
        RivexResponse::json(StatusCode::OK, &self.0)
    }
}

/// Return HTML responses easily.
pub struct Html<T>(pub T);

impl<T: AsRef<str> + Send> IntoResponse for Html<T> {
    fn into_response(self) -> RivexResponse {
        RivexResponse::html(StatusCode::OK, self.0.as_ref())
    }
}

/// Redirect response helper.
pub struct Redirect {
    status: StatusCode,
    location: String,
}

impl Redirect {
    pub fn to(location: impl Into<String>) -> Self {
        Self {
            status: StatusCode::SEE_OTHER,
            location: location.into(),
        }
    }

    pub fn permanent(location: impl Into<String>) -> Self {
        Self {
            status: StatusCode::MOVED_PERMANENTLY,
            location: location.into(),
        }
    }
}

impl IntoResponse for Redirect {
    fn into_response(self) -> RivexResponse {
        let mut resp = RivexResponse::new(self.status);
        if let Ok(val) = HeaderValue::from_str(&self.location) {
            resp.headers.insert(http::header::LOCATION, val);
        }
        resp
    }
}

/// Attach a status code to any response.
pub struct StatusResponse<T> {
    pub status: StatusCode,
    pub body: T,
}

impl<T: IntoResponse> IntoResponse for StatusResponse<T> {
    fn into_response(self) -> RivexResponse {
        let mut resp = self.body.into_response();
        resp.status = self.status;
        resp
    }
}
