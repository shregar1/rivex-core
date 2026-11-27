//! HTTP body data structure.

use crate::abstraction::HTTPTrait;
use crate::data_structure::abstraction::{DataStructureBuilderTrait, HTTPDatastructureTrait};

/// HTTP request/response body (owned bytes + optional
/// content type).
pub struct Body {
    bytes: Vec<u8>,
    content_type: Option<String>,
}

/// Builder for [`Body`].
pub struct BodyBuilder {
    bytes: Vec<u8>,
    content_type: Option<String>,
}

impl HTTPTrait for Body {
    fn http_kind(&self) -> &'static str {
        "http_body"
    }
}

impl HTTPDatastructureTrait for Body {
    fn data_structure_kind(&self) -> &'static str {
        "body"
    }
}

impl Body {
    pub const EMPTY: Body = Body { bytes: Vec::new(), content_type: None };

    pub fn from_bytes(bytes: impl Into<Vec<u8>>) -> Self {
        Self { bytes: bytes.into(), content_type: None }
    }

    pub fn with_content_type(mut self, ct: impl Into<String>) -> Self {
        self.content_type = Some(ct.into());
        self
    }

    /// Start a new builder.
    pub fn builder() -> BodyBuilder {
        BodyBuilder::new()
    }

    pub fn as_bytes(&self) -> &[u8] { &self.bytes }
    pub fn len(&self) -> usize { self.bytes.len() }
    pub fn is_empty(&self) -> bool { self.bytes.is_empty() }
    pub fn content_type(&self) -> Option<&str> { self.content_type.as_deref() }
}

impl BodyBuilder {
    pub fn new() -> Self { Self::default() }
    pub fn bytes(mut self, v: impl Into<Vec<u8>>) -> Self { self.bytes = v.into(); self }
    pub fn content_type(mut self, v: impl Into<String>) -> Self { self.content_type = Some(v.into()); self }
}

impl Default for BodyBuilder {
    fn default() -> Self {
        Self { bytes: Vec::new(), content_type: None }
    }
}

impl DataStructureBuilderTrait for BodyBuilder {
    type Output = Body;
    fn build(self) -> Body {
        Body { bytes: self.bytes, content_type: self.content_type }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty() {
        let b = Body::EMPTY;
        assert_eq!(b.len(), 0);
        assert!(b.is_empty());
    }
    #[test]
    fn from_bytes() {
        let b = Body::from_bytes(b"hi".to_vec());
        assert_eq!(b.len(), 2);
        assert_eq!(b.as_bytes(), b"hi");
    }
    #[test]
    fn content_type() {
        let b = Body::from_bytes(b"{}".to_vec()).with_content_type("application/json");
        assert_eq!(b.content_type(), Some("application/json"));
    }
    #[test]
    fn kinds() {
        let b = Body::from_bytes(b"x".to_vec());
        assert_eq!(b.http_kind(), "http_body");
        assert_eq!(b.data_structure_kind(), "body");
    }
    #[test]
    fn builder() {
        let b = Body::builder()
            .bytes(b"abc".to_vec())
            .content_type("text/plain")
            .build();
        assert_eq!(b.as_bytes(), b"abc");
        assert_eq!(b.content_type(), Some("text/plain"));
    }
}
