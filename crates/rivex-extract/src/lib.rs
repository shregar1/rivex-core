//! # rivex-extract
//!
//! Typed extractors, `IntoResponse`, and the ergonomic `Handler` trait for Rivex.
//!
//! ## Quick-start
//!
//! ```rust,no_run
//! use rivex_extract::prelude::*;
//! use serde::{Deserialize, Serialize};
//!
//! #[derive(Serialize, Deserialize)]
//! struct User { id: u64, name: String }
//!
//! async fn get_user(Path(id): Path<u64>) -> Json<User> {
//!     Json(User { id, name: "Alice".into() })
//! }
//! ```

pub mod app;
pub mod error;
pub mod extract;
pub mod handler;
pub mod rejection;
pub mod response;
pub mod test_client;
pub mod validation;

pub use app::App;
pub use error::ApiError;
pub use test_client::{TestClient, TestResponse};
pub use validation::{Validate, ValidatedJson};

pub use extract::{
    bytes::RawBody,
    extension::Extension,
    form::Form,
    header::TypedHeader,
    json::Json,
    path::Path,
    query::Query,
    state::State,
    FromRequest,
};
pub use handler::{ErasedHandler, Handler, IntoHandlerFn};
pub use rejection::{Rejection, RejectionKind};
pub use response::{
    into_response::IntoResponse,
    json::{Html, Json as JsonResponse, Redirect, StatusResponse},
};

/// A convenient glob import for handler authors.
pub mod prelude {
    pub use crate::extract::{
        bytes::RawBody,
        extension::Extension,
        form::Form,
        json::Json,
        path::Path,
        query::Query,
        state::State,
        FromRequest,
    };
    pub use crate::response::into_response::IntoResponse;
    pub use crate::response::json::{Html, Json as JsonResponse, Redirect, StatusResponse};
    pub use crate::app::App;
    pub use crate::error::ApiError;
    pub use crate::rejection::Rejection;
    pub use crate::validation::{Validate, ValidatedJson};
    pub use rivex_http::{RivexRequest, RivexResponse, StatusCode};
}
