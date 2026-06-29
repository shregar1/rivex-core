use pyo3::prelude::*;

// ── Cron expression parser ───────────────────────────────────────

/// Parse a cron expression and return the next N fire times as ISO 8601 strings.
#[pyfunction]
#[pyo3(signature = (expression, n=5))]
fn cron_next(py: Python<'_>, expression: String, n: usize) -> PyResult<Vec<String>> {
    py.allow_threads(|| {
        let cron = croner::Cron::new(&expression).parse().map_err(|e| {
            pyo3::exceptions::PyValueError::new_err(format!("invalid cron: {}", e))
        })?;

        let times: Vec<String> = cron
            .iter_from(chrono::Utc::now())
            .take(n)
            .map(|t| t.to_rfc3339())
            .collect();

        Ok(times)
    })
}

/// Validate a cron expression.
#[pyfunction]
#[pyo3(signature = (expression))]
fn cron_validate(py: Python<'_>, expression: String) -> bool {
    py.allow_threads(|| croner::Cron::new(&expression).parse().is_ok())
}

/// Describe a cron expression in human-readable form.
#[pyfunction]
#[pyo3(signature = (expression))]
fn cron_describe(py: Python<'_>, expression: String) -> PyResult<String> {
    py.allow_threads(|| {
        let cron = croner::Cron::new(&expression).parse().map_err(|e| {
            pyo3::exceptions::PyValueError::new_err(format!("invalid cron: {}", e))
        })?;
        Ok(cron.pattern.to_string())
    })
}

// ── Timezone conversion ──────────────────────────────────────────

/// Convert an ISO 8601 timestamp from one timezone to another.
///
/// Example: convert_timezone("2024-01-15T10:30:00", "America/New_York", "Europe/London")
#[pyfunction]
#[pyo3(signature = (datetime_str, from_tz, to_tz))]
fn convert_timezone(
    py: Python<'_>,
    datetime_str: String,
    from_tz: String,
    to_tz: String,
) -> PyResult<String> {
    py.allow_threads(|| {
        let from: chrono_tz::Tz = from_tz.parse().map_err(|_| {
            pyo3::exceptions::PyValueError::new_err(format!("invalid timezone: {}", from_tz))
        })?;
        let to: chrono_tz::Tz = to_tz.parse().map_err(|_| {
            pyo3::exceptions::PyValueError::new_err(format!("invalid timezone: {}", to_tz))
        })?;

        // Try parsing as naive datetime (no timezone info)
        let naive = chrono::NaiveDateTime::parse_from_str(&datetime_str, "%Y-%m-%dT%H:%M:%S")
            .or_else(|_| {
                chrono::NaiveDateTime::parse_from_str(&datetime_str, "%Y-%m-%d %H:%M:%S")
            })
            .map_err(|e| {
                pyo3::exceptions::PyValueError::new_err(format!("invalid datetime: {}", e))
            })?;

        let from_dt = naive.and_local_timezone(from).earliest().ok_or_else(|| {
            pyo3::exceptions::PyValueError::new_err(
                "ambiguous or invalid datetime in source timezone",
            )
        })?;

        let to_dt = from_dt.with_timezone(&to);
        Ok(to_dt.format("%Y-%m-%dT%H:%M:%S%:z").to_string())
    })
}

/// List all available IANA timezone names.
#[pyfunction]
#[pyo3(signature = ())]
fn list_timezones(_py: Python<'_>) -> Vec<String> {
    chrono_tz::TZ_VARIANTS
        .iter()
        .map(|tz| tz.name().to_string())
        .collect()
}

/// Get the current time in a specific timezone as ISO 8601.
#[pyfunction]
#[pyo3(signature = (timezone))]
fn now_in_timezone(py: Python<'_>, timezone: String) -> PyResult<String> {
    py.allow_threads(|| {
        let tz: chrono_tz::Tz = timezone.parse().map_err(|_| {
            pyo3::exceptions::PyValueError::new_err(format!("invalid timezone: {}", timezone))
        })?;
        let now = chrono::Utc::now().with_timezone(&tz);
        Ok(now.format("%Y-%m-%dT%H:%M:%S%:z").to_string())
    })
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    // Cron
    m.add_function(wrap_pyfunction!(cron_next, m)?)?;
    m.add_function(wrap_pyfunction!(cron_validate, m)?)?;
    m.add_function(wrap_pyfunction!(cron_describe, m)?)?;
    // Timezone
    m.add_function(wrap_pyfunction!(convert_timezone, m)?)?;
    m.add_function(wrap_pyfunction!(list_timezones, m)?)?;
    m.add_function(wrap_pyfunction!(now_in_timezone, m)?)?;
    Ok(())
}
