//! HTTP query parameter data structure.

use crate::abstraction::HTTPTrait;
use crate::data_structure::abstraction::{DataStructureBuilderTrait, HTTPDatastructureTrait};

/// HTTP query parameter (name + value).
pub struct QueryParam {
    name: String,
    value: String,
}

/// Builder for [`QueryParam`].
pub struct QueryParamBuilder {
    name: String,
    value: String,
}

impl HTTPTrait for QueryParam {
    fn http_kind(&self) -> &'static str {
        "http_query_param"
    }
}

impl HTTPDatastructureTrait for QueryParam {
    fn data_structure_kind(&self) -> &'static str {
        "query_param"
    }
}

impl QueryParam {
    pub fn new(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self { name: name.into(), value: value.into() }
    }

    /// Start a new builder.
    pub fn builder() -> QueryParamBuilder { QueryParamBuilder::new() }

    pub fn name(&self) -> &str { &self.name }
    pub fn value(&self) -> &str { &self.value }
}

impl QueryParamBuilder {
    pub fn new() -> Self { Self::default() }
    pub fn name(mut self, v: impl Into<String>) -> Self { self.name = v.into(); self }
    pub fn value(mut self, v: impl Into<String>) -> Self { self.value = v.into(); self }
}

impl Default for QueryParamBuilder {
    fn default() -> Self { Self { name: String::new(), value: String::new() } }
}

impl DataStructureBuilderTrait for QueryParamBuilder {
    type Output = QueryParam;
    fn build(self) -> QueryParam {
        QueryParam { name: self.name, value: self.value }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accessors() {
        let q = QueryParam::new("page", "2");
        assert_eq!(q.name(), "page");
        assert_eq!(q.value(), "2");
    }
    #[test]
    fn kinds() {
        let q = QueryParam::new("a", "b");
        assert_eq!(q.http_kind(), "http_query_param");
        assert_eq!(q.data_structure_kind(), "query_param");
    }
    #[test]
    fn builder() {
        let q = QueryParam::builder().name("limit").value("10").build();
        assert_eq!(q.name(), "limit");
        assert_eq!(q.value(), "10");
    }
}
