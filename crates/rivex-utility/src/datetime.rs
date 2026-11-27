//! Datetime / HTTP-date utility.

use bytes::Bytes;

use crate::abstraction::UtilityTrait;

/// Datetime utility facade.
///
/// Provides the canonical HTTP-date encoding used in
/// `Date` / `Last-Modified` / `If-Modified-Since` headers,
/// plus the underlying Unix-timestamp / Gregorian-date
/// conversions.
pub struct DateTimeUtil;

impl DateTimeUtil {
    /// Encode the current wall-clock time as an HTTP-date
    /// (RFC 7231) `Bytes` payload, e.g. `"Thu, 01 Jan 1970
    /// 00:00:00 GMT"`.
    pub fn encode_now() -> Bytes {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        Bytes::from(Self::http_date(secs))
    }

    /// Convert a Unix timestamp (seconds since the epoch) to an
    /// HTTP-date string (RFC 7231 IMF-fixdate):
    /// `"Sun, 06 Nov 1994 08:49:37 GMT"`.
    pub fn http_date(unix_secs: u64) -> String {
        use std::fmt::Write;
        const WEEKDAYS: &[&str] =
            &["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
        const MONTHS: &[&str] = &[
            "Jan", "Feb", "Mar", "Apr", "May", "Jun",
            "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];

        let days = unix_secs / 86_400;
        let time_secs = unix_secs % 86_400;
        let hours = time_secs / 3_600;
        let minutes = (time_secs % 3_600) / 60;
        let seconds = time_secs % 60;

        // epoch = 1970-01-01 = Thursday (WEEKDAYS index 3).
        let weekday = ((days + 3) % 7) as usize;

        let mut year: i64 = 1970;
        let mut remaining = days as i64;
        loop {
            let days_in_year = if Self::is_leap(year) { 366 } else { 365 };
            if remaining < days_in_year {
                break;
            }
            remaining -= days_in_year;
            year += 1;
        }
        let month_days = if Self::is_leap(year) {
            [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
        } else {
            [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
        };
        let mut month = 0usize;
        for (i, &md) in month_days.iter().enumerate() {
            if remaining < md {
                month = i;
                break;
            }
            remaining -= md;
        }
        let day = remaining + 1;

        let mut out = String::with_capacity(29);
        let _ = write!(
            out,
            "{}, {:02} {} {:04} {:02}:{:02}:{:02} GMT",
            WEEKDAYS[weekday],
            day,
            MONTHS[month],
            year,
            hours,
            minutes,
            seconds,
        );
        out
    }

    /// Is the given Gregorian year a leap year?
    pub fn is_leap(y: i64) -> bool {
        (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
    }
}

impl UtilityTrait for DateTimeUtil {
    fn utility_kind(&self) -> &'static str {
        "datetime"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoch_is_thursday() {
        // 1970-01-01 is a Thursday.
        assert_eq!(DateTimeUtil::http_date(0), "Thu, 01 Jan 1970 00:00:00 GMT");
    }

    #[test]
    fn known_timestamp() {
        // 1994-11-06T08:49:37Z was a Sunday.
        assert_eq!(
            DateTimeUtil::http_date(784_111_777),
            "Sun, 06 Nov 1994 08:49:37 GMT"
        );
    }

    #[test]
    fn leap_years() {
        assert!(DateTimeUtil::is_leap(2000));
        assert!(!DateTimeUtil::is_leap(1900));
        assert!(DateTimeUtil::is_leap(2024));
        assert!(!DateTimeUtil::is_leap(2023));
    }

    #[test]
    fn encode_now_returns_valid_format() {
        let bytes = DateTimeUtil::encode_now();
        let s = std::str::from_utf8(&bytes).expect("valid utf-8");
        // `Sun, 06 Nov 1994 08:49:37 GMT` — 29 chars
        assert!(s.len() == 29, "expected 29-char HTTP date, got: {s:?}");
        assert!(s.ends_with(" GMT"));
        let parts: Vec<&str> = s.split(' ').collect();
        assert_eq!(parts.len(), 6, "expected 6 space-separated parts, got: {s:?}");
    }

    #[test]
    fn utility_kind() {
        assert_eq!(DateTimeUtil.utility_kind(), "datetime");
    }
}
