//! Subject identifier extension.

/// Subject (user) identifier of the authenticated principal, installed
/// from the verified auth identity. Absent for anonymous requests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubjectId(pub String);
