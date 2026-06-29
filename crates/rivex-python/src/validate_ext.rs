use pyo3::prelude::*;

// ── Luhn check (credit card) ─────────────────────────────────────

#[pyfunction]
#[pyo3(signature = (number))]
fn luhn_check(py: Python<'_>, number: String) -> bool {
    py.allow_threads(|| {
        let digits: Vec<u32> = number.chars()
            .filter(|c| c.is_ascii_digit())
            .map(|c| c.to_digit(10).unwrap())
            .collect();
        if digits.len() < 2 { return false; }
        let mut sum = 0u32;
        let _len = digits.len();
        for (i, &d) in digits.iter().rev().enumerate() {
            if i % 2 == 1 {
                let doubled = d * 2;
                sum += if doubled > 9 { doubled - 9 } else { doubled };
            } else {
                sum += d;
            }
        }
        sum % 10 == 0
    })
}

// Identify card type from number prefix
#[pyfunction]
#[pyo3(signature = (number))]
fn card_type(py: Python<'_>, number: String) -> Option<String> {
    py.allow_threads(|| {
        let digits: String = number.chars().filter(|c| c.is_ascii_digit()).collect();
        if digits.len() < 4 { return None; }
        if digits.starts_with('4') { return Some("visa".into()); }
        let two = &digits[..2];
        if matches!(two, "51" | "52" | "53" | "54" | "55") { return Some("mastercard".into()); }
        if matches!(two, "34" | "37") { return Some("amex".into()); }
        if matches!(two, "60" | "65") { return Some("discover".into()); }
        let four = &digits[..4];
        if matches!(four, "3528" | "3529") || (digits[..4].parse::<u32>().unwrap_or(0) >= 3528 && digits[..4].parse::<u32>().unwrap_or(0) <= 3589) {
            return Some("jcb".into());
        }
        if matches!(two, "36" | "38") || digits.starts_with("300") || digits.starts_with("305") {
            return Some("diners".into());
        }
        None
    })
}

// ── IBAN validation ──────────────────────────────────────────────

#[pyfunction]
#[pyo3(signature = (iban))]
fn validate_iban(py: Python<'_>, iban: String) -> bool {
    py.allow_threads(|| {
        let cleaned: String = iban.chars().filter(|c| !c.is_whitespace()).collect();
        if cleaned.len() < 5 || cleaned.len() > 34 { return false; }
        // Check country code (2 letters) + check digits (2 digits)
        if !cleaned[..2].chars().all(|c| c.is_ascii_uppercase()) { return false; }
        if !cleaned[2..4].chars().all(|c| c.is_ascii_digit()) { return false; }
        // Move first 4 chars to end
        let rearranged = format!("{}{}", &cleaned[4..], &cleaned[..4]);
        // Convert letters to numbers (A=10, B=11, ...)
        let mut number_str = String::new();
        for c in rearranged.chars() {
            if c.is_ascii_digit() {
                number_str.push(c);
            } else if c.is_ascii_uppercase() {
                number_str.push_str(&((c as u32 - 'A' as u32 + 10).to_string()));
            } else {
                return false;
            }
        }
        // Mod 97 check
        let mut remainder = 0u32;
        for chunk in number_str.as_bytes().chunks(7) {
            let s = format!("{}{}", remainder, std::str::from_utf8(chunk).unwrap_or(""));
            remainder = s.parse::<u64>().unwrap_or(0) as u32 % 97;
        }
        remainder == 1
    })
}

// Format IBAN with spaces every 4 characters
#[pyfunction]
#[pyo3(signature = (iban))]
fn format_iban(py: Python<'_>, iban: String) -> String {
    py.allow_threads(|| {
        let cleaned: String = iban.chars().filter(|c| !c.is_whitespace()).collect();
        cleaned.as_bytes()
            .chunks(4)
            .map(|chunk| std::str::from_utf8(chunk).unwrap_or(""))
            .collect::<Vec<_>>()
            .join(" ")
    })
}

// ── HTML sanitization ────────────────────────────────────────────

// Sanitize HTML using ammonia (allowlist-based, XSS prevention)
#[pyfunction]
#[pyo3(signature = (html))]
fn sanitize_html(py: Python<'_>, html: String) -> String {
    py.allow_threads(|| ammonia::clean(&html))
}

// Sanitize with custom allowed tags
#[pyfunction]
#[pyo3(signature = (html, allowed_tags))]
fn sanitize_html_custom(py: Python<'_>, html: String, allowed_tags: Vec<String>) -> String {
    py.allow_threads(|| {
        let mut builder = ammonia::Builder::new();
        let tags: std::collections::HashSet<&str> = allowed_tags.iter().map(|s| s.as_str()).collect();
        builder.tags(tags);
        builder.clean(&html).to_string()
    })
}

// Strip ALL HTML tags, return plain text
#[pyfunction]
#[pyo3(signature = (html))]
fn strip_html_tags(py: Python<'_>, html: String) -> String {
    py.allow_threads(|| {
        ammonia::Builder::new()
            .tags(std::collections::HashSet::new())
            .clean(&html)
            .to_string()
    })
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    // Luhn / credit card
    m.add_function(wrap_pyfunction!(luhn_check, m)?)?;
    m.add_function(wrap_pyfunction!(card_type, m)?)?;
    // IBAN
    m.add_function(wrap_pyfunction!(validate_iban, m)?)?;
    m.add_function(wrap_pyfunction!(format_iban, m)?)?;
    // HTML sanitization
    m.add_function(wrap_pyfunction!(sanitize_html, m)?)?;
    m.add_function(wrap_pyfunction!(sanitize_html_custom, m)?)?;
    m.add_function(wrap_pyfunction!(strip_html_tags, m)?)?;
    Ok(())
}
