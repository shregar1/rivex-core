//! Request-id generation utility.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use super::abstraction::UtilityTrait;

pub struct RequestIdUtil;

static SEQ: AtomicU64 = AtomicU64::new(0);

impl RequestIdUtil {
    /// Mint a fresh, process-unique request id.
    ///
    /// Format: `req-{ts_ms}-{atomic_seq}`. Not cryptographically
    /// random; sufficient for log correlation within a single
    /// process.
    pub fn next() -> String {
        let seq = SEQ.fetch_add(1, Ordering::Relaxed);
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        format!("req-{ts}-{seq}")
    }
}

impl UtilityTrait for RequestIdUtil {
    fn utility_kind(&self) -> &'static str {
        "request_id"
    }
}
