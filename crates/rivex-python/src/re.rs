//! Rust regex engine — 5-20× faster than Python re for common patterns.
//!
//! Exposes a `RustRegex` pyclass that compiles a pattern once and can be
//! reused across many match / find / replace calls, plus standalone
//! convenience functions for one-shot operations.

use pyo3::prelude::*;

// ---------------------------------------------------------------------------
// RustRegex pyclass
// ---------------------------------------------------------------------------

/// Compiled regex backed by the Rust `regex` crate.
///
/// Compile once, reuse many times — avoids the cost of re-parsing the
/// pattern on every call.
#[pyclass]
pub struct RustRegex {
    pub(crate) inner: regex::Regex,
    pub(crate) pattern: String,
}

#[pymethods]
impl RustRegex {
    /// Compile a regex pattern.
    ///
    /// Raises:
    ///     ValueError: If the pattern is invalid.
    #[new]
    fn __new__(pattern: &str) -> PyResult<Self> {
        let inner = regex::Regex::new(pattern)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        Ok(Self {
            inner,
            pattern: pattern.to_string(),
        })
    }

    /// Test whether the pattern matches anywhere in `text`.
    fn is_match(&self, text: &str) -> bool {
        self.inner.is_match(text)
    }

    /// Find the first match in `text`.
    ///
    /// Returns:
    ///     ``(start, end, matched_text)`` or ``None`` if no match.
    fn find(&self, text: &str) -> Option<(usize, usize, String)> {
        self.inner
            .find(text)
            .map(|m| (m.start(), m.end(), m.as_str().to_string()))
    }

    /// Find all non-overlapping matches in `text`.
    fn find_all(&self, text: &str) -> Vec<String> {
        self.inner
            .find_iter(text)
            .map(|m| m.as_str().to_string())
            .collect()
    }

    /// Replace the first match in `text` with `replacement`.
    fn replace(&self, text: &str, replacement: &str) -> String {
        self.inner.replace(text, replacement).into_owned()
    }

    /// Replace all matches in `text` with `replacement`.
    fn replace_all(&self, text: &str, replacement: &str) -> String {
        self.inner.replace_all(text, replacement).into_owned()
    }

    /// Split `text` by the pattern.
    fn split(&self, text: &str) -> Vec<String> {
        self.inner.split(text).map(|s| s.to_string()).collect()
    }

    /// Return capture groups from the first match.
    ///
    /// Returns:
    ///     A list where each element is the matched text for that capture
    ///     group (``None`` for groups that did not participate).  Index 0 is
    ///     the entire match.  Returns ``None`` if there is no match at all.
    fn captures(&self, text: &str) -> Option<Vec<Option<String>>> {
        self.inner.captures(text).map(|caps| {
            (0..caps.len())
                .map(|i| caps.get(i).map(|m| m.as_str().to_string()))
                .collect()
        })
    }

    fn __repr__(&self) -> String {
        format!("RustRegex(r'{}')", self.pattern)
    }

    fn __str__(&self) -> String {
        self.pattern.clone()
    }
}

// ---------------------------------------------------------------------------
// Standalone convenience functions
// ---------------------------------------------------------------------------

/// One-shot match test — compiles the pattern and checks for a match.
#[pyfunction]
pub fn re_match(pattern: &str, text: &str) -> PyResult<bool> {
    let re = regex::Regex::new(pattern)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
    Ok(re.is_match(text))
}

/// One-shot find all — compiles the pattern and returns all matches.
#[pyfunction]
pub fn re_find_all(pattern: &str, text: &str) -> PyResult<Vec<String>> {
    let re = regex::Regex::new(pattern)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
    Ok(re.find_iter(text).map(|m| m.as_str().to_string()).collect())
}

/// One-shot replace all — compiles the pattern and replaces all matches.
#[pyfunction]
pub fn re_replace(pattern: &str, text: &str, replacement: &str) -> PyResult<String> {
    let re = regex::Regex::new(pattern)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
    Ok(re.replace_all(text, replacement).into_owned())
}

/// One-shot split — compiles the pattern and splits the text.
#[pyfunction]
pub fn re_split(pattern: &str, text: &str) -> PyResult<Vec<String>> {
    let re = regex::Regex::new(pattern)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
    Ok(re.split(text).map(|s| s.to_string()).collect())
}
