//! `Query<T>` — deserialize query string parameters into a typed struct.

use rivex_http::RivexRequest;
use serde::de::DeserializeOwned;
use std::sync::Arc;
use crate::{extract::FromRequest, rejection::Rejection};
use percent_encoding::percent_decode_str;

/// Extract typed query parameters.
///
/// # Example
/// ```rust,no_run
/// use serde::Deserialize;
/// use rivex_extract::extract::query::Query;
///
/// #[derive(Deserialize)]
/// struct SearchParams {
///     q: String,
///     limit: Option<u32>,
///     offset: Option<u32>,
/// }
///
/// async fn search(Query(params): Query<SearchParams>) -> String {
///     format!("search: {} limit={:?}", params.q, params.limit)
/// }
/// ```
pub struct Query<T>(pub T);

impl<T> std::ops::Deref for Query<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target { &self.0 }
}

/// Parse `key=value&key2=value2` into a `serde_json::Value::Object`.
/// Handles percent-encoding and repeated keys (last value wins).
fn query_to_json(qs: &str) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for pair in qs.split('&').filter(|s| !s.is_empty()) {
        let mut it = pair.splitn(2, '=');
        let key = it.next().unwrap_or("");
        let val = it.next().unwrap_or("");
        let key = percent_decode_str(key).decode_utf8_lossy().into_owned();
        let val = percent_decode_str(val).decode_utf8_lossy().into_owned();
        // Attempt numeric coercion
        let json_val = val.parse::<i64>()
            .map(serde_json::Value::from)
            .or_else(|_| val.parse::<f64>().map(serde_json::Value::from))
            .or_else(|_| match val.as_str() {
                "true"  => Ok(serde_json::Value::Bool(true)),
                "false" => Ok(serde_json::Value::Bool(false)),
                _       => Err(()),
            })
            .unwrap_or_else(|_| serde_json::Value::String(val));
        map.insert(key, json_val);
    }
    serde_json::Value::Object(map)
}

impl<T: DeserializeOwned + Send> FromRequest for Query<T> {
    type Rejection = Rejection;

    async fn from_request(
        req: &RivexRequest,
        _state: &Arc<dyn std::any::Any + Send + Sync>,
    ) -> Result<Self, Self::Rejection> {
        let qs = req.query_string();
        let json = query_to_json(qs);
        serde_json::from_value::<T>(json)
            .map(Query)
            .map_err(|e| Rejection::query(format!("query deserialization failed: {}", e)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytes::Bytes;
    use http::{HeaderMap, Method, Uri};
    use serde::Deserialize;

    fn req(uri: &str) -> RivexRequest {
        RivexRequest::new(Method::GET, uri.parse::<Uri>().unwrap(), HeaderMap::new(), Bytes::new())
    }

    #[derive(Deserialize, Debug, PartialEq)]
    struct Params { q: String, limit: Option<u32> }

    #[tokio::test]
    async fn parses_query() {
        let r = req("/search?q=rust&limit=10");
        let state: Arc<dyn std::any::Any + Send + Sync> = Arc::new(());
        let Query(p) = Query::<Params>::from_request(&r, &state).await.unwrap();
        assert_eq!(p.q, "rust");
        assert_eq!(p.limit, Some(10));
    }

    #[tokio::test]
    async fn empty_query_optional_fields() {
        let r = req("/search?q=hello");
        let state: Arc<dyn std::any::Any + Send + Sync> = Arc::new(());
        let Query(p) = Query::<Params>::from_request(&r, &state).await.unwrap();
        assert_eq!(p.q, "hello");
        assert_eq!(p.limit, None);
    }
}
