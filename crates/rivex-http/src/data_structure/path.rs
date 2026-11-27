//! HTTP path parameter data structure.

use crate::abstraction::HTTPTrait;
use crate::data_structure::abstraction::{DataStructureBuilderTrait, HTTPDatastructureTrait};

/// HTTP path parameter (name + value, extracted from a
/// templated route such as `/users/:id`).
pub struct PathParam {
    name: String,
    value: String,
}

/// Builder for [`PathParam`].
pub struct PathParamBuilder {
    name: String,
    value: String,
}

impl HTTPTrait for PathParam {
    fn http_kind(&self) -> &'static str {
        "http_path_param"
    }
}

impl HTTPDatastructureTrait for PathParam {
    fn data_structure_kind(&self) -> &'static str {
        "path_param"
    }
}

impl PathParam {
    pub fn new(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self { name: name.into(), value: value.into() }
    }

    /// Start a new builder.
    pub fn builder() -> PathParamBuilder { PathParamBuilder::new() }

    pub fn name(&self) -> &str { &self.name }
    pub fn value(&self) -> &str { &self.value }
}

impl PathParamBuilder {
    pub fn new() -> Self { Self::default() }
    pub fn name(mut self, v: impl Into<String>) -> Self { self.name = v.into(); self }
    pub fn value(mut self, v: impl Into<String>) -> Self { self.value = v.into(); self }
}

impl Default for PathParamBuilder {
    fn default() -> Self { Self { name: String::new(), value: String::new() } }
}

impl DataStructureBuilderTrait for PathParamBuilder {
    type Output = PathParam;
    fn build(self) -> PathParam {
        PathParam { name: self.name, value: self.value }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accessors() {
        let p = PathParam::new("id", "42");
        assert_eq!(p.name(), "id");
        assert_eq!(p.value(), "42");
    }
    #[test]
    fn kinds() {
        let p = PathParam::new("a", "b");
        assert_eq!(p.http_kind(), "http_path_param");
        assert_eq!(p.data_structure_kind(), "path_param");
    }
    #[test]
    fn builder() {
        let p = PathParam::builder().name("user_id").value("7").build();
        assert_eq!(p.name(), "user_id");
        assert_eq!(p.value(), "7");
    }
}
