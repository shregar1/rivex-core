//! Tracing-subscriber setup utility.

use std::sync::Once;

use super::abstraction::UtilityTrait;

pub struct TracingUtil;

impl TracingUtil {
    /// Initialise the global `tracing-subscriber` JSON formatter.
    /// Safe to call multiple times — `try_init` swallows the
    /// "already initialised" error from a previous call.
    pub fn init() {
        static ONCE: Once = Once::new();
        ONCE.call_once(|| {
            let _ = tracing_subscriber::fmt()
                .with_target(false)
                .with_level(true)
                .json()
                .try_init();
        });
    }
}

impl UtilityTrait for TracingUtil {
    fn utility_kind(&self) -> &'static str {
        "tracing"
    }
}
