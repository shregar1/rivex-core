//! HTTP content negotiation data structure.
//!
//! The static parser / best-match helpers live in
//! `rivex_utility::Negotiate`. This file adds the
//! stateful data-structure form (with an `accept` string and
//! `supported` list) plus the builder pattern on top of it.

use crate::abstraction::HTTPTrait;
use crate::data_structure::abstraction::{DataStructureBuilderTrait, HTTPDatastructureTrait};
use rivex_utility::Negotiate as NegotiateUtil;

/// Content negotiation request — the client's `Accept` value
/// plus a list of supported MIME types the server can serve.
pub struct Negotiate {
    accept: String,
    supported: Vec<String>,
}

/// Builder for [`Negotiate`].
pub struct NegotiateBuilder {
    accept: String,
    supported: Vec<String>,
}

impl HTTPTrait for Negotiate {
    fn http_kind(&self) -> &'static str {
        "http_negotiate"
    }
}

impl HTTPDatastructureTrait for Negotiate {
    fn data_structure_kind(&self) -> &'static str {
        "negotiate"
    }
}

impl Negotiate {
    pub fn new(accept: impl Into<String>) -> Self {
        Self { accept: accept.into(), supported: Vec::new() }
    }

    /// Start a new builder.
    pub fn builder() -> NegotiateBuilder { NegotiateBuilder::new() }

    /// Chained setter for `supported`.
    pub fn with_supported(mut self, mimes: Vec<String>) -> Self {
        self.supported = mimes;
        self
    }

    pub fn accept(&self) -> &str { &self.accept }
    pub fn supported(&self) -> &[String] { &self.supported }

    /// Pick the highest-priority supported MIME type. Returns
    /// `None` if no overlap exists. Delegates the parsing to
    /// `rivex_utility::Negotiate`.
    pub fn best_match(&self) -> Option<String> {
        let available: Vec<&str> = self.supported.iter().map(String::as_str).collect();
        NegotiateUtil::best_match(&self.accept, &available)
    }
}

impl NegotiateBuilder {
    pub fn new() -> Self { Self::default() }
    pub fn accept(mut self, v: impl Into<String>) -> Self { self.accept = v.into(); self }
    pub fn supported(mut self, v: Vec<String>) -> Self { self.supported = v; self }
}

impl Default for NegotiateBuilder {
    fn default() -> Self { Self { accept: String::new(), supported: Vec::new() } }
}

impl DataStructureBuilderTrait for NegotiateBuilder {
    type Output = Negotiate;
    fn build(self) -> Negotiate {
        Negotiate { accept: self.accept, supported: self.supported }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn best_match_simple() {
        let n = Negotiate::new("application/json").with_supported(vec![
            "application/json".into(),
            "text/html".into(),
        ]);
        assert_eq!(n.best_match(), Some("application/json".into()));
    }
    #[test]
    fn best_match_with_q() {
        let n = Negotiate::new("text/html;q=0.5, application/json;q=1.0")
            .with_supported(vec!["text/html".into(), "application/json".into()]);
        assert_eq!(n.best_match(), Some("application/json".into()));
    }
    #[test]
    fn best_match_wildcard() {
        let n = Negotiate::new("*/*").with_supported(vec!["text/html".into()]);
        assert_eq!(n.best_match(), Some("text/html".into()));
    }
    #[test]
    fn best_match_no_overlap() {
        let n = Negotiate::new("image/png").with_supported(vec!["text/html".into()]);
        assert!(n.best_match().is_none());
    }
    #[test]
    fn kinds() {
        let n = Negotiate::new("text/html");
        assert_eq!(n.http_kind(), "http_negotiate");
        assert_eq!(n.data_structure_kind(), "negotiate");
    }
    #[test]
    fn builder() {
        let n = Negotiate::builder()
            .accept("application/json")
            .supported(vec!["application/json".into()])
            .build();
        assert_eq!(n.accept(), "application/json");
        assert_eq!(n.best_match(), Some("application/json".into()));
    }
}
