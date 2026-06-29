//! PyO3 bindings for the shared platform metrics store.
//!
//! These Python-facing wrappers expose the global
//! ``PlatformMetrics`` singleton so Python code can read
//! HTTP/WS/WebRTC/gRPC metrics without running its own counters.

use pyo3::prelude::*;
use pyo3::types::PyDict;

use rivex_http::platform_metrics as pm;

// ---------------------------------------------------------------------------
// PyPlatformMetrics
// ---------------------------------------------------------------------------

/// Shared platform metrics store — read by the admin dashboard partials.
///
/// Every language SDK reads from the same Rust-backed singleton, so
/// metrics recorded from Go/Ruby/JS/CLI are visible in the Python
/// admin dashboard and vice-versa.
#[pyclass(name = "PyPlatformMetrics")]
pub struct PyPlatformMetrics;

#[pymethods]
impl PyPlatformMetrics {
    /// Returns info dict: uptime_seconds, http_routes, ws_active, etc.
    #[staticmethod]
    fn info(py: Python<'_>) -> PyResult<PyObject> {
        let m = pm::global();
        let grpc_total: u64 = m
            .grpc
            .methods
            .lock()
            .unwrap()
            .iter()
            .map(|h| h.calls.load(std::sync::atomic::Ordering::Relaxed))
            .sum();
        let d = PyDict::new_bound(py);
        d.set_item("uptime_seconds", m.uptime_secs())?;
        d.set_item("http_routes", m.http.lock().unwrap().len() as i64)?;
        d.set_item(
            "ws_active_connections",
            m.websocket.active_connections.load(std::sync::atomic::Ordering::Relaxed) as i64,
        )?;
        d.set_item(
            "webrtc_peers",
            m.webrtc.total_peers.load(std::sync::atomic::Ordering::Relaxed) as i64,
        )?;
        d.set_item("grpc_calls", grpc_total as i64)?;
        Ok(d.into())
    }

    // -- HTTP --

    #[staticmethod]
    fn http_observe(method: &str, path: &str, status: u16, latency_ms: f64) {
        let pm = pm::global();
        let route = pm.http_route(method, path);
        route.observe(status, latency_ms);
    }

    #[staticmethod]
    fn http_routes(py: Python<'_>) -> PyResult<Vec<PyObject>> {
        let snapshot = pm::global().http_routes_snapshot();
        let mut out = Vec::with_capacity(snapshot.len());
        for r in snapshot {
            let d = PyDict::new_bound(py);
            d.set_item("method", &r.method)?;
            d.set_item("path", &r.path)?;
            d.set_item("requests", r.requests as u64)?;
            d.set_item("errors_4xx", r.errors_4xx as u64)?;
            d.set_item("errors_5xx", r.errors_5xx as u64)?;
            d.set_item("latency_p50_ms", r.latency_p50_ms)?;
            d.set_item("latency_p95_ms", r.latency_p95_ms)?;
            d.set_item("latency_p99_ms", r.latency_p99_ms)?;
            out.push(d.into());
        }
        Ok(out)
    }

    #[staticmethod]
    fn http_status_breakdown(py: Python<'_>) -> PyResult<PyObject> {
        let snapshot = pm::global().http_routes_snapshot();
        let mut statuses: std::collections::HashMap<String, u64> =
            std::collections::HashMap::new();
        for route in &snapshot {
            *statuses.entry("4xx".into()).or_insert(0) += route.errors_4xx;
            *statuses.entry("5xx".into()).or_insert(0) += route.errors_5xx;
            let ok = route.requests.saturating_sub(route.errors_4xx + route.errors_5xx);
            *statuses.entry("2xx".into()).or_insert(0) += ok;
        }
        let d = PyDict::new_bound(py);
        for (k, v) in &statuses {
            d.set_item(k.as_str(), *v)?;
        }
        Ok(d.into())
    }

    // -- WebSocket --

    #[staticmethod]
    fn ws_connect() {
        pm::global().websocket.connect();
    }

    #[staticmethod]
    fn ws_disconnect() {
        pm::global().websocket.disconnect();
    }

    #[staticmethod]
    fn ws_message(direction: &str, size: u64) {
        if direction == "in" {
            pm::global().websocket.message_in(size);
        } else {
            pm::global().websocket.message_out(size);
        }
    }

    #[staticmethod]
    fn ws_metrics(py: Python<'_>) -> PyResult<PyObject> {
        let s = pm::global().websocket.snapshot();
        let d = PyDict::new_bound(py);
        d.set_item("active_connections", s.active_connections as i64)?;
        d.set_item("total_connections", s.total_connections as u64)?;
        d.set_item("messages_in", s.messages_in as u64)?;
        d.set_item("messages_out", s.messages_out as u64)?;
        d.set_item("bytes_in", s.bytes_in as u64)?;
        d.set_item("bytes_out", s.bytes_out as u64)?;
        d.set_item("errors", s.errors as u64)?;
        Ok(d.into())
    }

    // -- WebRTC --

    #[staticmethod]
    fn webrtc_metrics(py: Python<'_>) -> PyResult<PyObject> {
        let s = pm::global().webrtc.snapshot();
        let d = PyDict::new_bound(py);
        d.set_item("total_peers", s.total_peers as u64)?;
        d.set_item("rooms", s.rooms.clone())?;
        d.set_item("total_packets_lost", s.total_packets_lost as u64)?;
        Ok(d.into())
    }

    // -- gRPC --

    #[staticmethod]
    fn grpc_observe(service: &str, method: &str, latency_ms: f64, is_error: bool) {
        pm::global().grpc.observe(service, method, latency_ms, is_error);
    }

    #[staticmethod]
    fn grpc_metrics(py: Python<'_>) -> PyResult<PyObject> {
        let s = pm::global().grpc.snapshot();
        let d = PyDict::new_bound(py);
        d.set_item("total_calls", s.total_calls)?;
        d.set_item("total_errors", s.total_errors)?;
        d.set_item("uptime_seconds", s.uptime_seconds)?;
        let methods_list: Vec<PyObject> = s
            .methods
            .iter()
            .map(|m| {
                let md = PyDict::new_bound(py);
                let _ = md.set_item("service", &m.service);
                let _ = md.set_item("method", &m.method);
                let _ = md.set_item("calls", m.calls);
                let _ = md.set_item("errors", m.errors);
                let _ = md.set_item("latency_p50_ms", m.latency_p50_ms);
                let _ = md.set_item("latency_p95_ms", m.latency_p95_ms);
                md.into()
            })
            .collect();
        d.set_item("methods", methods_list)?;
        Ok(d.into())
    }

    // -- Adapter registry --

    #[staticmethod]
    fn adapter_register(name: &str, protocol: &str, detail: &str) {
        pm::global().adapters.register(name, protocol, detail);
    }

    #[staticmethod]
    fn adapter_set_healthy(name: &str, healthy: bool) {
        pm::global().adapters.set_healthy(name, healthy);
    }

    #[staticmethod]
    fn adapter_list(py: Python<'_>) -> PyResult<Vec<PyObject>> {
        let list = pm::global().adapters.list();
        let mut out = Vec::with_capacity(list.len());
        for a in list {
            let d = PyDict::new_bound(py);
            d.set_item("name", &a.name)?;
            d.set_item("protocol", &a.protocol)?;
            d.set_item("healthy", a.healthy)?;
            d.set_item("detail", &a.detail)?;
            d.set_item("started_at", a.started_at)?;
            out.push(d.into());
        }
        Ok(out)
    }

    #[staticmethod]
    fn adapter_count() -> i32 {
        pm::global().adapters.count() as i32
    }

    /// Reset all counters (for testing — clears the singleton).
    #[staticmethod]
    fn _reset() {
        pm::reset();
    }

    /// E2E health check — returns dict with per-protocol status.
    #[staticmethod]
    fn e2e_health(py: Python<'_>) -> PyResult<PyObject> {
        let list = pm::global().adapters.list();
        let mut health: std::collections::BTreeMap<String, PyObject> =
            std::collections::BTreeMap::new();
        let mut ok = true;
        for adp in &list {
            let status = if adp.healthy { "up" } else { "degraded" };
            let d = PyDict::new_bound(py);
            d.set_item("status", status)?;
            d.set_item("name", &adp.name)?;
            d.set_item("detail", &adp.detail)?;
            health.insert(adp.protocol.clone(), d.into());
            if !adp.healthy {
                ok = false;
            }
        }
        for proto in &["rest", "websocket", "webrtc", "grpc"] {
            if !health.contains_key(*proto) {
                let d = PyDict::new_bound(py);
                d.set_item("status", "not mounted")?;
                d.set_item("name", "")?;
                d.set_item("detail", "")?;
                health.insert((*proto).to_string(), d.into());
            }
        }
        let result = PyDict::new_bound(py);
        result.set_item("ok", ok)?;
        let results_dict = PyDict::new_bound(py);
        for (k, v) in &health {
            results_dict.set_item(k.as_str(), v.clone_ref(py))?;
        }
        result.set_item("results", results_dict)?;
        Ok(result.into())
    }
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyPlatformMetrics>()?;
    Ok(())
}
