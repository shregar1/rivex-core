//! `Json<T>` — deserialize the request body as JSON.

use rivex_http::RivexRequest;
use serde::de::DeserializeOwned;
use std::sync::Arc;
use crate::{extract::FromRequest, rejection::Rejection};

/// Extract a JSON request body.
///
/// Returns `422 Unprocessable Entity` if the body is not valid JSON
/// or does not match `T`.
///
/// # Example
/// ```rust,no_run
/// use serde::Deserialize;
/// use rivex_extract::extract::json::Json;
///
/// #[derive(Deserialize)]
/// struct CreateUser { name: String, email: String }
///
/// async fn create_user(Json(body): Json<CreateUser>) -> String {
///     format!("creating user {}", body.name)
/// }
/// ```
pub struct Json<T>(pub T);

impl<T> std::ops::Deref for Json<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target { &self.0 }
}

impl<T: DeserializeOwned + Send> FromRequest for Json<T> {
    type Rejection = Rejection;

    async fn from_request(
        req: &RivexRequest,
        _state: &Arc<dyn std::any::Any + Send + Sync>,
    ) -> Result<Self, Self::Rejection> {
        // Validate Content-Type
        let ct = req.content_type().unwrap_or("").to_ascii_lowercase();
        if !ct.is_empty() && !ct.contains("application/json") && !ct.contains("text/json") {
            return Err(Rejection::json(format!(
                "expected `application/json`, got `{}`",
                ct
            )));
        }

        if req.body.is_empty() {
            return Err(Rejection::json("request body is empty".to_string()));
        }

        serde_json::from_slice::<T>(&req.body)
            .map(Json)
            .map_err(|e| Rejection::json(format!("JSON deserialization failed: {}", e)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytes::Bytes;
    use http::{HeaderMap, HeaderValue, Method, Uri};
    use serde::Deserialize;

    #[derive(Deserialize, Debug, PartialEq)]
    struct Body { name: String }

    fn req(body: &str) -> RivexRequest {
        let mut h = HeaderMap::new();
        h.insert(http::header::CONTENT_TYPE, HeaderValue::from_static("application/json"));
        RivexRequest::new(Method::POST, "/".parse::<Uri>().unwrap(), h, Bytes::copy_from_slice(body.as_bytes()))
    }

    #[tokio::test]
    async fn parses_json() {
        let r = req(r#"{"name":"Alice"}"#);
        let state: Arc<dyn std::any::Any + Send + Sync> = Arc::new(());
        let Json(b) = Json::<Body>::from_request(&r, &state).await.unwrap();
        assert_eq!(b.name, "Alice");
    }

    #[tokio::test]
    async fn rejects_bad_json() {
        let r = req("not-json");
        let state: Arc<dyn std::any::Any + Send + Sync> = Arc::new(());
        assert!(Json::<Body>::from_request(&r, &state).await.is_err());
    }
}
