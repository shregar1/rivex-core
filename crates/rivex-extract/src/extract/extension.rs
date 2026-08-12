//! `Extension<T>` — extract per-request extensions set by middleware.

use rivex_http::RivexRequest;
use std::sync::Arc;
use crate::{extract::FromRequest, rejection::Rejection};

/// Extract a reference/clone of a value stored in request extensions.
///
/// Extensions are typically added by middleware (e.g. `JwtClaims`, `RequestContext`).
///
/// # Example
/// ```rust,no_run
/// use rivex_extract::extract::extension::Extension;
///
/// #[derive(Clone)]
/// struct CurrentUser { id: u64 }
///
/// async fn handler(Extension(user): Extension<CurrentUser>) -> String {
///     format!("user: {}", user.id)
/// }
/// ```
pub struct Extension<T>(pub T);

impl<T> std::ops::Deref for Extension<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target { &self.0 }
}

impl<T: Clone + Send + Sync + 'static> FromRequest for Extension<T> {
    type Rejection = Rejection;

    async fn from_request(
        req: &RivexRequest,
        _state: &Arc<dyn std::any::Any + Send + Sync>,
    ) -> Result<Self, Self::Rejection> {
        req.extension::<T>()
            .cloned()
            .map(Extension)
            .ok_or_else(|| {
                Rejection::extension(format!(
                    "extension of type `{}` not found in request context",
                    std::any::type_name::<T>()
                ))
            })
    }
}
