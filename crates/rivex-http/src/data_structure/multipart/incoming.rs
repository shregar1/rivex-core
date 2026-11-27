//! `multipart/form-data` data structure (parsed form).

use bytes::Bytes;

use crate::abstraction::HTTPTrait;
use crate::data_structure::abstraction::{DataStructureBuilderTrait, HTTPDatastructureTrait};
use super::abstraction::MultipartTrait;

/// One part of a parsed `multipart/form-data` body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormField {
    pub name: String,
    pub filename: Option<String>,
    pub content_type: Option<String>,
    pub data: Bytes,
}

impl FormField {
    /// True if this field is a file upload (carries a
    /// `filename`).
    pub fn is_file(&self) -> bool {
        self.filename.is_some()
    }
}

/// Parsed incoming `multipart/form-data` body.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IncomingMultipart {
    pub fields: Vec<FormField>,
}

/// Backwards-compatible alias: the older name was
/// `MultipartForm` / `HttpMultipartForm`.
pub type MultipartForm = IncomingMultipart;
pub type IncomingMultipartForm = IncomingMultipart;

impl IncomingMultipart {
    /// Parse a `multipart/form-data` body.
    pub fn parse(content_type: &str, body: &[u8]) -> Result<Self, MultipartParseError> {
        let boundary = extract_boundary(content_type).ok_or(MultipartParseError::NoBoundary)?;
        let delimiter = format!("--{boundary}");
        let close = format!("--{boundary}--");
        let body_str = std::str::from_utf8(body).map_err(|_| MultipartParseError::InvalidEncoding)?;

        let mut fields = Vec::new();
        for part in body_str.split(&delimiter) {
            let part = part.trim_start_matches("\r\n").trim_end_matches("\r\n");
            if part.is_empty() || part == "--" || part.starts_with(&close) {
                continue;
            }
            let Some((headers_section, data)) = part.split_once("\r\n\r\n") else {
                continue;
            };
            let mut name = None;
            let mut filename = None;
            let mut ct = None;
            for line in headers_section.lines() {
                let line = line.trim();
                if let Some(disp) = line.strip_prefix("Content-Disposition:") {
                    let disp = disp.trim();
                    name = extract_param(disp, "name");
                    filename = extract_param(disp, "filename");
                } else if let Some(ctype) = line.strip_prefix("Content-Type:") {
                    ct = Some(ctype.trim().to_string());
                }
            }
            if let Some(field_name) = name {
                fields.push(FormField {
                    name: field_name,
                    filename,
                    content_type: ct,
                    data: Bytes::copy_from_slice(data.as_bytes()),
                });
            }
        }
        Ok(Self { fields })
    }

    /// Find a field by name.
    pub fn field(&self, name: &str) -> Option<&FormField> {
        self.fields.iter().find(|f| f.name == name)
    }

    /// True if no fields were parsed.
    pub fn is_empty(&self) -> bool {
        self.fields.is_empty()
    }

    /// Number of parsed fields.
    pub fn len(&self) -> usize {
        self.fields.len()
    }

    /// Start a new builder.
    pub fn builder() -> IncomingMultipartBuilder {
        IncomingMultipartBuilder::new()
    }
}

impl HTTPTrait for IncomingMultipart {
    fn http_kind(&self) -> &'static str {
        "http_incoming_multipart"
    }
}

impl MultipartTrait for IncomingMultipart {
    fn multipart_side(&self) -> &'static str {
        "incoming"
    }
}

impl HTTPDatastructureTrait for IncomingMultipart {
    fn data_structure_kind(&self) -> &'static str {
        "incoming_multipart"
    }
}

/// Builder for [`IncomingMultipart`].
pub struct IncomingMultipartBuilder {
    fields: Vec<FormField>,
}

impl IncomingMultipartBuilder {
    pub fn new() -> Self { Self { fields: Vec::new() } }
    pub fn field(mut self, field: FormField) -> Self {
        self.fields.push(field);
        self
    }
    pub fn text_field(
        self,
        name: impl Into<String>,
        data: impl Into<Bytes>,
    ) -> Self {
        self.field(FormField {
            name: name.into(),
            filename: None,
            content_type: None,
            data: data.into(),
        })
    }
    pub fn file_field(
        self,
        name: impl Into<String>,
        filename: impl Into<String>,
        content_type: impl Into<String>,
        data: impl Into<Bytes>,
    ) -> Self {
        self.field(FormField {
            name: name.into(),
            filename: Some(filename.into()),
            content_type: Some(content_type.into()),
            data: data.into(),
        })
    }
}

impl Default for IncomingMultipartBuilder {
    fn default() -> Self { Self::new() }
}

impl DataStructureBuilderTrait for IncomingMultipartBuilder {
    type Output = IncomingMultipart;
    fn build(self) -> IncomingMultipart {
        IncomingMultipart { fields: self.fields }
    }
}

/// `multipart/form-data` parser errors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MultipartParseError {
    NoBoundary,
    InvalidEncoding,
}

impl std::fmt::Display for MultipartParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoBoundary => f.write_str("no boundary found in Content-Type"),
            Self::InvalidEncoding => f.write_str("body is not valid UTF-8"),
        }
    }
}

impl std::error::Error for MultipartParseError {}

fn extract_boundary(content_type: &str) -> Option<String> {
    content_type.split(';').find_map(|part| {
        let part = part.trim();
        part.strip_prefix("boundary=")
            .map(|b| b.trim_matches('"').to_string())
    })
}

fn extract_param(header: &str, param: &str) -> Option<String> {
    let search = format!("{param}=");
    header.split(';').find_map(|part| {
        let part = part.trim();
        part.strip_prefix(&search)
            .map(|v| v.trim_matches('"').to_string())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_simple_form() {
        let boundary = "----boundary123";
        let ct = format!("multipart/form-data; boundary={boundary}");
        let body = "------boundary123\r\nContent-Disposition: form-data; name=\"field1\"\r\n\r\nvalue1\r\n------boundary123\r\nContent-Disposition: form-data; name=\"field2\"\r\n\r\nvalue2\r\n------boundary123--\r\n";
        let form = IncomingMultipart::parse(&ct, body.as_bytes()).expect("parse failed");
        assert_eq!(form.len(), 2);
        assert_eq!(form.field("field1").unwrap().data.as_ref(), b"value1");
        assert_eq!(form.field("field2").unwrap().data.as_ref(), b"value2");
    }

    #[test]
    fn parse_file_upload() {
        let boundary = "----boundary456";
        let ct = format!("multipart/form-data; boundary={boundary}");
        let body = "------boundary456\r\nContent-Disposition: form-data; name=\"file\"; filename=\"test.txt\"\r\nContent-Type: text/plain\r\n\r\nfile contents here\r\n------boundary456--\r\n";
        let form = IncomingMultipart::parse(&ct, body.as_bytes()).expect("parse failed");
        let field = &form.fields[0];
        assert_eq!(field.name, "file");
        assert_eq!(field.filename.as_deref(), Some("test.txt"));
        assert_eq!(field.content_type.as_deref(), Some("text/plain"));
        assert_eq!(field.data.as_ref(), b"file contents here");
        assert!(field.is_file());
    }

    #[test]
    fn field_lookup() {
        let boundary = "----bnd";
        let ct = format!("multipart/form-data; boundary={boundary}");
        let body = "------bnd\r\nContent-Disposition: form-data; name=\"username\"\r\n\r\nalice\r\n------bnd--\r\n";
        let form = IncomingMultipart::parse(&ct, body.as_bytes()).expect("parse failed");
        assert_eq!(form.field("username").unwrap().data.as_ref(), b"alice");
        assert!(!form.is_empty());
    }

    #[test]
    fn field_lookup_missing() {
        let form: IncomingMultipart = IncomingMultipartBuilder::new().build();
        assert!(form.field("missing").is_none());
        assert!(form.is_empty());
        assert_eq!(form.len(), 0);
    }

    #[test]
    fn no_boundary_error() {
        let ct = "multipart/form-data";
        assert_eq!(
            IncomingMultipart::parse(ct, b"some body"),
            Err(MultipartParseError::NoBoundary)
        );
    }

    #[test]
    fn invalid_encoding() {
        let ct = "multipart/form-data; boundary=bnd";
        assert_eq!(
            IncomingMultipart::parse(ct, &[0xFF, 0xFE, 0xFD]),
            Err(MultipartParseError::InvalidEncoding)
        );
    }

    #[test]
    fn kinds() {
        let f = IncomingMultipart::default();
        assert_eq!(f.http_kind(), "http_incoming_multipart");
        assert_eq!(f.multipart_side(), "incoming");
        assert_eq!(f.data_structure_kind(), "incoming_multipart");
    }

    #[test]
    fn builder() {
        let f = IncomingMultipart::builder()
            .text_field("name", Bytes::from_static(b"alice"))
            .file_field(
                "avatar",
                "a.png",
                "image/png",
                Bytes::from_static(b"\x89PNG"),
            )
            .build();
        assert_eq!(f.len(), 2);
        assert!(f.field("avatar").unwrap().is_file());
    }

    #[test]
    fn backwards_compat_aliases() {
        let f: MultipartForm = MultipartForm::parse(
            "multipart/form-data; boundary=b",
            b"--b\r\nContent-Disposition: form-data; name=\"k\"\r\n\r\nv\r\n--b--\r\n",
        ).unwrap();
        assert_eq!(f.len(), 1);
    }
}
