//! Lock-free rolling latency percentiles using Exponential
//! Weighted Moving Average.

use std::sync::atomic::{AtomicU64, Ordering};

use super::abstraction::MetricUtilityTrait;

/// Lock-free rolling latency percentiles using EWMA.
///
/// Each quantile uses its own decay factor:
/// - p50: alpha = 0.1  (reacts faster to recent values)
/// - p95: alpha = 0.05 (smoother, long-term trend)
/// - p99: alpha = 0.01 (very smooth, extreme tail)
///
/// All operations are atomic (no locks on the hot path).
pub struct EwmaQuantiles {
    p50: AtomicU64,
    p95: AtomicU64,
    p99: AtomicU64,
}

impl EwmaQuantiles {
    fn encode(val_ms: f64) -> u64 {
        (val_ms * 1_000_000.0) as u64
    }

    fn decode(encoded: u64) -> f64 {
        encoded as f64 / 1_000_000.0
    }

    fn ewma(old: u64, new_ms: f64, alpha: f64) -> u64 {
        let old_ms = Self::decode(old);
        let updated = old_ms * (1.0 - alpha) + new_ms * alpha;
        Self::encode(updated)
    }

    /// Record a new latency observation in **milliseconds**.
    pub fn observe(&self, latency_ms: f64) {
        loop {
            let old = self.p50.load(Ordering::Relaxed);
            let new = Self::ewma(old, latency_ms, 0.1);
            if self.p50.compare_exchange(old, new, Ordering::Relaxed, Ordering::Relaxed).is_ok() {
                break;
            }
        }
        loop {
            let old = self.p95.load(Ordering::Relaxed);
            let new = Self::ewma(old, latency_ms, 0.05);
            if self.p95.compare_exchange(old, new, Ordering::Relaxed, Ordering::Relaxed).is_ok() {
                break;
            }
        }
        loop {
            let old = self.p99.load(Ordering::Relaxed);
            let new = Self::ewma(old, latency_ms, 0.01);
            if self.p99.compare_exchange(old, new, Ordering::Relaxed, Ordering::Relaxed).is_ok() {
                break;
            }
        }
    }

    pub fn p50_ms(&self) -> f64 { Self::decode(self.p50.load(Ordering::Relaxed)) }
    pub fn p95_ms(&self) -> f64 { Self::decode(self.p95.load(Ordering::Relaxed)) }
    pub fn p99_ms(&self) -> f64 { Self::decode(self.p99.load(Ordering::Relaxed)) }
}

impl Default for EwmaQuantiles {
    fn default() -> Self {
        Self {
            p50: AtomicU64::new(Self::encode(0.0)),
            p95: AtomicU64::new(Self::encode(0.0)),
            p99: AtomicU64::new(Self::encode(0.0)),
        }
    }
}

impl MetricUtilityTrait for EwmaQuantiles {
    fn metric_kind(&self) -> &'static str {
        "ewma"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ewma_quantiles() {
        let q = EwmaQuantiles::default();
        for _ in 0..1000 {
            q.observe(10.0);
        }
        assert!((q.p50_ms() - 10.0).abs() < 1.0);
        assert!((q.p95_ms() - 10.0).abs() < 1.0);
        assert!((q.p99_ms() - 10.0).abs() < 1.0);
    }
    #[test]
    fn metric_kind() {
        assert_eq!(EwmaQuantiles::default().metric_kind(), "ewma");
    }
}
