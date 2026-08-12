//! Text PyO3 module functions and registration.

pub mod abstraction;
pub mod providers;

use pyo3::prelude::*;
use pyo3::types::PyDict;
use providers::extended_provider::ExtendedTextProvider;
use providers::standard_provider::StandardTextProvider;
use providers::abstraction::{TextExtProviderTrait, TextProviderTrait};

// ---------------------------------------------------------------------------
// Standard Text Functions
// ---------------------------------------------------------------------------

#[pyfunction]
#[pyo3(signature = (text, separator="-"))]
pub fn slugify(text: &str, separator: &str) -> String {
    let provider = StandardTextProvider::new();
    provider.slugify(text, separator)
}

#[pyfunction]
#[pyo3(signature = (text, form="NFC"))]
pub fn normalize_unicode(text: &str, form: &str) -> PyResult<String> {
    let provider = StandardTextProvider::new();
    provider.normalize_unicode(text, form)
}

#[pyfunction]
pub fn escape_html(text: &str) -> String {
    let provider = StandardTextProvider::new();
    provider.escape_html(text)
}

#[pyfunction]
pub fn unescape_html(text: &str) -> String {
    let provider = StandardTextProvider::new();
    provider.unescape_html(text)
}

#[pyfunction]
#[pyo3(signature = (text, max_len, suffix="..."))]
pub fn truncate(text: &str, max_len: usize, suffix: &str) -> String {
    let provider = StandardTextProvider::new();
    provider.truncate(text, max_len, suffix)
}

#[pyfunction]
pub fn strip_html(text: &str) -> String {
    let provider = StandardTextProvider::new();
    provider.strip_html(text)
}

#[pyfunction]
pub fn camel_to_snake(text: &str) -> String {
    let provider = StandardTextProvider::new();
    provider.camel_to_snake(text)
}

#[pyfunction]
#[pyo3(signature = (text, upper=true))]
pub fn snake_to_camel(text: &str, upper: bool) -> String {
    let provider = StandardTextProvider::new();
    provider.snake_to_camel(text, upper)
}

// ---------------------------------------------------------------------------
// Extended Text Functions
// ---------------------------------------------------------------------------

#[pyfunction]
#[pyo3(signature = (markdown))]
pub fn markdown_to_html(py: Python<'_>, markdown: String) -> String {
    let provider = ExtendedTextProvider::new();
    provider.markdown_to_html(py, markdown)
}

#[pyfunction]
#[pyo3(signature = (template, variables_json))]
pub fn render_template(py: Python<'_>, template: String, variables_json: String) -> PyResult<String> {
    let provider = ExtendedTextProvider::new();
    provider.render_template(py, template, variables_json)
}

#[pyfunction]
#[pyo3(signature = (template, variables))]
pub fn render_template_dict(py: Python<'_>, template: String, variables: &Bound<'_, PyDict>) -> PyResult<String> {
    let provider = ExtendedTextProvider::new();
    provider.render_template_dict(py, template, variables)
}

#[pyfunction]
#[pyo3(signature = (old, new, context_lines=3))]
pub fn text_diff(py: Python<'_>, old: String, new: String, context_lines: usize) -> String {
    let provider = ExtendedTextProvider::new();
    provider.text_diff(py, old, new, context_lines)
}

#[pyfunction]
#[pyo3(signature = (old, new))]
pub fn text_diff_ops(py: Python<'_>, old: String, new: String) -> String {
    let provider = ExtendedTextProvider::new();
    provider.text_diff_ops(py, old, new)
}

#[pyfunction]
#[pyo3(signature = (a, b))]
pub fn levenshtein_distance(py: Python<'_>, a: String, b: String) -> usize {
    let provider = ExtendedTextProvider::new();
    provider.levenshtein_distance(py, a, b)
}

#[pyfunction]
#[pyo3(signature = (a, b))]
pub fn similarity_score(py: Python<'_>, a: String, b: String) -> f64 {
    let provider = ExtendedTextProvider::new();
    provider.similarity_score(py, a, b)
}

#[pyfunction]
#[pyo3(signature = (query, candidates, threshold=0.6))]
pub fn fuzzy_match(py: Python<'_>, query: String, candidates: Vec<String>, threshold: f64) -> Vec<(String, f64)> {
    let provider = ExtendedTextProvider::new();
    provider.fuzzy_match(py, query, candidates, threshold)
}

#[pyfunction]
#[pyo3(signature = (text))]
pub fn tokenize_words(py: Python<'_>, text: String) -> Vec<String> {
    let provider = ExtendedTextProvider::new();
    provider.tokenize_words(py, text)
}

#[pyfunction]
#[pyo3(signature = (text))]
pub fn tokenize_sentences(py: Python<'_>, text: String) -> Vec<String> {
    let provider = ExtendedTextProvider::new();
    provider.tokenize_sentences(py, text)
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(slugify, m)?)?;
    m.add_function(wrap_pyfunction!(normalize_unicode, m)?)?;
    m.add_function(wrap_pyfunction!(escape_html, m)?)?;
    m.add_function(wrap_pyfunction!(unescape_html, m)?)?;
    m.add_function(wrap_pyfunction!(truncate, m)?)?;
    m.add_function(wrap_pyfunction!(strip_html, m)?)?;
    m.add_function(wrap_pyfunction!(camel_to_snake, m)?)?;
    m.add_function(wrap_pyfunction!(snake_to_camel, m)?)?;
    m.add_function(wrap_pyfunction!(markdown_to_html, m)?)?;
    m.add_function(wrap_pyfunction!(render_template, m)?)?;
    m.add_function(wrap_pyfunction!(render_template_dict, m)?)?;
    m.add_function(wrap_pyfunction!(text_diff, m)?)?;
    m.add_function(wrap_pyfunction!(text_diff_ops, m)?)?;
    m.add_function(wrap_pyfunction!(levenshtein_distance, m)?)?;
    m.add_function(wrap_pyfunction!(similarity_score, m)?)?;
    m.add_function(wrap_pyfunction!(fuzzy_match, m)?)?;
    m.add_function(wrap_pyfunction!(tokenize_words, m)?)?;
    m.add_function(wrap_pyfunction!(tokenize_sentences, m)?)?;
    Ok(())
}
