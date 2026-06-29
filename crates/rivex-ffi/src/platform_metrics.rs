//! C ABI FFI bindings for the shared platform metrics store.
//!
//! These functions let Go (via CGo), Ruby (via FFI gem), and any
//! other language with C interop read the PlatformMetrics singleton
//! that lives in the Rust runtime.  Each function returns a
//! heap-allocated C string or struct that the caller must free with
//! the corresponding `rivex_*_free` function.

use std::ffi::{CStr, CString};
use std::os::raw::c_char;

use rivex_http::platform_metrics as pm;

// ---------------------------------------------------------------------------
// HTTP route metrics
// ---------------------------------------------------------------------------

/// Returns a JSON string with all HTTP route metrics.
/// Caller must free with `rivex_string_free`.
#[no_mangle]
pub extern "C" fn rivex_platform_http_metrics_json() -> *mut c_char {
    let pm = pm::global();
    let snapshot = pm.http_routes_snapshot();
    let json = serde_json::to_string(&snapshot).unwrap_or_else(|_| "[]".into());
    CString::new(json).unwrap_or_default().into_raw()
}

/// Count of HTTP routes tracked by the platform metrics.
#[no_mangle]
pub extern "C" fn rivex_platform_http_route_count() -> i32 {
    let pm = pm::global();
    pm.http.lock().unwrap().len() as i32
}

/// Observe an HTTP request on a given route.
#[no_mangle]
pub unsafe extern "C" fn rivex_platform_http_observe(
    method: *const c_char,
    path: *const c_char,
    status: i32,
    latency_ms: f64,
) {
    if method.is_null() || path.is_null() {
        return;
    }
    let method = match unsafe { CStr::from_ptr(method) }.to_str() {
        Ok(m) => m,
        Err(_) => return,
    };
    let path = match unsafe { CStr::from_ptr(path) }.to_str() {
        Ok(p) => p,
        Err(_) => return,
    };
    let pm = pm::global();
    let route = pm.http_route(method, path);
    route.observe(status as u16, latency_ms);
}

/// Record an HTTP status code distribution (returns JSON).
#[no_mangle]
pub extern "C" fn rivex_platform_status_breakdown_json() -> *mut c_char {
    let pm = pm::global();
    let snapshot = pm.http_routes_snapshot();
    let mut statuses: std::collections::HashMap<String, u64> = std::collections::HashMap::new();
    for route in &snapshot {
        let key_4xx = format!("{}xx", 4);
        let key_5xx = format!("{}xx", 5);
        *statuses.entry(key_4xx).or_insert(0) += route.errors_4xx;
        *statuses.entry(key_5xx).or_insert(0) += route.errors_5xx;
        let ok = route.requests.saturating_sub(route.errors_4xx + route.errors_5xx);
        *statuses.entry("2xx".into()).or_insert(0) += ok;
    }
    let json = serde_json::to_string(&statuses).unwrap_or_else(|_| "{}".into());
    CString::new(json).unwrap_or_default().into_raw()
}

// ---------------------------------------------------------------------------
// WebSocket metrics
// ---------------------------------------------------------------------------

/// Returns a JSON string with all WebSocket metrics.
#[no_mangle]
pub extern "C" fn rivex_platform_ws_metrics_json() -> *mut c_char {
    let pm = pm::global();
    let s = pm.websocket.snapshot();
    let json = serde_json::to_string(&s).unwrap_or_else(|_| "{}".into());
    CString::new(json).unwrap_or_default().into_raw()
}

/// Record a WebSocket connection.
#[no_mangle]
pub extern "C" fn rivex_platform_ws_connect() {
    pm::global().websocket.connect();
}

/// Record a WebSocket disconnection.
#[no_mangle]
pub extern "C" fn rivex_platform_ws_disconnect() {
    pm::global().websocket.disconnect();
}

/// Record a WebSocket message.
#[no_mangle]
pub extern "C" fn rivex_platform_ws_message(direction: i32, size: u64) {
    if direction == 0 {
        pm::global().websocket.message_in(size);
    } else {
        pm::global().websocket.message_out(size);
    }
}

// ---------------------------------------------------------------------------
// WebRTC metrics
// ---------------------------------------------------------------------------

/// Returns a JSON string with WebRTC metrics.
#[no_mangle]
pub extern "C" fn rivex_platform_webrtc_metrics_json() -> *mut c_char {
    let pm = pm::global();
    let s = pm.webrtc.snapshot();
    let json = serde_json::to_string(&s).unwrap_or_else(|_| "{}".into());
    CString::new(json).unwrap_or_default().into_raw()
}

// ---------------------------------------------------------------------------
// gRPC metrics
// ---------------------------------------------------------------------------

/// Returns a JSON string with gRPC metrics.
#[no_mangle]
pub extern "C" fn rivex_platform_grpc_metrics_json() -> *mut c_char {
    let pm = pm::global();
    let s = pm.grpc.snapshot();
    let json = serde_json::to_string(&s).unwrap_or_else(|_| "{}".into());
    CString::new(json).unwrap_or_default().into_raw()
}

/// Observe a gRPC call.
#[no_mangle]
pub unsafe extern "C" fn rivex_platform_grpc_observe(
    service: *const c_char,
    method: *const c_char,
    latency_ms: f64,
    is_error: i32,
) {
    if service.is_null() || method.is_null() {
        return;
    }
    let service = match unsafe { CStr::from_ptr(service) }.to_str() {
        Ok(s) => s,
        Err(_) => return,
    };
    let method = match unsafe { CStr::from_ptr(method) }.to_str() {
        Ok(m) => m,
        Err(_) => return,
    };
    pm::global().grpc.observe(service, method, latency_ms, is_error != 0);
}

// ---------------------------------------------------------------------------
// Adapter registry
// ---------------------------------------------------------------------------

/// Register a protocol adapter.  Returns 1 on success, 0 on alloc error.
#[no_mangle]
pub unsafe extern "C" fn rivex_platform_adapter_register(
    name: *const c_char,
    protocol: *const c_char,
    detail: *const c_char,
) -> i32 {
    if name.is_null() || protocol.is_null() {
        return 0;
    }
    let name = match unsafe { CStr::from_ptr(name) }.to_str() {
        Ok(n) => n,
        Err(_) => return 0,
    };
    let protocol = match unsafe { CStr::from_ptr(protocol) }.to_str() {
        Ok(p) => p,
        Err(_) => return 0,
    };
    let detail = if detail.is_null() {
        ""
    } else {
        match unsafe { CStr::from_ptr(detail) }.to_str() {
            Ok(d) => d,
            Err(_) => return 0,
        }
    };
    pm::global().adapters.register(name, protocol, detail);
    1
}

/// Set the health flag of a registered adapter.
///
/// `name` — the adapter name (must match what was passed to
/// `rivex_platform_adapter_register`).  `healthy` — 1 for healthy,
/// 0 for degraded / unhealthy.
#[no_mangle]
pub unsafe extern "C" fn rivex_platform_adapter_set_healthy(
    name: *const c_char,
    healthy: i32,
) {
    if name.is_null() {
        return;
    }
    let name = match unsafe { CStr::from_ptr(name) }.to_str() {
        Ok(n) => n,
        Err(_) => return,
    };
    pm::global().adapters.set_healthy(name, healthy != 0);
}

/// Returns the number of registered adapters.
#[no_mangle]
pub extern "C" fn rivex_platform_adapter_count() -> i32 {
    pm::global().adapters.count() as i32
}

/// Returns JSON array of all registered adapters.
#[no_mangle]
pub extern "C" fn rivex_platform_adapter_list_json() -> *mut c_char {
    let list = pm::global().adapters.list();
    let json = serde_json::to_string(&list).unwrap_or_else(|_| "[]".into());
    CString::new(json).unwrap_or_default().into_raw()
}

// ---------------------------------------------------------------------------
// E2E health summary
// ---------------------------------------------------------------------------

/// Returns a JSON summary of all adapter health statuses.
#[no_mangle]
pub extern "C" fn rivex_platform_health_json() -> *mut c_char {
    let list = pm::global().adapters.list();
    let mut health: std::collections::BTreeMap<&str, serde_json::Value> =
        std::collections::BTreeMap::new();
    let mut ok = true;
    for adp in &list {
        let status = if adp.healthy { "up" } else { "degraded" };
        health.insert(
            adp.protocol.as_str(),
            serde_json::json!({
                "status": status,
                "name": adp.name,
                "detail": adp.detail,
            }),
        );
        if !adp.healthy {
            ok = false;
        }
    }
    // Default entries for protocols not registered
    for proto in &["rest", "websocket", "webrtc", "grpc"] {
        if !health.contains_key(proto) {
            health.insert(
                proto,
                serde_json::json!({"status": "not mounted", "name": "", "detail": ""}),
            );
        }
    }
    let result = serde_json::json!({"ok": ok, "results": health});
    let json = serde_json::to_string(&result).unwrap_or_else(|_| "{}".into());
    CString::new(json).unwrap_or_default().into_raw()
}

// ---------------------------------------------------------------------------
// Platform info
// ---------------------------------------------------------------------------

/// Returns a JSON string with general platform info (uptime, route count, etc.).
#[no_mangle]
pub extern "C" fn rivex_platform_info_json() -> *mut c_char {
    let pm = pm::global();
    let info = serde_json::json!({
        "uptime_seconds": pm.uptime_secs(),
        "http_routes": pm.http.lock().unwrap().len(),
        "ws_active_connections": pm.websocket.active_connections.load(std::sync::atomic::Ordering::Relaxed),
        "webrtc_peers": pm.webrtc.total_peers.load(std::sync::atomic::Ordering::Relaxed),
        "grpc_calls": pm.grpc.methods.lock().unwrap().iter().map(|h| h.calls.load(std::sync::atomic::Ordering::Relaxed)).sum::<u64>(),
    });
    let json = serde_json::to_string(&info).unwrap_or_else(|_| "{}".into());
    CString::new(json).unwrap_or_default().into_raw()
}

// ---------------------------------------------------------------------------
// Reset (for testing / serverless cold-start)
// ---------------------------------------------------------------------------

/// Reset all platform counters to their default state.
/// Intended for test teardown and serverless cold-start scenarios.
#[no_mangle]
pub extern "C" fn rivex_platform_reset() {
    rivex_http::platform_metrics::reset();
}
