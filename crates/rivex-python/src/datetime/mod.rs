//! Datetime PyO3 module functions and registration.

pub mod abstraction;
pub mod providers;

use pyo3::prelude::*;
use providers::chrono_provider::ChronoDatetimeProvider;
use providers::cron_tz_provider::CronTzProvider;
use providers::abstraction::{DatetimeExtProviderTrait, DatetimeProviderTrait};

#[pyfunction]
pub fn parse_iso8601(
    text: &str,
) -> PyResult<(i32, u32, u32, u32, u32, u32, u32, Option<i32>)> {
    let provider = ChronoDatetimeProvider::new();
    provider.parse_iso8601(text)
}

#[pyfunction]
#[pyo3(signature = (year, month, day, hour, minute, second, microsecond=0, utc=true))]
pub fn format_iso8601(
    year: i32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: u32,
    microsecond: u32,
    utc: bool,
) -> PyResult<String> {
    let provider = ChronoDatetimeProvider::new();
    provider.format_iso8601(year, month, day, hour, minute, second, microsecond, utc)
}

#[pyfunction]
#[pyo3(signature = (timestamp, utc=true))]
pub fn timestamp_to_iso(timestamp: f64, utc: bool) -> PyResult<String> {
    let provider = ChronoDatetimeProvider::new();
    provider.timestamp_to_iso(timestamp, utc)
}

#[pyfunction]
pub fn iso_to_timestamp(text: &str) -> PyResult<f64> {
    let provider = ChronoDatetimeProvider::new();
    provider.iso_to_timestamp(text)
}

#[pyfunction]
pub fn now_iso() -> String {
    let provider = ChronoDatetimeProvider::new();
    provider.now_iso()
}

#[pyfunction]
pub fn now_timestamp() -> f64 {
    let provider = ChronoDatetimeProvider::new();
    provider.now_timestamp()
}

#[pyfunction]
pub fn parse_http_date(text: &str) -> PyResult<(i32, u32, u32, u32, u32, u32)> {
    let provider = ChronoDatetimeProvider::new();
    provider.parse_http_date(text)
}

#[pyfunction]
pub fn format_http_date(
    year: i32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: u32,
) -> PyResult<String> {
    let provider = ChronoDatetimeProvider::new();
    provider.format_http_date(year, month, day, hour, minute, second)
}

// ── Cron & Timezone ──

#[pyfunction]
#[pyo3(signature = (expression, n=5))]
pub fn cron_next(py: Python<'_>, expression: String, n: usize) -> PyResult<Vec<String>> {
    let provider = CronTzProvider::new();
    provider.cron_next(py, expression, n)
}

#[pyfunction]
#[pyo3(signature = (expression))]
pub fn cron_validate(py: Python<'_>, expression: String) -> bool {
    let provider = CronTzProvider::new();
    provider.cron_validate(py, expression)
}

#[pyfunction]
#[pyo3(signature = (expression))]
pub fn cron_describe(py: Python<'_>, expression: String) -> PyResult<String> {
    let provider = CronTzProvider::new();
    provider.cron_describe(py, expression)
}

#[pyfunction]
#[pyo3(signature = (datetime_str, from_tz, to_tz))]
pub fn convert_timezone(
    py: Python<'_>,
    datetime_str: String,
    from_tz: String,
    to_tz: String,
) -> PyResult<String> {
    let provider = CronTzProvider::new();
    provider.convert_timezone(py, datetime_str, from_tz, to_tz)
}

#[pyfunction]
#[pyo3(signature = ())]
pub fn list_timezones(py: Python<'_>) -> Vec<String> {
    let provider = CronTzProvider::new();
    provider.list_timezones(py)
}

#[pyfunction]
#[pyo3(signature = (timezone))]
pub fn now_in_timezone(py: Python<'_>, timezone: String) -> PyResult<String> {
    let provider = CronTzProvider::new();
    provider.now_in_timezone(py, timezone)
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(parse_iso8601, m)?)?;
    m.add_function(wrap_pyfunction!(format_iso8601, m)?)?;
    m.add_function(wrap_pyfunction!(timestamp_to_iso, m)?)?;
    m.add_function(wrap_pyfunction!(iso_to_timestamp, m)?)?;
    m.add_function(wrap_pyfunction!(now_iso, m)?)?;
    m.add_function(wrap_pyfunction!(now_timestamp, m)?)?;
    m.add_function(wrap_pyfunction!(parse_http_date, m)?)?;
    m.add_function(wrap_pyfunction!(format_http_date, m)?)?;
    m.add_function(wrap_pyfunction!(cron_next, m)?)?;
    m.add_function(wrap_pyfunction!(cron_validate, m)?)?;
    m.add_function(wrap_pyfunction!(cron_describe, m)?)?;
    m.add_function(wrap_pyfunction!(convert_timezone, m)?)?;
    m.add_function(wrap_pyfunction!(list_timezones, m)?)?;
    m.add_function(wrap_pyfunction!(now_in_timezone, m)?)?;
    Ok(())
}
