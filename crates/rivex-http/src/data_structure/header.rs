//! HTTP header data structure.

use crate::abstraction::HTTPTrait;
use crate::data_structure::abstraction::{DataStructureBuilderTrait, HTTPDatastructureTrait};

/// HTTP header (name + value).
pub struct Header {
    name: String,
    value: String,
}

/// Builder for [`Header`].
pub struct HeaderBuilder {
    name: String,
    value: String,
}

impl HTTPTrait for Header {
    fn http_kind(&self) -> &'static str {
        "http_header"
    }
}

impl HTTPDatastructureTrait for Header {
    fn data_structure_kind(&self) -> &'static str {
        "header"
    }
}

impl Header {
    pub fn new(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self { name: name.into(), value: value.into() }
    }

    /// Start a new builder.
    pub fn builder() -> HeaderBuilder {
        HeaderBuilder { name: String::new(), value: String::new() }
    }

    pub fn name(&self) -> &str { &self.name }
    pub fn value(&self) -> &str { &self.value }
}

impl HeaderBuilder {
    pub fn new() -> Self { Self::default() }
    pub fn name(mut self, n: impl Into<String>) -> Self { self.name = n.into(); self }
    pub fn value(mut self, v: impl Into<String>) -> Self { self.value = v.into(); self }
}

impl Default for HeaderBuilder {
    fn default() -> Self { Self { name: String::new(), value: String::new() } }
}

impl DataStructureBuilderTrait for HeaderBuilder {
    type Output = Header;
    fn build(self) -> Header {
        Header { name: self.name, value: self.value }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accessors() {
        let h = Header::new("authorization", "Bearer xyz");
        assert_eq!(h.name(), "authorization");
        assert_eq!(h.value(), "Bearer xyz");
    }
    #[test]
    fn kinds() {
        let h = Header::new("a", "b");
        assert_eq!(h.http_kind(), "http_header");
        assert_eq!(h.data_structure_kind(), "header");
    }
    #[test]
    fn builder() {
        let h = Header::builder().name("x-trace").value("abc").build();
        assert_eq!(h.name(), "x-trace");
        assert_eq!(h.value(), "abc");
    }
}
