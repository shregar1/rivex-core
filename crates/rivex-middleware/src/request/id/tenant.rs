//! Tenant identifier extension.

/// Tenant the authenticated principal belongs to, installed from the
/// verified auth identity. Absent for requests with no tenant binding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TenantId(pub String);
