//! HTTP outgoing multipart form data structure.

use crate::abstraction::HTTPTrait;
use crate::data_structure::abstraction::{DataStructureBuilderTrait, HTTPDatastructureTrait};
use super::abstraction::MultipartTrait;

/// One part of an outgoing `multipart/form-data` body — either
/// a text field or a file upload.
pub enum OutgoingPart {
    Text { name: String, value: String },
    File { name: String, filename: String, content_type: String, body: Vec<u8> },
}

impl OutgoingPart {
    pub fn text(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self::Text { name: name.into(), value: value.into() }
    }
    pub fn file(
        name: impl Into<String>,
        filename: impl Into<String>,
        content_type: impl Into<String>,
        body: impl Into<Vec<u8>>,
    ) -> Self {
        Self::File {
            name: name.into(),
            filename: filename.into(),
            content_type: content_type.into(),
            body: body.into(),
        }
    }
    pub fn name(&self) -> &str {
        match self {
            Self::Text { name, .. } | Self::File { name, .. } => name,
        }
    }
}

/// Outgoing multipart form — a sequence of [`OutgoingPart`]s.
pub struct OutgoingMultipart {
    parts: Vec<OutgoingPart>,
    boundary: String,
}

/// Standard alias: the historical name `Multipart` is preserved.
pub type Multipart = OutgoingMultipart;

impl HTTPTrait for OutgoingMultipart {
    fn http_kind(&self) -> &'static str {
        "http_multipart"
    }
}

impl MultipartTrait for OutgoingMultipart {
    fn multipart_side(&self) -> &'static str {
        "outgoing"
    }
}

impl HTTPDatastructureTrait for OutgoingMultipart {
    fn data_structure_kind(&self) -> &'static str {
        "multipart"
    }
}

impl OutgoingMultipart {
    pub fn new(boundary: impl Into<String>) -> Self {
        Self { parts: Vec::new(), boundary: boundary.into() }
    }

    /// Start a new builder.
    pub fn builder() -> OutgoingMultipartBuilder { OutgoingMultipartBuilder::new() }

    pub fn add_part(mut self, part: OutgoingPart) -> Self {
        self.parts.push(part);
        self
    }

    pub fn add_text(self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.add_part(OutgoingPart::text(name, value))
    }

    pub fn add_file(
        self,
        name: impl Into<String>,
        filename: impl Into<String>,
        content_type: impl Into<String>,
        body: impl Into<Vec<u8>>,
    ) -> Self {
        self.add_part(OutgoingPart::file(name, filename, content_type, body))
    }

    pub fn parts(&self) -> &[OutgoingPart] { &self.parts }
    pub fn boundary(&self) -> &str { &self.boundary }
}

/// Builder for [`OutgoingMultipart`].
pub struct OutgoingMultipartBuilder {
    boundary: String,
    parts: Vec<OutgoingPart>,
}

impl OutgoingMultipartBuilder {
    pub fn new() -> Self { Self { boundary: String::new(), parts: Vec::new() } }
    pub fn boundary(mut self, b: impl Into<String>) -> Self { self.boundary = b.into(); self }
    pub fn part(mut self, p: OutgoingPart) -> Self { self.parts.push(p); self }
    pub fn text(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.parts.push(OutgoingPart::text(name, value));
        self
    }
    pub fn file(
        mut self,
        name: impl Into<String>,
        filename: impl Into<String>,
        content_type: impl Into<String>,
        body: impl Into<Vec<u8>>,
    ) -> Self {
        self.parts.push(OutgoingPart::file(name, filename, content_type, body));
        self
    }
}

impl Default for OutgoingMultipartBuilder {
    fn default() -> Self { Self::new() }
}

impl DataStructureBuilderTrait for OutgoingMultipartBuilder {
    type Output = OutgoingMultipart;
    fn build(self) -> OutgoingMultipart {
        OutgoingMultipart { parts: self.parts, boundary: self.boundary }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn add_parts() {
        let m = OutgoingMultipart::new("X-BOUNDARY")
            .add_text("name", "alice")
            .add_file("avatar", "a.png", "image/png", b"\x89PNG".to_vec());
        assert_eq!(m.parts().len(), 2);
        assert_eq!(m.parts()[0].name(), "name");
        assert_eq!(m.parts()[1].name(), "avatar");
        assert_eq!(m.boundary(), "X-BOUNDARY");
    }
    #[test]
    fn kinds() {
        let m = OutgoingMultipart::new("X");
        assert_eq!(m.http_kind(), "http_multipart");
        assert_eq!(m.multipart_side(), "outgoing");
        assert_eq!(m.data_structure_kind(), "multipart");
    }
    #[test]
    fn builder() {
        let m = OutgoingMultipart::builder()
            .boundary("X-B")
            .text("k", "v")
            .build();
        assert_eq!(m.boundary(), "X-B");
        assert_eq!(m.parts().len(), 1);
        assert_eq!(m.parts()[0].name(), "k");
    }
}
