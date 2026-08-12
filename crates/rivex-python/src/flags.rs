use pyo3::prelude::*;
use pyo3::types::PyDict;
use rivex_middleware::flags::{FlagContext, FlagDefinition, FlagRegistry};
use std::collections::HashMap;

#[pyclass(name = "RustFlagRegistry")]
pub struct PyFlagRegistry {
    inner: FlagRegistry,
}

#[pymethods]
impl PyFlagRegistry {
    #[new]
    fn new() -> Self {
        PyFlagRegistry {
            inner: FlagRegistry::new(),
        }
    }

    fn set_environment(&self, env: &str) {
        self.inner.set_environment(env);
    }

    fn get_environment(&self) -> String {
        self.inner.get_environment()
    }

    #[pyo3(signature = (name, enabled, pct=None, envs=None))]
    fn set(&self, name: &str, enabled: bool, pct: Option<u32>, envs: Option<Vec<String>>) {
        let flag = FlagDefinition {
            enabled,
            percentage_rollout: pct,
            environments: envs,
            tenant_overrides: HashMap::new(),
            user_overrides: HashMap::new(),
        };
        self.inner.set(name, flag);
    }

    fn clear(&self) {
        self.inner.clear();
    }

    #[pyo3(signature = (name, ctx_dict=None))]
    fn is_enabled(&self, name: &str, ctx_dict: Option<&Bound<'_, PyDict>>) -> bool {
        let context = ctx_dict.map(|d| {
            let tenant_id = d.get_item("tenant_id").ok().flatten().and_then(|v| v.extract::<String>().ok());
            let user_id = d.get_item("user_id").ok().flatten().and_then(|v| v.extract::<String>().ok());
            let environment = d.get_item("environment").ok().flatten().and_then(|v| v.extract::<String>().ok());
            FlagContext {
                tenant_id,
                user_id,
                environment,
            }
        });
        self.inner.is_enabled(name, context.as_ref())
    }
}
