//! Datetime and Cron provider traits.

use pyo3::prelude::*;

/// Trait defining the contract for ISO 8601 / HTTP-date formatting and parsing providers.
pub trait DatetimeProviderTrait: Send + Sync {
    fn parse_iso8601(&self, text: &str) -> PyResult<(i32, u32, u32, u32, u32, u32, u32, Option<i32>)>;
    fn format_iso8601(&self, year: i32, month: u32, day: u32, hour: u32, minute: u32, second: u32, microsecond: u32, utc: bool) -> PyResult<String>;
    fn timestamp_to_iso(&self, timestamp: f64, utc: bool) -> PyResult<String>;
    fn iso_to_timestamp(&self, text: &str) -> PyResult<f64>;
    fn now_iso(&self) -> String;
    fn now_timestamp(&self) -> f64;
    fn parse_http_date(&self, text: &str) -> PyResult<(i32, u32, u32, u32, u32, u32)>;
    fn format_http_date(&self, year: i32, month: u32, day: u32, hour: u32, minute: u32, second: u32) -> PyResult<String>;
}

/// Trait defining the contract for Cron parsing and timezone conversion providers.
pub trait DatetimeExtProviderTrait: Send + Sync {
    fn cron_next(&self, py: Python<'_>, expression: String, n: usize) -> PyResult<Vec<String>>;
    fn cron_validate(&self, py: Python<'_>, expression: String) -> bool;
    fn cron_describe(&self, py: Python<'_>, expression: String) -> PyResult<String>;
    fn convert_timezone(&self, py: Python<'_>, datetime_str: String, from_tz: String, to_tz: String) -> PyResult<String>;
    fn list_timezones(&self, py: Python<'_>) -> Vec<String>;
    fn now_in_timezone(&self, py: Python<'_>, timezone: String) -> PyResult<String>;
}
