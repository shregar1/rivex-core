pub trait FlagTrait: Send + Sync {
    /// Identifies the flag surface (e.g. "registry").
    fn flag_kind(&self) -> &'static str;
}

use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;


/// IEEE 802.3 CRC32 hash for percentage-rollout stability across SDKs.
pub struct Crc32;

impl Crc32 {
    /// Compute the CRC32 hash of `data`.
    pub fn hash(data: &[u8]) -> u32 {
        let mut crc = 0xFFFF_FFFFu32;
        for &byte in data {
            crc ^= u32::from(byte);
            for _ in 0..8 {
                let mask = (crc & 1).wrapping_neg();
                crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
            }
        }
        !crc
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FlagContext {
    pub tenant_id: Option<String>,
    pub user_id: Option<String>,
    pub environment: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FlagDefinition {
    pub enabled: bool,
    pub percentage_rollout: Option<u32>,
    pub environments: Option<Vec<String>>,
    #[serde(default)]
    pub tenant_overrides: HashMap<String, bool>,
    #[serde(default)]
    pub user_overrides: HashMap<String, bool>,
}

#[derive(Debug, Clone)]
pub struct FlagRegistry {
    flags: Arc<RwLock<HashMap<String, FlagDefinition>>>,
    environment: Arc<RwLock<String>>,
}

impl Default for FlagRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl FlagTrait for FlagRegistry {
    fn flag_kind(&self) -> &'static str {
        "registry"
    }
}

impl FlagRegistry {
    pub fn new() -> Self {
        Self {
            flags: Arc::new(RwLock::new(HashMap::new())),
            environment: Arc::new(RwLock::new("development".to_string())),
        }
    }

    pub fn set_environment(&self, env: &str) {
        *self.environment.write() = env.to_string();
    }

    pub fn get_environment(&self) -> String {
        self.environment.read().clone()
    }

    pub fn set(&self, name: &str, flag: FlagDefinition) {
        self.flags.write().insert(name.to_string(), flag);
    }

    pub fn clear(&self) {
        self.flags.write().clear();
    }

    pub fn snapshot(&self) -> HashMap<String, FlagDefinition> {
        self.flags.read().clone()
    }

    pub fn is_enabled(&self, name: &str, context: Option<&FlagContext>) -> bool {
        let flags = self.flags.read();
        let Some(flag) = flags.get(name) else {
            return false;
        };

        let empty_ctx = FlagContext::default();
        let ctx = context.unwrap_or(&empty_ctx);
        let current_env = ctx
            .environment
            .clone()
            .unwrap_or_else(|| self.environment.read().clone());

        // 1. Environment restriction
        if let Some(ref envs) = flag.environments {
            if !envs.contains(&current_env) {
                return false;
            }
        }

        // 2. User overrides
        if let Some(ref uid) = ctx.user_id {
            if let Some(&ovr) = flag.user_overrides.get(uid) {
                return ovr;
            }
        }

        // 3. Tenant overrides
        if let Some(ref tid) = ctx.tenant_id {
            if let Some(&ovr) = flag.tenant_overrides.get(tid) {
                return ovr;
            }
        }

        // 4. Percentage rollout
        if let Some(pct) = flag.percentage_rollout {
            let subject = ctx
                .user_id
                .as_deref()
                .or(ctx.tenant_id.as_deref())
                .unwrap_or("global");

            let hash_input = format!("{}:{}", name, subject);
            let bucket = Crc32::hash(hash_input.as_bytes()) % 100;
            return bucket < pct;
        }

        flag.enabled
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_flag_registry() {
        let registry = FlagRegistry::new();
        registry.set_environment("development");

        let mut flag = FlagDefinition {
            enabled: true,
            percentage_rollout: None,
            environments: Some(vec!["production".to_string()]),
            tenant_overrides: HashMap::new(),
            user_overrides: HashMap::new(),
        };

        registry.set("prod-feature", flag.clone());
        assert!(!registry.is_enabled("prod-feature", None));

        registry.set_environment("production");
        assert!(registry.is_enabled("prod-feature", None));

        flag.user_overrides.insert("u1".to_string(), false);
        registry.set("prod-feature", flag);

        let ctx = FlagContext {
            user_id: Some("u1".to_string()),
            tenant_id: None,
            environment: None,
        };
        assert!(!registry.is_enabled("prod-feature", Some(&ctx)));
    }
}
