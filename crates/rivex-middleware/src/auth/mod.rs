//! Authentication middleware: JWT bearer tokens, API keys and
//! HTTP Basic credentials.
//!
//! One file per auth mechanism. Each middleware owns exactly one
//! mechanism, validates the inbound credentials and installs a typed
//! identity extension (``JWTClaims``, ``APIKey``, ``BasicAuthIdentity``)
//! for downstream layers.

pub mod abstraction;
pub mod api_key;
pub mod basic;
pub mod jwt;

pub use abstraction::{
    AuthIdentity, AuthMiddlewareTrait, AuthVerifier, Credential,
};
pub use api_key::{APIKey, APIKeyAuthConfig, APIKeyAuthMiddleware};
pub use basic::{BasicAuthConfig, BasicAuthIdentity, BasicAuthMiddleware};
pub use jwt::{JWTAuthConfig, JWTAuthMiddleware, JWTClaims};
