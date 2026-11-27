//! Metrics registry + render utility.

use once_cell::sync::Lazy;
use parking_lot::Mutex;
use std::sync::Arc;

use super::abstraction::UtilityTrait;
use crate::observability::dto::MetricsState;

pub struct MetricsUtil;

/// Global singleton metrics state. Lazily initialised on first
/// request through [`MetricsUtil::init`] or the first
/// `PrometheusMetricsMiddleware::new`.
pub(crate) static METRICS: Lazy<Mutex<Option<Arc<MetricsState>>>> =
    Lazy::new(|| Mutex::new(None));

impl MetricsUtil {
    /// Returns the global metrics state, or `None` if metrics
    /// aren't enabled. Cheap (Mutex + Arc clone on the hot path).
    pub(crate) fn state() -> Option<Arc<MetricsState>> {
        METRICS.lock().as_ref().cloned()
    }

    /// Initialise the Prometheus metrics state. Idempotent — calling
    /// twice is a no-op so the SDK can call this on every request
    /// to `set_metrics` without worrying about double registration.
    pub fn init() {
        let mut guard = METRICS.lock();
        if guard.is_none() {
            *guard = Some(Arc::new(MetricsState::new()));
        }
    }

    /// Render the current Prometheus `/metrics` body. Returns an
    /// empty `Vec` if metrics aren't enabled.
    pub fn render() -> Vec<u8> {
        Self::state().map(|s| s.render()).unwrap_or_default()
    }
}

impl UtilityTrait for MetricsUtil {
    fn utility_kind(&self) -> &'static str {
        "metrics"
    }
}
