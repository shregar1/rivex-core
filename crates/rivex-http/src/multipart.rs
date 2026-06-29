use bytes::Bytes;

pub struct MultipartForm {
    pub fields: Vec<FormField>,
}

pub struct FormField {
    pub name: String,
    pub filename: Option<String>,
    pub content_type: Option<String>,
    pub data: Bytes,
}

impl MultipartForm {
    pub fn parse(content_type: &str, body: &[u8]) -> Result<Self, MultipartError> {
        let boundary = extract_boundary(content_type).ok_or(MultipartError::NoBoundary)?;

        let delimiter = format!("--{}", boundary);
        let close = format!("--{}--", boundary);

        let body_str = std::str::from_utf8(body).map_err(|_| MultipartError::InvalidEncoding)?;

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

        Ok(MultipartForm { fields })
    }

    pub fn field(&self, name: &str) -> Option<&FormField> {
        self.fields.iter().find(|f| f.name == name)
    }
}

#[derive(Debug)]
pub enum MultipartError {
    NoBoundary,
    InvalidEncoding,
}

impl std::fmt::Display for MultipartError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoBoundary => write!(f, "no boundary found in Content-Type"),
            Self::InvalidEncoding => write!(f, "body is not valid UTF-8"),
        }
    }
}

impl std::error::Error for MultipartError {}

fn extract_boundary(content_type: &str) -> Option<String> {
    content_type.split(';').find_map(|part| {
        let part = part.trim();
        part.strip_prefix("boundary=")
            .map(|b| b.trim_matches('"').to_string())
    })
}

fn extract_param(header: &str, param: &str) -> Option<String> {
    let search = format!("{}=", param);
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
    fn test_parse_simple_form() {
        let boundary = "----boundary123";
        let ct = format!("multipart/form-data; boundary={}", boundary);
        let body = "------boundary123\r\nContent-Disposition: form-data; name=\"field1\"\r\n\r\nvalue1\r\n------boundary123\r\nContent-Disposition: form-data; name=\"field2\"\r\n\r\nvalue2\r\n------boundary123--\r\n".to_string();
        let form = MultipartForm::parse(&ct, body.as_bytes()).expect("parse failed");
        assert_eq!(form.fields.len(), 2);
        assert_eq!(form.fields[0].name, "field1");
        assert_eq!(form.fields[0].data.as_ref(), b"value1");
        assert_eq!(form.fields[1].name, "field2");
        assert_eq!(form.fields[1].data.as_ref(), b"value2");
    }

    #[test]
    fn test_parse_file_upload() {
        let boundary = "----boundary456";
        let ct = format!("multipart/form-data; boundary={}", boundary);
        let body = "------boundary456\r\nContent-Disposition: form-data; name=\"file\"; filename=\"test.txt\"\r\nContent-Type: text/plain\r\n\r\nfile contents here\r\n------boundary456--\r\n".to_string();
        let form = MultipartForm::parse(&ct, body.as_bytes()).expect("parse failed");
        assert_eq!(form.fields.len(), 1);
        let field = &form.fields[0];
        assert_eq!(field.name, "file");
        assert_eq!(field.filename.as_deref(), Some("test.txt"));
        assert_eq!(field.content_type.as_deref(), Some("text/plain"));
        assert_eq!(field.data.as_ref(), b"file contents here");
    }

    #[test]
    fn test_field_lookup() {
        let boundary = "----bnd";
        let ct = format!("multipart/form-data; boundary={}", boundary);
        let body = "------bnd\r\nContent-Disposition: form-data; name=\"username\"\r\n\r\nalice\r\n------bnd--\r\n".to_string();
        let form = MultipartForm::parse(&ct, body.as_bytes()).expect("parse failed");
        let field = form.field("username").expect("field not found");
        assert_eq!(field.data.as_ref(), b"alice");
    }

    #[test]
    fn test_field_lookup_missing() {
        let boundary = "----bnd";
        let ct = format!("multipart/form-data; boundary={}", boundary);
        let body = "------bnd\r\nContent-Disposition: form-data; name=\"username\"\r\n\r\nalice\r\n------bnd--\r\n".to_string();
        let form = MultipartForm::parse(&ct, body.as_bytes()).expect("parse failed");
        assert!(form.field("missing").is_none());
    }

    #[test]
    fn test_no_boundary_error() {
        let ct = "multipart/form-data";
        let result = MultipartForm::parse(ct, b"some body");
        assert!(result.is_err());
        match result {
            Err(MultipartError::NoBoundary) => {}
            _ => panic!("expected NoBoundary error"),
        }
    }

    #[test]
    fn test_invalid_encoding() {
        let ct = "multipart/form-data; boundary=bnd";
        let body: &[u8] = &[0xFF, 0xFE, 0xFD];
        let result = MultipartForm::parse(ct, body);
        assert!(result.is_err());
        match result {
            Err(MultipartError::InvalidEncoding) => {}
            _ => panic!("expected InvalidEncoding error"),
        }
    }
}
