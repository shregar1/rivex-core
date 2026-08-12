//! `Validate` trait and `ValidatedJson<T>` extractor.

use rivex_http::RivexRequest;
use serde::de::DeserializeOwned;
use std::sync::Arc;
use crate::{extract::FromRequest, rejection::Rejection};

/// Trait for types that can validate their own state after deserialization.
pub trait Validate {
    /// Returns `Ok(())` if valid, or `Err(Vec<String>)` containing error messages if invalid.
    fn validate(&self) -> Result<(), Vec<String>>;
}

/// Extractor that deserializes JSON and automatically runs `.validate()`.
///
/// Returns `422 Unprocessable Entity` if deserialization or validation fails.
///
/// # Example
/// ```rust,no_run
/// use serde::Deserialize;
/// use rivex_extract::validation::{Validate, ValidatedJson};
///
/// #[derive(Deserialize)]
/// struct CreateUser {
///     email: String,
/// }

/// impl Validate for CreateUser {
///     fn validate(&self) -> Result<(), Vec<String>> {
///         if !self.email.contains('@') {
///             return Err(vec!["invalid email format".into()]);
///         }
///         Ok(())
///     }
/// }
///
/// async fn create_user(ValidatedJson(body): ValidatedJson<CreateUser>) -> String {
///     format!("created {}", body.email)
/// }
/// ```
pub struct ValidatedJson<T>(pub T);

impl<T> std::ops::Deref for ValidatedJson<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T: DeserializeOwned + Validate + Send> FromRequest for ValidatedJson<T> {
    type Rejection = Rejection;

    async fn from_request(
        req: &RivexRequest,
        _state: &Arc<dyn std::any::Any + Send + Sync>,
    ) -> Result<Self, Self::Rejection> {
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

        let val: T = serde_json::from_slice(&req.body)
            .map_err(|e| Rejection::json(format!("JSON deserialization failed: {}", e)))?;

        val.validate()
            .map_err(|errs| Rejection::json(format!("validation failed: {}", errs.join("; "))))?;

        Ok(ValidatedJson(val))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytes::Bytes;
    use http::{HeaderMap, HeaderValue, Method, Uri};
    use serde::Deserialize;

    #[derive(Deserialize)]
    struct User {
        age: u8,
    }

    impl Validate for User {
        fn validate(&self) -> Result<(), Vec<String>> {
            if self.age < 18 {
                return Err(vec!["must be at least 18 years old".into()]);
            }
            Ok(())
        }
    }

    fn req(body: &str) -> RivexRequest {
        let mut h = HeaderMap::new();
        h.insert(
            http::header::CONTENT_TYPE,
            HeaderValue::from_static("application/json"),
        );
        RivexRequest::new(
            Method::POST,
            "/".parse::<Uri>().unwrap(),
            h,
            Bytes::copy_from_slice(body.as_bytes()),
        )
    }

    #[tokio::test]
    async fn valid_payload_passes() {
        let r = req(r#"{"age": 20}"#);
        let state: Arc<dyn std::any::Any + Send + Sync> = Arc::new(());
        let ValidatedJson(u) = ValidatedJson::<User>::from_request(&r, &state).await.unwrap();
        assert_eq!(u.age, 20);
    }

    #[tokio::test]
    async fn invalid_payload_rejected() {
        let r = req(r#"{"age": 15}"#);
        let state: Arc<dyn std::any::Any + Send + Sync> = Arc::new(());
        assert!(ValidatedJson::<User>::from_request(&r, &state).await.is_err());
    }
}
