//! `State<T>` — access shared application state from handlers.

use rivex_http::RivexRequest;
use std::sync::Arc;
use crate::{extract::FromRequest, rejection::Rejection};

/// Extract a clone of the shared application state.
///
/// Register state with [`App::with_state`].
///
/// # Example
/// ```rust,no_run
/// use rivex_extract::extract::state::State;
/// use std::sync::Arc;
///
/// #[derive(Clone)]
/// struct AppState { db_url: String }
///
/// async fn handler(State(state): State<AppState>) -> String {
///     state.db_url.clone()
/// }
/// ```
pub struct State<T>(pub T);

impl<T> std::ops::Deref for State<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target { &self.0 }
}

impl<T: Clone + Send + Sync + 'static> FromRequest for State<T> {
    type Rejection = Rejection;

    async fn from_request(
        _req: &RivexRequest,
        state: &Arc<dyn std::any::Any + Send + Sync>,
    ) -> Result<Self, Self::Rejection> {
        state
            .downcast_ref::<T>()
            .cloned()
            .map(State)
            .ok_or_else(|| {
                Rejection::state(format!(
                    "state type `{}` not registered with the server",
                    std::any::type_name::<T>()
                ))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytes::Bytes;
    use http::{HeaderMap, Method, Uri};

    #[derive(Clone, Debug, PartialEq)]
    struct MyState { value: u32 }

    #[tokio::test]
    async fn extracts_state() {
        let req = RivexRequest::new(Method::GET, "/".parse::<Uri>().unwrap(), HeaderMap::new(), Bytes::new());
        let state: Arc<dyn std::any::Any + Send + Sync> = Arc::new(MyState { value: 42 });
        let State(s) = State::<MyState>::from_request(&req, &state).await.unwrap();
        assert_eq!(s.value, 42);
    }

    #[tokio::test]
    async fn wrong_state_type_rejected() {
        let req = RivexRequest::new(Method::GET, "/".parse::<Uri>().unwrap(), HeaderMap::new(), Bytes::new());
        let state: Arc<dyn std::any::Any + Send + Sync> = Arc::new(String::from("not MyState"));
        assert!(State::<MyState>::from_request(&req, &state).await.is_err());
    }
}
