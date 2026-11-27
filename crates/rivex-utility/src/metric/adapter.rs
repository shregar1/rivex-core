//! Adapter registry metric.

use std::sync::Mutex;

use serde::Serialize;

use super::abstraction::MetricUtilityTrait;

/// Registration info for a protocol adapter mounted on the
/// app.
#[derive(Clone, Debug, Serialize)]
pub struct AdapterInfo {
    pub name: String,
    pub protocol: String,
    pub healthy: bool,
    pub detail: String,
    pub started_at: f64,
}

/// Live registry of protocol adapters. Each adapter (REST, WS,
/// WebRTC, gRPC) registers itself on init and the admin
/// dashboard reads the registry to render the adapter
/// overview.
pub struct AdapterRegistry {
    pub(crate) adapters: Mutex<Vec<AdapterInfo>>,
}

impl AdapterRegistry {
    pub fn register(&self, name: &str, protocol: &str, detail: &str) {
        let mut adps = self.adapters.lock().unwrap();
        adps.push(AdapterInfo {
            name: name.to_string(),
            protocol: protocol.to_string(),
            healthy: true,
            detail: detail.to_string(),
            started_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs_f64(),
        });
    }

    pub fn set_healthy(&self, name: &str, healthy: bool) {
        let mut adps = self.adapters.lock().unwrap();
        if let Some(a) = adps.iter_mut().find(|a| a.name == name) {
            a.healthy = healthy;
        }
    }

    pub fn list(&self) -> Vec<AdapterInfo> {
        let adps = self.adapters.lock().unwrap();
        adps.clone()
    }

    pub fn count(&self) -> usize {
        let adps = self.adapters.lock().unwrap();
        adps.len()
    }
}

impl Default for AdapterRegistry {
    fn default() -> Self {
        Self {
            adapters: Mutex::new(Vec::with_capacity(8)),
        }
    }
}

impl MetricUtilityTrait for AdapterRegistry {
    fn metric_kind(&self) -> &'static str {
        "adapter_registry"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn adapter_registry() {
        let reg = AdapterRegistry::default();
        reg.register("rest", "REST", "via routes");
        reg.register("ws", "WebSocket", "via ws_manager");
        assert_eq!(reg.count(), 2);
        reg.set_healthy("ws", false);
        let list = reg.list();
        assert!(!list.iter().find(|a| a.name == "ws").unwrap().healthy);
    }
    #[test]
    fn metric_kind() {
        assert_eq!(AdapterRegistry::default().metric_kind(), "adapter_registry");
    }
}
