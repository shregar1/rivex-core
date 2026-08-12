//! `IntoResponse` trait implementation for converting values into `RivexResponse`.

use rivex_http::{HeaderMap, RivexResponse, StatusCode};

/// Types that can be converted into an HTTP response.
pub trait IntoResponse: Send {
    /// Create a `RivexResponse`.
    fn into_response(self) -> RivexResponse;
}

impl IntoResponse for RivexResponse {
    fn into_response(self) -> RivexResponse {
        self
    }
}

impl IntoResponse for StatusCode {
    fn into_response(self) -> RivexResponse {
        RivexResponse::new(self)
    }
}

impl IntoResponse for &'static str {
    fn into_response(self) -> RivexResponse {
        RivexResponse::text(StatusCode::OK, self)
    }
}

impl IntoResponse for String {
    fn into_response(self) -> RivexResponse {
        RivexResponse::text(StatusCode::OK, &self)
    }
}

impl IntoResponse for bytes::Bytes {
    fn into_response(self) -> RivexResponse {
        RivexResponse::new(StatusCode::OK).with_body(self)
    }
}

impl IntoResponse for Vec<u8> {
    fn into_response(self) -> RivexResponse {
        RivexResponse::new(StatusCode::OK).with_body(self)
    }
}

impl<T: IntoResponse, E: IntoResponse> IntoResponse for Result<T, E> {
    fn into_response(self) -> RivexResponse {
        match self {
            Ok(val) => val.into_response(),
            Err(err) => err.into_response(),
        }
    }
}

impl<T: IntoResponse> IntoResponse for (StatusCode, T) {
    fn into_response(self) -> RivexResponse {
        let mut resp = self.1.into_response();
        resp.status = self.0;
        resp
    }
}

impl<T: IntoResponse> IntoResponse for (StatusCode, HeaderMap, T) {
    fn into_response(self) -> RivexResponse {
        let (status, headers, body) = self;
        let mut resp = body.into_response();
        resp.status = status;
        resp.headers.extend(headers);
        resp
    }
}
