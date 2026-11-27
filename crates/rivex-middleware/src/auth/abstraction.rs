//! Authentication trait interfaces and abstractions.

use std::collections::HashMap;

use crate::abstraction::MiddlewareTrait;
use crate::auth::jwt::JWTClaims;
use crate::request::header::ReferenceUrn;
use crate::request::{SubjectId, TenantId};
use rivex_http::Request;

/// Trait for authentication middleware components.
///
/// Each component implements its own operations as inherent methods
/// ([`JWTAuthMiddleware`] validates JWTs, [`APIKeyAuthMiddleware`]
/// checks API keys, [`BasicAuthMiddleware`] checks HTTP Basic
/// credentials) and implements this trait as a common identity marker.
///
/// [`JWTAuthMiddleware`]: super::jwt::JWTAuthMiddleware
/// [`APIKeyAuthMiddleware`]: super::api_key::APIKeyAuthMiddleware
/// [`BasicAuthMiddleware`]: super::basic::BasicAuthMiddleware
pub trait AuthMiddlewareTrait: MiddlewareTrait {
    /// Identifies the auth mechanism (jwt, api_key, basic).
    fn auth_kind(&self) -> &'static str;
}

/// Credentials presented by a client, normalised across auth
/// mechanisms so a single [`AuthVerifier`] can handle them all.
#[derive(Debug, Clone)]
pub enum Credential {
    /// Claims of a cryptographically valid JWT.
    JWT { claims: JWTClaims },
    /// Raw API key value.
    APIKey { key: String },
    /// HTTP Basic username / password pair.
    Basic {
        username: String,
        password: String,
    },
}

/// Authenticated principal returned by an [`AuthVerifier`] and stored
/// in request extensions for downstream middleware / handlers.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AuthIdentity {
    pub user_id: Option<String>,
    pub username: Option<String>,
    /// Tenant the principal belongs to; installed as a ``TenantId``
    /// request extension on success.
    pub tenant_id: Option<String>,
    /// Subject (user) identifier; installed as a ``SubjectId``
    /// request extension on success.
    pub subject_id: Option<String>,
    /// Reference URN (e.g. billing / idempotency reference); installed
    /// as a ``ReferenceUrn`` request extension on success.
    pub reference_urn: Option<String>,
    pub roles: Vec<String>,
    pub extra: HashMap<String, serde_json::Value>,
}

impl AuthIdentity {
    /// Inject identity-derived values into the request state: the full
    /// identity plus typed ``TenantId`` / ``SubjectId`` / ``ReferenceUrn``
    /// extensions whenever the corresponding fields are present.
    pub fn install(&self, request: &mut Request) {
        request.set_extension(self.clone());
        if let Some(tenant_id) = &self.tenant_id {
            request.set_extension(TenantId(tenant_id.clone()));
        }
        if let Some(subject_id) = &self.subject_id {
            request.set_extension(SubjectId(subject_id.clone()));
        }
        if let Some(reference_urn) = &self.reference_urn {
            request.set_extension(ReferenceUrn(reference_urn.clone()));
        }
    }
}

/// Backing-store abstraction for credential verification and
/// credential lifecycle actions. Inject your database-backed
/// implementation into any auth middleware with
/// `with_verifier(Arc<dyn AuthVerifier>)`.
///
/// # Example
/// ```rust,no_run
/// use rivex_middleware::auth::{AuthIdentity, AuthVerifier, Credential};
///
/// struct DbVerifier;
///
/// impl AuthVerifier for DbVerifier {
///     fn verify(&self, credential: &Credential) -> Option<AuthIdentity> {
///         // SELECT id, roles FROM users JOIN credentials ...
///         match credential {
///             Credential::APIKey { key } if key == "sk-live" => {
///                 Some(AuthIdentity {
///                     user_id: Some("42".into()),
///                     username: Some("alice".into()),
///                     roles: vec!["admin".into()],
///                     ..Default::default()
///                 })
///             }
///             _ => None,
///         }
///     }
/// }
/// ```
pub trait AuthVerifier: Send + Sync {
    /// Verify presented credentials against the backing store and
    /// return the authenticated principal. `None` rejects the request.
    fn verify(&self, credential: &Credential) -> Option<AuthIdentity>;

    /// Create or update a principal's credentials in the backing store.
    fn set_credential(
        &self,
        _identity: &AuthIdentity,
        _credential: &Credential,
    ) -> Result<(), String> {
        Err("Credential actions are not implemented".to_string())
    }

    /// Disable / revoke a principal in the backing store.
    fn revoke(&self, _user_id: &str) -> Result<(), String> {
        Err("Credential actions are not implemented".to_string())
    }
}