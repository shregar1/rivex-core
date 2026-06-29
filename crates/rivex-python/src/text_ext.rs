use pyo3::prelude::*;
use pyo3::types::PyDict;

// ── Markdown → HTML ─────────────────────────────────────────────
// pulldown-cmark: parse markdown, render to HTML string

#[pyfunction]
#[pyo3(signature = (markdown))]
fn markdown_to_html(py: Python<'_>, markdown: String) -> String {
    py.allow_threads(|| {
        let parser = pulldown_cmark::Parser::new(&markdown);
        let mut html = String::new();
        pulldown_cmark::html::push_html(&mut html, parser);
        html
    })
}

// ── Template rendering (simple Mustache-like) ────────────────────
// {{key}} replacement from a JSON string of variables.
// No logic blocks, just variable substitution.

#[pyfunction]
#[pyo3(signature = (template, variables_json))]
fn render_template(py: Python<'_>, template: String, variables_json: String) -> PyResult<String> {
    py.allow_threads(|| {
        let vars: serde_json::Map<String, serde_json::Value> = serde_json::from_str(&variables_json)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        let mut result = template;
        for (key, val) in &vars {
            let placeholder = format!("{{{{{}}}}}", key);  // {{key}}
            let replacement = match val {
                serde_json::Value::String(s) => s.clone(),
                serde_json::Value::Null => String::new(),
                other => other.to_string(),
            };
            result = result.replace(&placeholder, &replacement);
        }
        Ok(result)
    })
}

// Also support Python dict input directly
#[pyfunction]
#[pyo3(signature = (template, variables))]
fn render_template_dict(_py: Python<'_>, template: String, variables: &Bound<'_, PyDict>) -> PyResult<String> {
    let mut result = template;
    for (key, val) in variables.iter() {
        let k: String = key.extract()?;
        let v: String = if val.is_none() {
            String::new()
        } else {
            val.str()?.to_string()
        };
        let placeholder = format!("{{{{{}}}}}", k);
        result = result.replace(&placeholder, &v);
    }
    Ok(result)
}

// ── Diff (Myers) ─────────────────────────────────────────────────
// Using the `similar` crate for unified diff output.

#[pyfunction]
#[pyo3(signature = (old, new, context_lines=3))]
fn text_diff(py: Python<'_>, old: String, new: String, context_lines: usize) -> String {
    py.allow_threads(|| {
        let diff = similar::TextDiff::from_lines(&old, &new);
        diff.unified_diff()
            .context_radius(context_lines)
            .header("old", "new")
            .to_string()
    })
}

// Return structured diff as JSON: list of {op, old_index, new_index, value}
#[pyfunction]
#[pyo3(signature = (old, new))]
fn text_diff_ops(py: Python<'_>, old: String, new: String) -> String {
    py.allow_threads(|| {
        let diff = similar::TextDiff::from_lines(&old, &new);
        let ops: Vec<serde_json::Value> = diff.iter_all_changes().map(|change| {
            let tag = match change.tag() {
                similar::ChangeTag::Equal => "equal",
                similar::ChangeTag::Delete => "delete",
                similar::ChangeTag::Insert => "insert",
            };
            serde_json::json!({
                "tag": tag,
                "old_index": change.old_index(),
                "new_index": change.new_index(),
                "value": change.value(),
            })
        }).collect();
        serde_json::to_string(&ops).unwrap_or_default()
    })
}

// ── Levenshtein / fuzzy match ────────────────────────────────────
// Manual Levenshtein implementation (no extra crate needed, very simple)

#[pyfunction]
#[pyo3(signature = (a, b))]
fn levenshtein_distance(py: Python<'_>, a: String, b: String) -> usize {
    py.allow_threads(|| {
        let a: Vec<char> = a.chars().collect();
        let b: Vec<char> = b.chars().collect();
        let (m, n) = (a.len(), b.len());
        if m == 0 { return n; }
        if n == 0 { return m; }
        let mut prev: Vec<usize> = (0..=n).collect();
        let mut curr = vec![0usize; n + 1];
        for i in 1..=m {
            curr[0] = i;
            for j in 1..=n {
                let cost = if a[i-1] == b[j-1] { 0 } else { 1 };
                curr[j] = (prev[j] + 1)
                    .min(curr[j-1] + 1)
                    .min(prev[j-1] + cost);
            }
            std::mem::swap(&mut prev, &mut curr);
        }
        prev[n]
    })
}

// Normalized similarity (0.0 = completely different, 1.0 = identical)
#[pyfunction]
#[pyo3(signature = (a, b))]
fn similarity_score(py: Python<'_>, a: String, b: String) -> f64 {
    let max_len = a.len().max(b.len());
    if max_len == 0 { return 1.0; }
    let dist = levenshtein_distance(py, a, b);
    1.0 - (dist as f64 / max_len as f64)
}

// Fuzzy match: find best match from a list
#[pyfunction]
#[pyo3(signature = (query, candidates, threshold=0.6))]
fn fuzzy_match(py: Python<'_>, query: String, candidates: Vec<String>, threshold: f64) -> Vec<(String, f64)> {
    py.allow_threads(|| {
        let q_chars: Vec<char> = query.chars().collect();
        let q_len = q_chars.len();
        let mut results: Vec<(String, f64)> = candidates.into_iter().filter_map(|c| {
            let c_chars: Vec<char> = c.chars().collect();
            let c_len = c_chars.len();
            let max_len = q_len.max(c_len);
            if max_len == 0 { return Some((c, 1.0)); }

            // Compute Levenshtein
            let (m, n) = (q_len, c_len);
            let mut prev_row: Vec<usize> = (0..=n).collect();
            let mut curr_row = vec![0usize; n + 1];
            for i in 1..=m {
                curr_row[0] = i;
                for j in 1..=n {
                    let cost = if q_chars[i-1] == c_chars[j-1] { 0 } else { 1 };
                    curr_row[j] = (prev_row[j] + 1)
                        .min(curr_row[j-1] + 1)
                        .min(prev_row[j-1] + cost);
                }
                std::mem::swap(&mut prev_row, &mut curr_row);
            }
            let dist = prev_row[n];
            let score = 1.0 - (dist as f64 / max_len as f64);
            if score >= threshold { Some((c, score)) } else { None }
        }).collect();
        results.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        results
    })
}

// ── Word / sentence tokenizer ────────────────────────────────────
// Simple Unicode-aware tokenizer

#[pyfunction]
#[pyo3(signature = (text))]
fn tokenize_words(py: Python<'_>, text: String) -> Vec<String> {
    py.allow_threads(|| {
        text.split(|c: char| !c.is_alphanumeric() && c != '\'' && c != '-')
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .collect()
    })
}

#[pyfunction]
#[pyo3(signature = (text))]
fn tokenize_sentences(py: Python<'_>, text: String) -> Vec<String> {
    py.allow_threads(|| {
        let mut sentences = Vec::new();
        let mut current = String::new();
        let chars: Vec<char> = text.chars().collect();
        let len = chars.len();
        for i in 0..len {
            current.push(chars[i]);
            if (chars[i] == '.' || chars[i] == '!' || chars[i] == '?')
                && (i + 1 >= len || chars[i + 1].is_whitespace())
            {
                let trimmed = current.trim().to_string();
                if !trimmed.is_empty() {
                    sentences.push(trimmed);
                }
                current.clear();
            }
        }
        let trimmed = current.trim().to_string();
        if !trimmed.is_empty() {
            sentences.push(trimmed);
        }
        sentences
    })
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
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
