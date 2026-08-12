//! Validate PyO3 module functions and registration.

pub mod abstraction;
pub mod providers;

use pyo3::prelude::*;
use providers::extended_provider::ExtendedValidateProvider;
use providers::standard_provider::StandardValidateProvider;
use providers::abstraction::{ValidateExtProviderTrait, ValidateProviderTrait};

// ---------------------------------------------------------------------------
// Standard Validation Functions
// ---------------------------------------------------------------------------

#[pyfunction]
pub fn validate_email(email: &str) -> bool {
    let provider = StandardValidateProvider::new();
    provider.validate_email(email)
}

#[pyfunction]
pub fn validate_url(input: &str) -> bool {
    let provider = StandardValidateProvider::new();
    provider.validate_url(input)
}

#[pyfunction]
pub fn validate_ip(addr: &str) -> bool {
    let provider = StandardValidateProvider::new();
    provider.validate_ip(addr)
}

#[pyfunction]
pub fn validate_uuid(value: &str) -> bool {
    let provider = StandardValidateProvider::new();
    provider.validate_uuid(value)
}

#[pyfunction]
pub fn validate_json_schema(data_json: &str, schema_json: &str) -> PyResult<(bool, Option<String>)> {
    let provider = StandardValidateProvider::new();
    provider.validate_json_schema(data_json, schema_json)
}

#[pyfunction]
pub fn is_ascii(text: &str) -> bool {
    let provider = StandardValidateProvider::new();
    provider.is_ascii(text)
}

#[pyfunction]
pub fn validate_phone(phone: &str) -> bool {
    let provider = StandardValidateProvider::new();
    provider.validate_phone(phone)
}

// ---------------------------------------------------------------------------
// Extended Validation Functions
// ---------------------------------------------------------------------------

#[pyfunction]
#[pyo3(signature = (number))]
pub fn luhn_check(py: Python<'_>, number: String) -> bool {
    let provider = ExtendedValidateProvider::new();
    provider.luhn_check(py, number)
}

#[pyfunction]
#[pyo3(signature = (number))]
pub fn card_type(py: Python<'_>, number: String) -> Option<String> {
    let provider = ExtendedValidateProvider::new();
    provider.card_type(py, number)
}

#[pyfunction]
#[pyo3(signature = (iban))]
pub fn validate_iban(py: Python<'_>, iban: String) -> bool {
    let provider = ExtendedValidateProvider::new();
    provider.validate_iban(py, iban)
}

#[pyfunction]
#[pyo3(signature = (iban))]
pub fn format_iban(py: Python<'_>, iban: String) -> String {
    let provider = ExtendedValidateProvider::new();
    provider.format_iban(py, iban)
}

#[pyfunction]
#[pyo3(signature = (html))]
pub fn sanitize_html(py: Python<'_>, html: String) -> String {
    let provider = ExtendedValidateProvider::new();
    provider.sanitize_html(py, html)
}

#[pyfunction]
#[pyo3(signature = (html, allowed_tags))]
pub fn sanitize_html_custom(py: Python<'_>, html: String, allowed_tags: Vec<String>) -> String {
    let provider = ExtendedValidateProvider::new();
    provider.sanitize_html_custom(py, html, allowed_tags)
}

#[pyfunction]
#[pyo3(signature = (html))]
pub fn strip_html_tags(py: Python<'_>, html: String) -> String {
    let provider = ExtendedValidateProvider::new();
    provider.strip_html_tags(py, html)
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(validate_email, m)?)?;
    m.add_function(wrap_pyfunction!(validate_url, m)?)?;
    m.add_function(wrap_pyfunction!(validate_ip, m)?)?;
    m.add_function(wrap_pyfunction!(validate_uuid, m)?)?;
    m.add_function(wrap_pyfunction!(validate_json_schema, m)?)?;
    m.add_function(wrap_pyfunction!(is_ascii, m)?)?;
    m.add_function(wrap_pyfunction!(validate_phone, m)?)?;
    m.add_function(wrap_pyfunction!(luhn_check, m)?)?;
    m.add_function(wrap_pyfunction!(card_type, m)?)?;
    m.add_function(wrap_pyfunction!(validate_iban, m)?)?;
    m.add_function(wrap_pyfunction!(format_iban, m)?)?;
    m.add_function(wrap_pyfunction!(sanitize_html, m)?)?;
    m.add_function(wrap_pyfunction!(sanitize_html_custom, m)?)?;
    m.add_function(wrap_pyfunction!(strip_html_tags, m)?)?;
    Ok(())
}
