//! HTTP URL data structure.

use crate::abstraction::HTTPTrait;
use crate::data_structure::abstraction::{DataStructureBuilderTrait, HTTPDatastructureTrait};

/// HTTP URL (scheme, host, port, path, query, fragment).
pub struct Url {
    scheme: Option<String>,
    host: Option<String>,
    port: Option<u16>,
    path: String,
    query: String,
    fragment: Option<String>,
}

impl HTTPTrait for Url {
    fn http_kind(&self) -> &'static str {
        "http_url"
    }
}

impl HTTPDatastructureTrait for Url {
    fn data_structure_kind(&self) -> &'static str {
        "url"
    }
}

impl Url {
    pub fn new() -> Self {
        Self {
            scheme: None,
            host: None,
            port: None,
            path: String::new(),
            query: String::new(),
            fragment: None,
        }
    }

    /// Start a new builder.
    pub fn builder() -> UrlBuilder { UrlBuilder::new() }

    pub fn with_scheme(mut self, s: impl Into<String>) -> Self {
        self.scheme = Some(s.into());
        self
    }
    pub fn with_host(mut self, h: impl Into<String>) -> Self {
        self.host = Some(h.into());
        self
    }
    pub fn with_port(mut self, p: u16) -> Self {
        self.port = Some(p);
        self
    }
    pub fn with_path(mut self, p: impl Into<String>) -> Self {
        self.path = p.into();
        self
    }
    pub fn with_query(mut self, q: impl Into<String>) -> Self {
        self.query = q.into();
        self
    }
    pub fn with_fragment(mut self, f: impl Into<String>) -> Self {
        self.fragment = Some(f.into());
        self
    }

    pub fn scheme(&self) -> Option<&str> { self.scheme.as_deref() }
    pub fn host(&self) -> Option<&str> { self.host.as_deref() }
    pub fn port(&self) -> Option<u16> { self.port }
    pub fn path(&self) -> &str { &self.path }
    pub fn query(&self) -> &str { &self.query }
    pub fn fragment(&self) -> Option<&str> { self.fragment.as_deref() }

    /// Render the URL back to a string.
    pub fn to_string_url(&self) -> String {
        let mut out = String::new();
        if let Some(scheme) = &self.scheme {
            out.push_str(scheme);
            out.push_str("://");
            if let Some(host) = &self.host {
                out.push_str(host);
            }
            if let Some(port) = self.port {
                out.push_str(&format!(":{port}"));
            }
        }
        if !self.path.is_empty() {
            if !self.path.starts_with('/') {
                out.push('/');
            }
            out.push_str(&self.path);
        }
        if !self.query.is_empty() {
            out.push('?');
            out.push_str(&self.query);
        }
        if let Some(fragment) = &self.fragment {
            out.push('#');
            out.push_str(fragment);
        }
        out
    }
}

/// Builder for [`Url`].
pub struct UrlBuilder {
    scheme: Option<String>,
    host: Option<String>,
    port: Option<u16>,
    path: String,
    query: String,
    fragment: Option<String>,
}

impl UrlBuilder {
    pub fn new() -> Self { Self::default() }
    pub fn scheme(mut self, s: impl Into<String>) -> Self { self.scheme = Some(s.into()); self }
    pub fn host(mut self, h: impl Into<String>) -> Self { self.host = Some(h.into()); self }
    pub fn port(mut self, p: u16) -> Self { self.port = Some(p); self }
    pub fn path(mut self, p: impl Into<String>) -> Self { self.path = p.into(); self }
    pub fn query(mut self, q: impl Into<String>) -> Self { self.query = q.into(); self }
    pub fn fragment(mut self, f: impl Into<String>) -> Self { self.fragment = Some(f.into()); self }
}

impl Default for UrlBuilder {
    fn default() -> Self {
        Self {
            scheme: None,
            host: None,
            port: None,
            path: String::new(),
            query: String::new(),
            fragment: None,
        }
    }
}

impl DataStructureBuilderTrait for UrlBuilder {
    type Output = Url;
    fn build(self) -> Url {
        Url {
            scheme: self.scheme,
            host: self.host,
            port: self.port,
            path: self.path,
            query: self.query,
            fragment: self.fragment,
        }
    }
}

impl Default for Url {
    fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn builder() {
        let u = Url::new()
            .with_scheme("https")
            .with_host("example.com")
            .with_port(8080)
            .with_path("api/users")
            .with_query("id=42")
            .with_fragment("section");
        assert_eq!(u.scheme(), Some("https"));
        assert_eq!(u.host(), Some("example.com"));
        assert_eq!(u.port(), Some(8080));
        assert_eq!(u.path(), "api/users");
        assert_eq!(u.query(), "id=42");
        assert_eq!(u.fragment(), Some("section"));
    }
    #[test]
    fn to_string_url() {
        let u = Url::new().with_scheme("https").with_host("x.com").with_path("/a");
        assert_eq!(u.to_string_url(), "https://x.com/a");
    }
    #[test]
    fn kinds() {
        let u = Url::new();
        assert_eq!(u.http_kind(), "http_url");
        assert_eq!(u.data_structure_kind(), "url");
    }
}
