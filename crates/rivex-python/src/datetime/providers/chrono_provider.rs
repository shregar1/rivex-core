//! Chrono-based DatetimeProvider implementation.

use chrono::{DateTime, Datelike, NaiveDate, NaiveDateTime, NaiveTime, Timelike, Utc};
use pyo3::prelude::*;
use std::time::SystemTime;

use super::abstraction::DatetimeProviderTrait;

const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

pub struct ChronoDatetimeProvider;

impl ChronoDatetimeProvider {
    pub fn new() -> Self {
        Self
    }
}

impl Default for ChronoDatetimeProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl DatetimeProviderTrait for ChronoDatetimeProvider {
    fn parse_iso8601(
        &self,
        text: &str,
    ) -> PyResult<(i32, u32, u32, u32, u32, u32, u32, Option<i32>)> {
        if let Ok(dt) = DateTime::parse_from_rfc3339(text) {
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

    fn format_iso8601(
        &self,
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
            if microsecond > 0 {
                Ok(dt.format("%Y-%m-%dT%H:%M:%S%.6f").to_string())
            } else {
                Ok(dt.format("%Y-%m-%dT%H:%M:%S").to_string())
            }
        }
    }

    fn timestamp_to_iso(&self, timestamp: f64, utc: bool) -> PyResult<String> {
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

    fn iso_to_timestamp(&self, text: &str) -> PyResult<f64> {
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

    fn now_iso(&self) -> String {
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .expect("system clock before epoch");
        let secs = now.as_secs() as i64;
        let nanos = now.subsec_nanos();
        let dt = DateTime::from_timestamp(secs, nanos).expect("current time out of range");
        dt.to_rfc3339_opts(chrono::SecondsFormat::Micros, true)
    }

    fn now_timestamp(&self) -> f64 {
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .expect("system clock before epoch");
        now.as_secs() as f64 + now.subsec_nanos() as f64 / 1_000_000_000.0
    }

    fn parse_http_date(&self, text: &str) -> PyResult<(i32, u32, u32, u32, u32, u32)> {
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

    fn format_http_date(
        &self,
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

        let weekday = dt.weekday().num_days_from_monday() as usize;
        let month_idx = (month - 1) as usize;

        Ok(format!(
            "{}, {:02} {} {:04} {:02}:{:02}:{:02} GMT",
            WEEKDAYS[weekday], day, MONTHS[month_idx], year, hour, minute, second
        ))
    }
}
