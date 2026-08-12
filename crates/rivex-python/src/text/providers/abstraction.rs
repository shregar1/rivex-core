//! Text provider traits definition.

use pyo3::prelude::*;
use pyo3::types::PyDict;

/// Trait defining the contract for core text manipulation (slugify, HTML escape/strip, truncate, case conversion).
pub trait TextProviderTrait: Send + Sync {
    fn slugify(&self, text: &str, separator: &str) -> String;
    fn normalize_unicode(&self, text: &str, form: &str) -> PyResult<String>;
    fn escape_html(&self, text: &str) -> String;
    fn unescape_html(&self, text: &str) -> String;
    fn truncate(&self, text: &str, max_len: usize, suffix: &str) -> String;
    fn strip_html(&self, text: &str) -> String;
    fn camel_to_snake(&self, text: &str) -> String;
    fn snake_to_camel(&self, text: &str, upper: bool) -> String;
}

/// Trait defining the contract for extended text operations (Markdown, Template, Diff, Levenshtein, Tokenization).
pub trait TextExtProviderTrait: Send + Sync {
    fn markdown_to_html(&self, py: Python<'_>, markdown: String) -> String;
    fn render_template(&self, py: Python<'_>, template: String, variables_json: String) -> PyResult<String>;
    fn render_template_dict(&self, py: Python<'_>, template: String, variables: &Bound<'_, PyDict>) -> PyResult<String>;
    fn text_diff(&self, py: Python<'_>, old: String, new: String, context_lines: usize) -> String;
    fn text_diff_ops(&self, py: Python<'_>, old: String, new: String) -> String;
    fn levenshtein_distance(&self, py: Python<'_>, a: String, b: String) -> usize;
    fn similarity_score(&self, py: Python<'_>, a: String, b: String) -> f64;
    fn fuzzy_match(&self, py: Python<'_>, query: String, candidates: Vec<String>, threshold: f64) -> Vec<(String, f64)>;
    fn tokenize_words(&self, py: Python<'_>, text: String) -> Vec<String>;
    fn tokenize_sentences(&self, py: Python<'_>, text: String) -> Vec<String>;
}
