//! Raw body bytes extractor.

use rivex_http::RivexRequest;
use std::sync::Arc;
use crate::{extract::FromRequest, rejection::Rejection};

/// Extract raw request body bytes.
///
/// # Example
/// ```rust,no_run
/// use rivex_extract::extract::bytes::RawBody;
///
/// async fn raw_handler(RawBody(bytes): RawBody) -> String {
///     format!("received {} bytes", bytes.len())
/// }
/// ```
pub struct RawBody(pub bytes::Bytes);

impl std::ops::Deref for RawBody {
    type Target = bytes::Bytes;
    fn deref(&self) -> &Self::Target { &self.0 }
}

impl FromRequest for RawBody {
    type Rejection = Rejection;

    async fn from_request(
        req: &RivexRequest,
        _state: &Arc<dyn std::any::Any + Send + Sync>,
    ) -> Result<Self, Self::Rejection> {
        Ok(RawBody(req.body.clone()))
    }
}
