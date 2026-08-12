//! `Form<T>` — deserialize URL-encoded form body into a typed struct.

use rivex_http::RivexRequest;
use serde::de::DeserializeOwned;
use std::sync::Arc;
use percent_encoding::percent_decode_str;
use crate::{extract::FromRequest, rejection::Rejection};

/// Extract a URL-encoded form body.
///
/// # Example
/// ```rust,no_run
/// use serde::Deserialize;
/// use rivex_extract::extract::form::Form;
///
/// #[derive(Deserialize)]
/// struct LoginForm { username: String, password: String }
///
/// async fn login(Form(data): Form<LoginForm>) -> String {
///     format!("logging in {}", data.username)
/// }
/// ```
pub struct Form<T>(pub T);

impl<T> std::ops::Deref for Form<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target { &self.0 }
}

fn form_to_json(body: &[u8]) -> Result<serde_json::Value, String> {
    let s = std::str::from_utf8(body).map_err(|e| e.to_string())?;
    let mut map = serde_json::Map::new();
    for pair in s.split('&').filter(|s| !s.is_empty()) {
        let mut it = pair.splitn(2, '=');
        let key = it.next().unwrap_or("");
        let val = it.next().unwrap_or("");
        let key = percent_decode_str(key).decode_utf8_lossy().into_owned();
        let val = percent_decode_str(val).decode_utf8_lossy().into_owned();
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
    Ok(serde_json::Value::Object(map))
}

impl<T: DeserializeOwned + Send> FromRequest for Form<T> {
    type Rejection = Rejection;

    async fn from_request(
        req: &RivexRequest,
        _state: &Arc<dyn std::any::Any + Send + Sync>,
    ) -> Result<Self, Self::Rejection> {
        let ct = req.content_type().unwrap_or("").to_ascii_lowercase();
        if !ct.is_empty() && !ct.contains("application/x-www-form-urlencoded") {
            return Err(Rejection::form(format!(
                "expected `application/x-www-form-urlencoded`, got `{}`",
                ct
            )));
        }

        let json = form_to_json(&req.body)
            .map_err(|e| Rejection::form(format!("form body decode error: {}", e)))?;

        serde_json::from_value::<T>(json)
            .map(Form)
            .map_err(|e| Rejection::form(format!("form deserialization failed: {}", e)))
    }
}
