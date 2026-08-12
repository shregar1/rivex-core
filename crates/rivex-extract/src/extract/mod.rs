//! `FromRequest` — the core extractor trait.

use rivex_http::RivexRequest;
use std::sync::Arc;

/// Types that can be extracted from an incoming [`RivexRequest`].
///
/// Implement this trait to create custom extractors.
///
/// # Example
/// ```rust,no_run
/// use rivex_extract::{FromRequest, Rejection};
/// use rivex_http::RivexRequest;
/// use std::sync::Arc;
///
/// struct RequestId(String);
///
/// impl FromRequest for RequestId {
///     type Rejection = Rejection;
///     async fn from_request(req: &RivexRequest, _state: &Arc<dyn std::any::Any + Send + Sync>)
///         -> Result<Self, Self::Rejection>
///     {
///         let id = req.header("x-request-id")
///             .unwrap_or("unknown")
///             .to_owned();
///         Ok(RequestId(id))
///     }
/// }
/// ```
pub trait FromRequest: Sized + Send {
    /// Returned when extraction fails.
    type Rejection: crate::response::into_response::IntoResponse + Send;

    /// Extract `Self` from the request.
    ///
    /// `state` is the application state registered with the server.
    /// Use `state.downcast_ref::<MyState>()` to access it.
    fn from_request(
        req: &RivexRequest,
        state: &Arc<dyn std::any::Any + Send + Sync>,
    ) -> impl std::future::Future<Output = Result<Self, Self::Rejection>> + Send;
}

pub mod bytes;
pub mod extension;
pub mod form;
pub mod header;
pub mod json;
pub mod path;
pub mod query;
pub mod state;
