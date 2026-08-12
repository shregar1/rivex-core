use rivex_extract::prelude::*;
use rivex_macros::IntoResponse;
use rivex_http::StatusCode;

#[derive(Debug, IntoResponse)]
pub enum CustomError {
    #[status(404)]
    UserNotFound,
    #[status(409)]
    DuplicateField(String),
    #[status(422)]
    InvalidData { field: String, msg: String },
}

#[derive(Debug, IntoResponse)]
pub struct SimpleError;

#[test]
fn test_custom_error_into_response() {
    let err = CustomError::UserNotFound;
    let resp = err.into_response();
    assert_eq!(resp.status, StatusCode::NOT_FOUND);

    let err2 = CustomError::DuplicateField("email".into());
    let resp2 = err2.into_response();
    assert_eq!(resp2.status, StatusCode::CONFLICT);

    let err3 = SimpleError;
    let resp3 = err3.into_response();
    assert_eq!(resp3.status, StatusCode::INTERNAL_SERVER_ERROR);
}
