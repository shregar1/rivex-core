//! Fast ISO 8601 and HTTP-date parsing -- 10-20x faster than Python datetime.

use pyo3::prelude::*;

use chrono::{DateTime, Datelike, NaiveDate, NaiveDateTime, NaiveTime, Timelike, Utc};
use std::time::SystemTime;

// ---------------------------------------------------------------------------
// ISO 8601 parsing
// ---------------------------------------------------------------------------

/// Parse an ISO 8601 datetime string into its component parts.
///
/// Args:
///     text: An ISO 8601 formatted datetime string (e.g. "2024-01-15T10:30:00Z",
///           "2024-01-15T10:30:00+05:30", "2024-01-15T10:30:00.123456Z").
///
/// Returns:
///     tuple: (year, month, day, hour, minute, second, microsecond, utc_offset_seconds)
///            where utc_offset_seconds is None for naive datetimes.
///
/// Raises:
///     ValueError: If the string is not a valid ISO 8601 datetime.
#[pyfunction]
pub fn parse_iso8601(
    text: &str,
) -> PyResult<(i32, u32, u32, u32, u32, u32, u32, Option<i32>)> {
    // Try parsing with timezone first (most common for ISO 8601)
    if let Ok(dt) = DateTime::parse_from_rfc3339(text) {
        let offset_secs = dt.offset().local_minus_utc();
        return Ok((
            dt.year(),
            dt.month(),
            dt.day(),
            dt.hour(),
            dt.minute(),
            dt.second(),
            dt.nanosecond() / 1_000, // nanoseconds -> microseconds
            Some(offset_secs),
        ));
    }

    // Try common ISO 8601 variants with offset
    for fmt in &[
        "%Y-%m-%dT%H:%M:%S%.f%:z",
        "%Y-%m-%dT%H:%M:%S%:z",
        "%Y-%m-%dT%H:%M:%S%.f%z",
        "%Y-%m-%dT%H:%M:%S%z",
    ] {
        if let Ok(dt) = DateTime::parse_from_str(text, fmt) {
            let offset_secs = dt.offset().local_minus_utc();
            return Ok((
                dt.year(),
                dt.month(),
                dt.day(),
                dt.hour(),
                dt.minute(),
                dt.second(),
                dt.nanosecond() / 1_000,
                Some(offset_secs),
            ));
        }
    }

    // Try naive (no timezone) variants
    for fmt in &[
        "%Y-%m-%dT%H:%M:%S%.f",
        "%Y-%m-%dT%H:%M:%S",
        "%Y-%m-%d %H:%M:%S%.f",
        "%Y-%m-%d %H:%M:%S",
    ] {
        if let Ok(dt) = NaiveDateTime::parse_from_str(text, fmt) {
            return Ok((
                dt.year(),
                dt.month() as u32,
                dt.day(),
                dt.hour(),
                dt.minute(),
                dt.second(),
                dt.nanosecond() / 1_000,
                None,
            ));
        }
    }

    Err(pyo3::exceptions::PyValueError::new_err(format!(
        "invalid ISO 8601 datetime: {}",
        text
    )))
}

// ---------------------------------------------------------------------------
// ISO 8601 formatting
// ---------------------------------------------------------------------------

/// Format date/time components into an ISO 8601 string.
///
/// Args:
///     year: Year (e.g. 2024).
///     month: Month (1-12).
///     day: Day (1-31).
///     hour: Hour (0-23).
///     minute: Minute (0-59).
///     second: Second (0-59).
///     microsecond: Microsecond (0-999999), defaults to 0.
///     utc: If true (default), append "Z" suffix for UTC.
///
/// Returns:
///     str: ISO 8601 formatted datetime string.
///
/// Raises:
///     ValueError: If the date/time components are invalid.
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
    let date = NaiveDate::from_ymd_opt(year, month, day).ok_or_else(|| {
        pyo3::exceptions::PyValueError::new_err(format!(
            "invalid date: {}-{}-{}",
            year, month, day
        ))
    })?;
    let time =
        NaiveTime::from_hms_micro_opt(hour, minute, second, microsecond).ok_or_else(|| {
            pyo3::exceptions::PyValueError::new_err(format!(
                "invalid time: {}:{}:{}.{}",
                hour, minute, second, microsecond
            ))
        })?;
    let dt = NaiveDateTime::new(date, time);

    if utc {
        let utc_dt: DateTime<Utc> = DateTime::from_naive_utc_and_offset(dt, Utc);
        Ok(utc_dt.to_rfc3339_opts(chrono::SecondsFormat::Micros, true))
    } else {
        // Format without timezone suffix
        if microsecond > 0 {
            Ok(dt.format("%Y-%m-%dT%H:%M:%S%.6f").to_string())
        } else {
            Ok(dt.format("%Y-%m-%dT%H:%M:%S").to_string())
        }
    }
}

// ---------------------------------------------------------------------------
// Timestamp conversions
// ---------------------------------------------------------------------------

/// Convert a Unix timestamp (seconds since epoch) to an ISO 8601 string.
///
/// Args:
///     timestamp: Unix timestamp as a float (supports fractional seconds).
///     utc: If true (default), format as UTC with "Z" suffix.
///
/// Returns:
///     str: ISO 8601 formatted datetime string.
///
/// Raises:
///     ValueError: If the timestamp is out of range.
#[pyfunction]
#[pyo3(signature = (timestamp, utc=true))]
pub fn timestamp_to_iso(timestamp: f64, utc: bool) -> PyResult<String> {
    let secs = timestamp.trunc() as i64;
    let nanos = ((timestamp.fract()) * 1_000_000_000.0).round() as u32;

    let dt = DateTime::from_timestamp(secs, nanos).ok_or_else(|| {
        pyo3::exceptions::PyValueError::new_err(format!(
            "timestamp out of range: {}",
            timestamp
        ))
    })?;

    if utc {
        Ok(dt.to_rfc3339_opts(chrono::SecondsFormat::Micros, true))
    } else {
        let naive = dt.naive_utc();
        let micros = naive.nanosecond() / 1_000;
        if micros > 0 {
            Ok(naive.format("%Y-%m-%dT%H:%M:%S%.6f").to_string())
        } else {
            Ok(naive.format("%Y-%m-%dT%H:%M:%S").to_string())
        }
    }
}

/// Convert an ISO 8601 datetime string to a Unix timestamp.
///
/// Args:
///     text: An ISO 8601 formatted datetime string. If no timezone is
///           specified, UTC is assumed.
///
/// Returns:
///     float: Unix timestamp (seconds since epoch, with fractional part).
///
/// Raises:
///     ValueError: If the string is not a valid ISO 8601 datetime.
#[pyfunction]
pub fn iso_to_timestamp(text: &str) -> PyResult<f64> {
    // Try with timezone
    if let Ok(dt) = DateTime::parse_from_rfc3339(text) {
        return Ok(dt.timestamp() as f64 + dt.timestamp_subsec_nanos() as f64 / 1_000_000_000.0);
    }

    for fmt in &[
        "%Y-%m-%dT%H:%M:%S%.f%:z",
        "%Y-%m-%dT%H:%M:%S%:z",
        "%Y-%m-%dT%H:%M:%S%.f%z",
        "%Y-%m-%dT%H:%M:%S%z",
    ] {
        if let Ok(dt) = DateTime::parse_from_str(text, fmt) {
            return Ok(
                dt.timestamp() as f64 + dt.timestamp_subsec_nanos() as f64 / 1_000_000_000.0,
            );
        }
    }

    // Naive -- assume UTC
    for fmt in &[
        "%Y-%m-%dT%H:%M:%S%.f",
        "%Y-%m-%dT%H:%M:%S",
        "%Y-%m-%d %H:%M:%S%.f",
        "%Y-%m-%d %H:%M:%S",
    ] {
        if let Ok(dt) = NaiveDateTime::parse_from_str(text, fmt) {
            let utc_dt: DateTime<Utc> = DateTime::from_naive_utc_and_offset(dt, Utc);
            return Ok(
                utc_dt.timestamp() as f64
                    + utc_dt.timestamp_subsec_nanos() as f64 / 1_000_000_000.0,
            );
        }
    }

    Err(pyo3::exceptions::PyValueError::new_err(format!(
        "invalid ISO 8601 datetime: {}",
        text
    )))
}

// ---------------------------------------------------------------------------
// Current time helpers
// ---------------------------------------------------------------------------

/// Return the current UTC time as an ISO 8601 string.
///
/// Uses `std::time::SystemTime` for the time source.
///
/// Returns:
///     str: Current UTC time in ISO 8601 format (e.g. "2024-01-15T10:30:00.123456Z").
#[pyfunction]
pub fn now_iso() -> String {
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .expect("system clock before epoch");
    let secs = now.as_secs() as i64;
    let nanos = now.subsec_nanos();
    let dt = DateTime::from_timestamp(secs, nanos).expect("current time out of range");
    dt.to_rfc3339_opts(chrono::SecondsFormat::Micros, true)
}

/// Return the current UTC time as a Unix timestamp.
///
/// Uses `std::time::SystemTime` for the time source.
///
/// Returns:
///     float: Current Unix timestamp with microsecond precision.
#[pyfunction]
pub fn now_timestamp() -> f64 {
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .expect("system clock before epoch");
    now.as_secs() as f64 + now.subsec_nanos() as f64 / 1_000_000_000.0
}

// ---------------------------------------------------------------------------
// HTTP-date (RFC 7231) parsing and formatting
// ---------------------------------------------------------------------------

/// Weekday and month name tables for HTTP-date formatting.
const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Parse an HTTP-date (RFC 7231) string.
///
/// Supports the preferred format: "Sun, 06 Nov 1994 08:49:37 GMT"
///
/// Args:
///     text: An HTTP-date formatted string.
///
/// Returns:
///     tuple: (year, month, day, hour, minute, second).
///
/// Raises:
///     ValueError: If the string is not a valid HTTP-date.
#[pyfunction]
pub fn parse_http_date(text: &str) -> PyResult<(i32, u32, u32, u32, u32, u32)> {
    // RFC 7231 preferred format: "Sun, 06 Nov 1994 08:49:37 GMT"
    if let Ok(dt) = NaiveDateTime::parse_from_str(text, "%a, %d %b %Y %H:%M:%S GMT") {
        return Ok((
            dt.year(),
            dt.month(),
            dt.day(),
            dt.hour(),
            dt.minute(),
            dt.second(),
        ));
    }

    // RFC 850 (obsolete): "Sunday, 06-Nov-94 08:49:37 GMT"
    if let Ok(dt) = NaiveDateTime::parse_from_str(text, "%A, %d-%b-%y %H:%M:%S GMT") {
        return Ok((
            dt.year(),
            dt.month(),
            dt.day(),
            dt.hour(),
            dt.minute(),
            dt.second(),
        ));
    }

    // ANSI C asctime(): "Sun Nov  6 08:49:37 1994"
    if let Ok(dt) = NaiveDateTime::parse_from_str(text, "%a %b %e %H:%M:%S %Y") {
        return Ok((
            dt.year(),
            dt.month(),
            dt.day(),
            dt.hour(),
            dt.minute(),
            dt.second(),
        ));
    }

    Err(pyo3::exceptions::PyValueError::new_err(format!(
        "invalid HTTP-date: {}",
        text
    )))
}

/// Format date/time components into an HTTP-date (RFC 7231) string.
///
/// The output format is the preferred IMF-fixdate:
/// "Sun, 06 Nov 1994 08:49:37 GMT"
///
/// Args:
///     year: Year (e.g. 1994).
///     month: Month (1-12).
///     day: Day (1-31).
///     hour: Hour (0-23).
///     minute: Minute (0-59).
///     second: Second (0-59).
///
/// Returns:
///     str: HTTP-date formatted string.
///
/// Raises:
///     ValueError: If the date/time components are invalid.
#[pyfunction]
pub fn format_http_date(
    year: i32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: u32,
) -> PyResult<String> {
    let date = NaiveDate::from_ymd_opt(year, month, day).ok_or_else(|| {
        pyo3::exceptions::PyValueError::new_err(format!(
            "invalid date: {}-{}-{}",
            year, month, day
        ))
    })?;
    let time = NaiveTime::from_hms_opt(hour, minute, second).ok_or_else(|| {
        pyo3::exceptions::PyValueError::new_err(format!(
            "invalid time: {}:{}:{}",
            hour, minute, second
        ))
    })?;
    let dt = NaiveDateTime::new(date, time);

    // chrono weekday: Mon=0 .. Sun=6
    let weekday = dt.weekday().num_days_from_monday() as usize;
    let month_idx = (month - 1) as usize;

    Ok(format!(
        "{}, {:02} {} {:04} {:02}:{:02}:{:02} GMT",
        WEEKDAYS[weekday], day, MONTHS[month_idx], year, hour, minute, second
    ))
}
