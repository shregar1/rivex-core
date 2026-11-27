//! HTTP form data structure (application/x-www-form-urlencoded).

use std::collections::HashMap;

use crate::abstraction::HTTPTrait;
use crate::data_structure::abstraction::{DataStructureBuilderTrait, HTTPDatastructureTrait};

/// HTTP form (a set of field name/value pairs).
pub struct Form {
    fields: HashMap<String, String>,
}

impl HTTPTrait for Form {
    fn http_kind(&self) -> &'static str {
        "http_form"
    }
}

impl HTTPDatastructureTrait for Form {
    fn data_structure_kind(&self) -> &'static str {
        "form"
    }
}

impl Form {
    pub fn new() -> Self {
        Self { fields: HashMap::new() }
    }

    /// Start a new builder.
    pub fn builder() -> FormBuilder {
        FormBuilder::new()
    }

    pub fn add(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.fields.insert(name.into(), value.into());
        self
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        self.fields.get(name).map(String::as_str)
    }

    pub fn fields(&self) -> &HashMap<String, String> {
        &self.fields
    }

    /// Serialise to `application/x-www-form-urlencoded`.
    pub fn encode(&self) -> String {
        self.fields
            .iter()
            .map(|(k, v)| format!("{}={}", url_encode(k), url_encode(v)))
            .collect::<Vec<_>>()
            .join("&")
    }

    /// Parse from an `application/x-www-form-urlencoded` string.
    pub fn decode(s: &str) -> Self {
        let mut form = Self::new();
        for pair in s.split('&') {
            if pair.is_empty() {
                continue;
            }
            if let Some((k, v)) = pair.split_once('=') {
                form = form.add(url_decode(k), url_decode(v));
            } else {
                form = form.add(url_decode(pair), String::new());
            }
        }
        form
    }
}

/// Builder for [`Form`].
pub struct FormBuilder {
    fields: HashMap<String, String>,
}

impl FormBuilder {
    /// Build a fresh, empty builder.
    pub fn new() -> Self { Self { fields: HashMap::new() } }
    /// Add a key/value pair to the form.
    pub fn field(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.fields.insert(name.into(), value.into());
        self
    }
    /// Remove all fields.
    pub fn clear(mut self) -> Self {
        self.fields.clear();
        self
    }
}

impl DataStructureBuilderTrait for FormBuilder {
    type Output = Form;
    fn build(self) -> Form {
        Form { fields: self.fields }
    }
}

impl Default for Form {
    fn default() -> Self { Self::new() }
}

fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for &b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

fn url_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'+' {
            out.push(b' ');
        } else if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(b) = u8::from_str_radix(
                std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("00"),
                16,
            ) {
                out.push(b);
                i += 3;
                continue;
            }
            out.push(bytes[i]);
        } else {
            out.push(bytes[i]);
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip() {
        let f = Form::new().add("name", "alice").add("city", "São Paulo");
        let encoded = f.encode();
        let decoded = Form::decode(&encoded);
        assert_eq!(decoded.get("name"), Some("alice"));
        assert_eq!(decoded.get("city"), Some("São Paulo"));
    }
    #[test]
    fn decode_empty() {
        let f = Form::decode("");
        assert!(f.fields().is_empty());
    }
    #[test]
    fn kinds() {
        let f = Form::new();
        assert_eq!(f.http_kind(), "http_form");
        assert_eq!(f.data_structure_kind(), "form");
    }
}
