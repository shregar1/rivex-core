//! Validate provider traits definition.

use pyo3::prelude::*;

/// Trait defining the contract for core validation operations (email, URL, IP, UUID, JSON Schema, ASCII, phone).
pub trait ValidateProviderTrait: Send + Sync {
    fn validate_email(&self, email: &str) -> bool;
    fn validate_url(&self, input: &str) -> bool;
    fn validate_ip(&self, addr: &str) -> bool;
    fn validate_uuid(&self, value: &str) -> bool;
    fn validate_json_schema(&self, data_json: &str, schema_json: &str) -> PyResult<(bool, Option<String>)>;
    fn is_ascii(&self, text: &str) -> bool;
    fn validate_phone(&self, phone: &str) -> bool;
}

/// Trait defining the contract for extended validation operations (Luhn, card type, IBAN, HTML sanitization).
pub trait ValidateExtProviderTrait: Send + Sync {
    fn luhn_check(&self, py: Python<'_>, number: String) -> bool;
    fn card_type(&self, py: Python<'_>, number: String) -> Option<String>;
    fn validate_iban(&self, py: Python<'_>, iban: String) -> bool;
    fn format_iban(&self, py: Python<'_>, iban: String) -> String;
    fn sanitize_html(&self, py: Python<'_>, html: String) -> String;
    fn sanitize_html_custom(&self, py: Python<'_>, html: String, allowed_tags: Vec<String>) -> String;
    fn strip_html_tags(&self, py: Python<'_>, html: String) -> String;
}
