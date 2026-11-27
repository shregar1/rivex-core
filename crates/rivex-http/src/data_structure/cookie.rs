use crate::abstraction::HTTPTrait;
use crate::data_structure::abstraction::{DataStructureBuilderTrait, HTTPDatastructureTrait};

/// HTTP cookie builder.
pub struct Cookie {
    name: String,
    value: String,
    max_age: Option<i64>,
    expires: Option<i64>,
    path: Option<String>,
    domain: Option<String>,
    secure: bool,
    http_only: bool,
    same_site: Option<String>,
}

impl HTTPTrait for Cookie {
    fn http_kind(&self) -> &'static str {
        "http_cookie"
    }
}

impl HTTPDatastructureTrait for Cookie {
    fn data_structure_kind(&self) -> &'static str {
        "cookie"
    }
}

impl Cookie {
    pub fn new(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            value: value.into(),
            max_age: None,
            expires: None,
            path: None,
            domain: None,
            secure: false,
            http_only: false,
            same_site: None,
        }
    }

    /// Start a new builder.
    pub fn builder() -> CookieBuilder { CookieBuilder::empty() }

    pub fn max_age(mut self, seconds: i64) -> Self {
        self.max_age = Some(seconds);
        self
    }

    pub fn expires(mut self, seconds: i64) -> Self {
        self.expires = Some(seconds);
        self
    }

    pub fn path(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }

    pub fn domain(mut self, domain: impl Into<String>) -> Self {
        self.domain = Some(domain.into());
        self
    }

    pub fn secure(mut self) -> Self {
        self.secure = true;
        self
    }

    pub fn http_only(mut self) -> Self {
        self.http_only = true;
        self
    }

    pub fn same_site(mut self, policy: impl Into<String>) -> Self {
        self.same_site = Some(policy.into());
        self
    }

    pub fn build(&self) -> String {
        let mut parts = vec![format!("{}={}", self.name, self.value)];

        if let Some(max_age) = self.max_age {
            parts.push(format!("Max-Age={}", max_age));
        }
        if let Some(expires) = self.expires {
            parts.push(format!("Expires={}", expires));
        }
        if let Some(ref path) = self.path {
            parts.push(format!("Path={}", path));
        }
        if let Some(ref domain) = self.domain {
            parts.push(format!("Domain={}", domain));
        }
        if self.secure {
            parts.push("Secure".to_string());
        }
        if self.http_only {
            parts.push("HTTPOnly".to_string());
        }
        if let Some(ref same_site) = self.same_site {
            parts.push(format!("SameSite={}", same_site));
        }

        parts.join("; ")
    }

    /// Build a delete cookie (Max-Age=0, empty value).
    pub fn delete(name: impl Into<String>) -> Self {
        Self::new(name, "").max_age(0).path("/")
    }
}

/// Builder for [`Cookie`].
pub struct CookieBuilder {
    cookie: Cookie,
}

impl CookieBuilder {
    /// Start a fresh builder with `name` and `value` pre-filled.
    pub fn new(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self { cookie: Cookie::new(name, value) }
    }
    /// Start a fresh builder with no pre-filled values.
    pub fn empty() -> Self {
        Self { cookie: Cookie::new("", "") }
    }
    pub fn name(mut self, v: impl Into<String>) -> Self { self.cookie.name = v.into(); self }
    pub fn value(mut self, v: impl Into<String>) -> Self { self.cookie.value = v.into(); self }
    pub fn max_age(mut self, secs: i64) -> Self { self.cookie.max_age = Some(secs); self }
    pub fn expires(mut self, secs: i64) -> Self { self.cookie.expires = Some(secs); self }
    pub fn path(mut self, p: impl Into<String>) -> Self { self.cookie.path = Some(p.into()); self }
    pub fn domain(mut self, d: impl Into<String>) -> Self { self.cookie.domain = Some(d.into()); self }
    pub fn secure(mut self) -> Self { self.cookie.secure = true; self }
    pub fn http_only(mut self) -> Self { self.cookie.http_only = true; self }
    pub fn same_site(mut self, p: impl Into<String>) -> Self { self.cookie.same_site = Some(p.into()); self }
    /// Build a delete cookie preset.
    pub fn delete(name: impl Into<String>) -> Self {
        Self::new(name, "").max_age(0).path("/")
    }
}

impl DataStructureBuilderTrait for CookieBuilder {
    type Output = Cookie;
    fn build(self) -> Cookie { self.cookie }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_set_cookie_basic() {
        let cookie = Cookie::new("session", "abc").build();
        assert_eq!(cookie, "session=abc");
    }

    #[test]
    fn test_set_cookie_full() {
        let cookie = Cookie::new("session", "abc")
            .max_age(3600)
            .path("/")
            .domain("example.com")
            .secure()
            .http_only()
            .same_site("Lax")
            .build();
        assert!(cookie.contains("session=abc"));
        assert!(cookie.contains("Max-Age=3600"));
        assert!(cookie.contains("Path=/"));
        assert!(cookie.contains("Domain=example.com"));
        assert!(cookie.contains("Secure"));
        assert!(cookie.contains("HTTPOnly"));
        assert!(cookie.contains("SameSite=Lax"));
    }

    #[test]
    fn test_delete_cookie() {
        let cookie = Cookie::delete("session").build();
        assert!(cookie.contains("session="));
        assert!(cookie.contains("Max-Age=0"));
        assert!(cookie.contains("Path=/"));
    }
    #[test]
    fn test_builder() {
        let cookie = Cookie::builder()
            .name("session")
            .value("abc")
            .max_age(3600)
            .path("/")
            .domain("example.com")
            .secure()
            .http_only()
            .same_site("Lax")
            .build()
            .build();
        assert!(cookie.contains("session=abc"));
        assert!(cookie.contains("Max-Age=3600"));
        assert!(cookie.contains("Path=/"));
        assert!(cookie.contains("Domain=example.com"));
        assert!(cookie.contains("Secure"));
        assert!(cookie.contains("HTTPOnly"));
        assert!(cookie.contains("SameSite=Lax"));
    }
}
