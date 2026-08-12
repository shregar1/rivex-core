//! Standard ValidateProvider implementation.

use pyo3::prelude::*;
use std::net::IpAddr;
use std::sync::LazyLock;

use super::abstraction::ValidateProviderTrait;

static EMAIL_RE: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(
        r"(?i)^[a-z0-9.!#$%&'*+/=?^_`{|}~-]+@[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?(?:\.[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?)*$",
    )
    .expect("email regex must compile")
});

static UUID_RE: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(
        r"(?i)^[0-9a-f]{8}-[0-9a-f]{4}-[1-5][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$",
    )
    .expect("uuid regex must compile")
});

static PHONE_RE: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(r"^[+\d][\d\s\-()]*$").expect("phone regex must compile")
});

pub struct StandardValidateProvider;

impl StandardValidateProvider {
    pub fn new() -> Self {
        Self
    }
}

impl Default for StandardValidateProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl ValidateProviderTrait for StandardValidateProvider {
    fn validate_email(&self, email: &str) -> bool {
        if email.is_empty() || email.len() > 254 {
            return false;
        }
        EMAIL_RE.is_match(email)
    }

    fn validate_url(&self, input: &str) -> bool {
        match url::Url::parse(input) {
            Ok(parsed) => parsed.has_host(),
            Err(_) => false,
        }
    }

    fn validate_ip(&self, addr: &str) -> bool {
        addr.parse::<IpAddr>().is_ok()
    }

    fn validate_uuid(&self, value: &str) -> bool {
        UUID_RE.is_match(value)
    }

    fn validate_json_schema(&self, data_json: &str, schema_json: &str) -> PyResult<(bool, Option<String>)> {
        let data: serde_json::Value = serde_json::from_str(data_json).map_err(|e| {
            pyo3::exceptions::PyValueError::new_err(format!("invalid data JSON: {}", e))
        })?;
        let schema: serde_json::Value = serde_json::from_str(schema_json).map_err(|e| {
            pyo3::exceptions::PyValueError::new_err(format!("invalid schema JSON: {}", e))
        })?;

        let validator = jsonschema::validator_for(&schema).map_err(|e| {
            pyo3::exceptions::PyValueError::new_err(format!("invalid JSON Schema: {}", e))
        })?;

        match validator.validate(&data) {
            Ok(()) => Ok((true, None)),
            Err(e) => Ok((false, Some(e.to_string()))),
        }
    }

    fn is_ascii(&self, text: &str) -> bool {
        text.is_ascii()
    }

    fn validate_phone(&self, phone: &str) -> bool {
        if phone.is_empty() {
            return false;
        }
        if !PHONE_RE.is_match(phone) {
            return false;
        }
        let digit_count = phone.chars().filter(|c| c.is_ascii_digit()).count();
        (7..=15).contains(&digit_count)
    }
}
