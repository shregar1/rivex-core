//! `Path<T>` — deserialize route path parameters into a typed value.

use rivex_http::RivexRequest;
use serde::de::DeserializeOwned;
use std::sync::Arc;
use crate::{extract::FromRequest, rejection::Rejection};

/// Extract typed path parameters.
///
/// # Example
/// ```rust,no_run
/// use rivex_extract::extract::path::Path;
///
/// async fn get_user(Path(id): Path<u64>) -> String {
///     format!("user {}", id)
/// }
///
/// // Multi-param — use a tuple or named struct
/// async fn get_post(Path((user_id, post_id)): Path<(u64, u64)>) -> String {
///     format!("user {} post {}", user_id, post_id)
/// }
/// ```
pub struct Path<T>(pub T);

impl<T> std::ops::Deref for Path<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target { &self.0 }
}

impl<T: DeserializeOwned + Send> FromRequest for Path<T> {
    type Rejection = Rejection;

    async fn from_request(
        req: &RivexRequest,
        _state: &Arc<dyn std::any::Any + Send + Sync>,
    ) -> Result<Self, Self::Rejection> {
        // Build a JSON object from path_params so serde can deserialize
        // into T (struct, tuple, or scalar).
        let params = &req.path_params;

        // For a single scalar (e.g. Path<u64>), try the first value directly.
        if params.len() == 1 {
            if let Some(v) = params.values().next() {
                // Try direct parse via serde_json value
                if let Ok(val) = serde_json::from_str::<T>(&format!("\"{}\"", v))
                    .or_else(|_| serde_json::from_str::<T>(v))
                {
                    return Ok(Path(val));
                }
            }
        }

        // For tuples/structs, build a JSON object keyed by param name.
        let obj = serde_json::Value::Object(
            params
                .iter()
                .map(|(k, v)| {
                    // Attempt numeric coercion first, fall back to string.
                    let json_val = v.parse::<i64>()
                        .map(serde_json::Value::from)
                        .or_else(|_| v.parse::<f64>().map(serde_json::Value::from))
                        .unwrap_or_else(|_| serde_json::Value::String(v.clone()));
                    (k.clone(), json_val)
                })
                .collect(),
        );

        serde_json::from_value::<T>(obj)
            .map(Path)
            .map_err(|e| Rejection::path(format!("path param deserialization failed: {}", e)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytes::Bytes;
    use http::{HeaderMap, Method, Uri};
    use std::collections::HashMap;

    fn req_with_params(params: HashMap<String, String>) -> RivexRequest {
        RivexRequest::new(Method::GET, "/".parse::<Uri>().unwrap(), HeaderMap::new(), Bytes::new())
            .with_path_params(params)
    }

    #[tokio::test]
    async fn single_u64() {
        let mut p = HashMap::new();
        p.insert("id".into(), "42".into());
        let req = req_with_params(p);
        let state: Arc<dyn std::any::Any + Send + Sync> = Arc::new(());
        let Path(id) = Path::<u64>::from_request(&req, &state).await.unwrap();
        assert_eq!(id, 42);
    }

    #[tokio::test]
    async fn single_string() {
        let mut p = HashMap::new();
        p.insert("slug".into(), "hello-world".into());
        let req = req_with_params(p);
        let state: Arc<dyn std::any::Any + Send + Sync> = Arc::new(());
        let Path(s) = Path::<String>::from_request(&req, &state).await.unwrap();
        assert_eq!(s, "hello-world");
    }
}
