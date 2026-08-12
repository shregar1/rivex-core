//! Cron & Timezone ext provider implementation.

use pyo3::prelude::*;

use super::abstraction::DatetimeExtProviderTrait;

pub struct CronTzProvider;

impl CronTzProvider {
    pub fn new() -> Self {
        Self
    }
}

impl Default for CronTzProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl DatetimeExtProviderTrait for CronTzProvider {
    fn cron_next(&self, py: Python<'_>, expression: String, n: usize) -> PyResult<Vec<String>> {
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

    fn cron_validate(&self, py: Python<'_>, expression: String) -> bool {
        py.allow_threads(|| croner::Cron::new(&expression).parse().is_ok())
    }

    fn cron_describe(&self, py: Python<'_>, expression: String) -> PyResult<String> {
        py.allow_threads(|| {
            let cron = croner::Cron::new(&expression).parse().map_err(|e| {
                pyo3::exceptions::PyValueError::new_err(format!("invalid cron: {}", e))
            })?;
            Ok(cron.pattern.to_string())
        })
    }

    fn convert_timezone(
        &self,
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

    fn list_timezones(&self, _py: Python<'_>) -> Vec<String> {
        chrono_tz::TZ_VARIANTS
            .iter()
            .map(|tz| tz.name().to_string())
            .collect()
    }

    fn now_in_timezone(&self, py: Python<'_>, timezone: String) -> PyResult<String> {
        py.allow_threads(|| {
            let tz: chrono_tz::Tz = timezone.parse().map_err(|_| {
                pyo3::exceptions::PyValueError::new_err(format!("invalid timezone: {}", timezone))
            })?;
            let now = chrono::Utc::now().with_timezone(&tz);
            Ok(now.format("%Y-%m-%dT%H:%M:%S%:z").to_string())
        })
    }
}
