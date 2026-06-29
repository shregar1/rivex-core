use std::sync::Arc;
use std::sync::Mutex;

use bytes::Bytes;

/// Pre-computed HTTP `Date` header value, updated once per second.
///
/// Spawns a background thread that refreshes the cached value every
/// 1000 ms so hot-path responses can insert `date: <cached>` without
/// formatting a `DateTime` on every request.
pub struct DateHeader {
    inner: Arc<Mutex<Inner>>,
}

struct Inner {
    value: Bytes,
}

impl DateHeader {
    /// Start a background thread that writes the current HTTP-date
    /// into the shared slot every second. The returned handle lets
    /// you read the latest value cheaply.
    pub fn spawn() -> Self {
        let inner = Arc::new(Mutex::new(Inner {
            value: encode_now(),
        }));
        let inner_clone = inner.clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(std::time::Duration::from_secs(1));
            let new_value = encode_now();
            if let Ok(mut guard) = inner_clone.lock() {
                guard.value = new_value;
            }
        });
        Self { inner }
    }

    /// Return the current cached `Date` header value as bytes
    /// (e.g. `b"Sun, 06 Nov 1994 08:49:37 GMT"`).
    pub fn as_bytes(&self) -> Bytes {
        let guard = self.inner.lock().expect("DateHeader lock poisoned");
        guard.value.clone()
    }
}

fn encode_now() -> Bytes {
    use std::time::SystemTime;
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default();
    let secs = now.as_secs();
    // HTTP-date format: "Thu, 01 Jan 1970 00:00:00 GMT"
    // We pre-compute from Unix timestamp using a simple algorithm
    let s = http_date(secs);
    Bytes::from(s)
}

/// Convert Unix timestamp to HTTP-date string.
fn http_date(unix_secs: u64) -> String {
    use std::fmt::Write;
    // Days of week
    const WEEKDAYS: &[&str] = &["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    // Months
    const MONTHS: &[&str] = &[
        "Jan", "Feb", "Mar", "Apr", "May", "Jun",
        "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];

    //  days since epoch
    let days = unix_secs / 86400;
    let time_secs = unix_secs % 86400;
    let hours = time_secs / 3600;
    let minutes = (time_secs % 3600) / 60;
    let seconds = time_secs % 60;

    // Compute weekday (epoch was Thursday = index 3 in 0=Mon..6=Sun)
    let weekday = ((days + 3) % 7) as usize;

    // Year/month/day from days since epoch
    let mut y = 1970i64;
    let mut remaining = days as i64;
    loop {
        let days_in_year = if is_leap(y) { 366 } else { 365 };
        if remaining < days_in_year {
            break;
        }
        remaining -= days_in_year;
        y += 1;
    }
    let month_days = if is_leap(y) {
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
    write!(
        out,
        "{}, {:02} {} {:04} {:02}:{:02}:{:02} GMT",
        WEEKDAYS[weekday],
        day,
        MONTHS[month],
        y,
        hours,
        minutes,
        seconds,
    )
    .ok();
    out
}

fn is_leap(y: i64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_date_header_format() {
        let dh = DateHeader::spawn();
        let val = dh.as_bytes();
        let s = std::str::from_utf8(&val).unwrap();
        assert!(s.ends_with(" GMT"), "bad date: {s}");
        assert_eq!(s.len(), 29, "HTTP-date must be 29 chars: {s}");
    }

    #[test]
    fn test_http_date_epoch() {
        let s = http_date(0);
        assert_eq!(s, "Thu, 01 Jan 1970 00:00:00 GMT");
    }

    #[test]
    fn test_http_date_known() {
        let s = http_date(1700000000);
        // Tue, 14 Nov 2023 22:13:20 GMT
        assert!(s.contains("Nov"));
        assert!(s.contains("2023"));
    }
}
