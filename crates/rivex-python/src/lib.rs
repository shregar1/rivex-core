// PyO3 bindings inherently have wide signatures (one Rust arg per Python kwarg)
// and tuple-shaped route records — the surrounding lints are not actionable here.
#![allow(
    clippy::useless_conversion,
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::only_used_in_recursion
)]

mod cache;
mod compress;
mod crypto;
mod datetime;
mod encoding;
mod gen;
mod hasher;
mod ids;
mod json;
mod mw;
mod platform_metrics;
mod protocol;
mod re;
mod serde_ext;
mod text;
mod text_ext;
mod validate;
mod validate_ext;
mod encoding_ext;
mod datetime_ext;
mod data_structures;
mod feeds;
mod file_io;
mod metrics;
mod path;
mod ws_features;

use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyDict, PyList, PyTuple};
use rivex_http::{
    BoxFuture, Bytes, HeaderMap, HeaderName, HeaderValue, RivexRequest, RivexResponse, StatusCode,
};
use rivex_routing::{convert_path_pattern, MatchValue};
use rivex_server::{
    serve_sync, HandlerFn, HandlerResponse, Server, ServerConfig, SyncHandlerFn, SyncServerState,
    WsConnection, WsHandlerFn,
};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

// ---------------------------------------------------------------------------
// Streaming infrastructure
// ---------------------------------------------------------------------------

struct StreamPair {
    tx: tokio::sync::mpsc::Sender<Bytes>,
    rx: tokio::sync::mpsc::Receiver<Bytes>,
}

static STREAM_ID: AtomicU64 = AtomicU64::new(0);
static STREAM_PAIRS: std::sync::LazyLock<Mutex<HashMap<u64, StreamPair>>> =
    std::sync::LazyLock::new(|| Mutex::new(HashMap::new()));

// ---------------------------------------------------------------------------
// Python worker pool
// ---------------------------------------------------------------------------

struct WorkItem {
    callback: Arc<PyObject>,
    is_async: bool,
    skip_request: bool,
    direct_response: bool,
    status_code: u16,
    debug: bool,
    request: RivexRequest,
    tx: tokio::sync::oneshot::Sender<Result<HandlerResponse, String>>,
}

const DEFAULT_NUM_WORKERS: usize = 8;

fn num_workers() -> usize {
    std::env::var("RIVEX_WORKERS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or_else(|| {
            // Auto-detect: use available CPUs clamped to [2, 32]
            let cpus = std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(DEFAULT_NUM_WORKERS);
            cpus.clamp(2, 32)
        })
}

static WORK_TX: std::sync::LazyLock<crossbeam_channel::Sender<WorkItem>> =
    std::sync::LazyLock::new(|| {
        let (tx, rx) = crossbeam_channel::unbounded::<WorkItem>();
        let workers = num_workers();
        eprintln!("  Rivex: spawning {} Python worker threads", workers);

        for i in 0..workers {
            let rx = rx.clone();
            std::thread::Builder::new()
                .name(format!("rivex-py-worker-{}", i))
                .spawn(move || {
                    let event_loop = Python::with_gil(|py| {
                        let asyncio = py
                            .import_bound("asyncio")
                            .expect("failed to import asyncio");
                        let el = asyncio
                            .call_method0("new_event_loop")
                            .expect("failed to create event loop");
                        asyncio
                            .call_method1("set_event_loop", (&el,))
                            .expect("failed to set event loop");
                        el.unbind()
                    });

                    for work in rx {
                        let result = Python::with_gil(|py| {
                            let py_result: PyResult<(HandlerResponse, Option<StreamState>)> =
                                (|| {
                                    let raw = if work.skip_request && work.direct_response {
                                        work.callback.call0(py)?
                                    } else if work.skip_request {
                                        work.callback.call1(py, (py.None(),))?
                                    } else {
                                        let py_request = request_to_py_dict(py, &work.request)?;
                                        work.callback.call1(py, (py_request,))?
                                    };

                                    let resolved = if work.is_async {
                                        resolve_coroutine(py, raw, &event_loop)?
                                    } else {
                                        raw
                                    };

                                    if work.direct_response {
                                        let resp = py_direct_result_to_response(
                                            py,
                                            resolved,
                                            work.status_code,
                                            work.debug,
                                        )?;
                                        return Ok((HandlerResponse::Full(resp), None));
                                    }

                                    // Check for streaming response
                                    if let Ok(dict) = resolved.downcast_bound::<PyDict>(py) {
                                        if let Ok(Some(stream_id_val)) = dict.get_item("_stream_id")
                                        {
                                            let stream_id = stream_id_val.extract::<u64>()?;
                                            let mut pairs = STREAM_PAIRS.lock().unwrap();
                                            if let Some(pair) = pairs.remove(&stream_id) {
                                                let status_code = dict
                                                    .get_item("status")?
                                                    .map(|v| v.extract::<u16>())
                                                    .transpose()?
                                                    .unwrap_or(200);
                                                let status = StatusCode::from_u16(status_code)
                                                    .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
                                                let headers =
                                                    extract_headers_from_pydict(py, dict)?;

                                                let stream_iter = dict
                                                    .get_item("_stream_iter")?
                                                    .map(|v| v.unbind());
                                                let is_async_stream = dict
                                                    .get_item("_stream_async")?
                                                    .and_then(|v| v.extract::<bool>().ok())
                                                    .unwrap_or(true);

                                                let response = HandlerResponse::Stream {
                                                    status,
                                                    headers,
                                                    body_rx: pair.rx,
                                                };
                                                let stream_state =
                                                    stream_iter.map(|iter| StreamState {
                                                        iter,
                                                        tx: pair.tx,
                                                        is_async: is_async_stream,
                                                    });
                                                return Ok((response, stream_state));
                                            }
                                        }
                                    }

                                    let resp = py_result_to_response(py, resolved)?;
                                    Ok((HandlerResponse::Full(resp), None))
                                })();

                            // On Python exception, try to extract HTTPException
                            // status/detail for proper error responses (especially
                            // for direct_response handlers that bypass Python-side
                            // error normalization).
                            match py_result {
                                Ok(v) => Ok(v),
                                Err(e) => {
                                    let val = e.value_bound(py);
                                    let sc = val
                                        .getattr("status_code")
                                        .and_then(|v| v.extract::<u16>())
                                        .unwrap_or(500);
                                    let detail = val
                                        .getattr("detail")
                                        .and_then(|v| v.extract::<String>())
                                        .unwrap_or_else(|_| e.to_string());
                                    if sc != 500 {
                                        // Recognised HTTPException — return structured error
                                        let status = StatusCode::from_u16(sc)
                                            .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
                                        Ok((
                                            HandlerResponse::Full(
                                                RivexResponse::error(status, &detail),
                                            ),
                                            None,
                                        ))
                                    } else {
                                        eprintln!("  Python handler error: {}", e);
                                        Err(e.to_string())
                                    }
                                }
                            }
                        });

                        match result {
                            Ok((response, stream_state)) => {
                                let _ = work.tx.send(Ok(response));

                                if let Some(state) = stream_state {
                                    push_stream_chunks(&event_loop, state);
                                }
                            }
                            Err(msg) => {
                                let _ = work.tx.send(Err(msg));
                            }
                        }
                    }
                })
                .unwrap_or_else(|e| panic!("failed to spawn python worker thread {}: {}", i, e));
        }

        tx
    });

struct StreamState {
    iter: PyObject,
    tx: tokio::sync::mpsc::Sender<Bytes>,
    is_async: bool,
}

fn push_stream_chunks(event_loop: &PyObject, state: StreamState) {
    Python::with_gil(|py| {
        if state.is_async {
            let aiter = match state.iter.call_method0(py, "__aiter__") {
                Ok(ai) => ai,
                Err(_) => return,
            };

            loop {
                let anext = match aiter.call_method0(py, "__anext__") {
                    Ok(coro) => coro,
                    Err(_) => break,
                };

                match event_loop
                    .bind(py)
                    .call_method1("run_until_complete", (&anext,))
                {
                    Ok(chunk) => {
                        let data = if let Ok(b) = chunk.extract::<Vec<u8>>() {
                            b
                        } else if let Ok(s) = chunk.extract::<String>() {
                            s.into_bytes()
                        } else {
                            continue;
                        };
                        if state.tx.blocking_send(Bytes::from(data)).is_err() {
                            break;
                        }
                    }
                    Err(e) => {
                        if e.is_instance_of::<pyo3::exceptions::PyStopAsyncIteration>(py) {
                            break;
                        }
                        break;
                    }
                }
            }
        } else {
            let iter_obj = state.iter.bind(py);
            loop {
                match iter_obj.call_method0("__next__") {
                    Ok(chunk) => {
                        let data = if let Ok(b) = chunk.extract::<Vec<u8>>() {
                            b
                        } else if let Ok(s) = chunk.extract::<String>() {
                            s.into_bytes()
                        } else {
                            continue;
                        };
                        if state.tx.blocking_send(Bytes::from(data)).is_err() {
                            break;
                        }
                    }
                    Err(e) => {
                        if e.is_instance_of::<pyo3::exceptions::PyStopIteration>(py) {
                            break;
                        }
                        break;
                    }
                }
            }
        }
        // tx dropped here → stream ends
    });
}

#[inline]
fn resolve_coroutine(py: Python<'_>, coro: PyObject, event_loop: &PyObject) -> PyResult<PyObject> {
    // Always drive the coroutine on the worker's event loop. Calling
    // ``send(None)`` first executes synchronously until the first ``await``,
    // which breaks ``async with`` / Depends generators that need a running loop.
    event_loop
        .bind(py)
        .call_method1("run_until_complete", (&coro,))
        .map(|v| v.unbind())
}

// ---------------------------------------------------------------------------
// RivexServer
// ---------------------------------------------------------------------------

#[pyclass]
pub struct RivexServer {
    routes: Vec<(String, String, Arc<PyObject>, bool, bool, bool, u16, bool)>,
    ws_routes: Vec<(String, Arc<PyObject>)>,
    /// Const-route registrations. Each entry is (method, path,
    /// status, body_bytes, headers_map). We store the rendered
    /// RivexResponse next to it so the const_router can be built
    /// once at server start, not per request.
    const_routes: Vec<(String, String, u16, Vec<u8>, rivex_http::HeaderMap)>,
    /// Tier 1 security config — CORS, CSRF, HSTS, trusted hosts,
    /// XSS escaping, body size limit. `None` means no security
    /// middleware is installed.
    security: Option<rivex_server::SecurityConfig>,
    /// Tier 2 observability: enabled-flag for each of the four
    /// built-in middlewares (Prometheus / tracing / JSON log /
    /// health). The actual `Middleware` impl lives in
    /// `rivex-middleware::observability`; we just store the
    /// flags + kwargs here and apply them when `run()` builds the
    /// pipeline.
    obs_metrics: bool,
    obs_metrics_path: String,
    obs_tracing: bool,
    obs_tracing_span_name: String,
    obs_json_logging: bool,
    obs_health: bool,
    obs_health_liveness: String,
    obs_health_readiness: String,
    /// Tier 4 JWT auth config.
    auth_jwt: Option<rivex_middleware::auth::JwtAuthConfig>,
}

#[pymethods]
impl RivexServer {
    #[new]
    fn new() -> Self {
        Self {
            routes: Vec::new(),
            ws_routes: Vec::new(),
            const_routes: Vec::new(),
            security: None,
            obs_metrics: false,
            obs_metrics_path: "/metrics".to_string(),
            obs_tracing: false,
            obs_tracing_span_name: "http_request".to_string(),
            obs_json_logging: false,
            obs_health: false,
            obs_health_liveness: "/healthz".to_string(),
            obs_health_readiness: "/readyz".to_string(),
            auth_jwt: None,
        }
    }

    /// Register a WebSocket handler. ``handler`` must be an async
    /// function ``async def f(ws): ...`` — it's invoked on the
    /// dedicated WS-handler thread for the connection.
    fn add_websocket_route(&mut self, path: &str, handler: PyObject) {
        self.ws_routes.push((path.to_string(), Arc::new(handler)));
    }

    /// Register a const (pre-baked) response. The response is
    /// replayed verbatim for every matching request — no Python
    /// is touched, no matchit trie walk happens, and the worker
    /// pool is bypassed. Same idea as Robyn's `ConstRouter`.
    #[pyo3(signature = (method, path, status=200, body=None, headers=None))]
    fn add_const_route(
        &mut self,
        py: Python<'_>,
        method: &str,
        path: &str,
        status: u16,
        body: Option<Vec<u8>>,
        headers: Option<pyo3::Bound<'_, pyo3::types::PyAny>>,
    ) -> PyResult<()> {
        if path.contains('{') {
            return Err(pyo3::exceptions::PyValueError::new_err(
                "const_route does not support path parameters (use a regular route)",
            ));
        }
        let body_bytes: Vec<u8> = body.unwrap_or_default();
        let header_map = headers
            .map(|h| pyheaders_to_headermap(py, &h))
            .transpose()?
            .unwrap_or_default();
        self.const_routes.push((
            method.to_ascii_uppercase(),
            path.to_string(),
            status,
            body_bytes,
            header_map,
        ));
        Ok(())
    }

    /// Return the const-routes registered via ``add_const_route``
    /// as a list of ``(method, path, status, body, headers)`` tuples.
    /// Used by the ASGI dispatcher (``asgi.py``) to mirror the
    /// pre-baked responses so the same routes work when the app
    /// runs under uvicorn. Each entry is a 5-tuple:
    /// ``(str method, str path, int status, bytes body, list[(str, str)] headers)``.
    fn get_const_routes<'py>(
        &self,
        py: Python<'py>,
    ) -> pyo3::Bound<'py, pyo3::types::PyList> {
        let list = pyo3::types::PyList::empty_bound(py);
        for (method, path, status, body, headers) in &self.const_routes {
            let entry = pyo3::types::PyTuple::new_bound(
                py,
                &[
                    method.to_object(py),
                    path.to_object(py),
                    status.to_object(py),
                    pyo3::types::PyBytes::new_bound(py, body).to_object(py),
                    headermap_to_pylist(py, headers).to_object(py),
                ],
            );
            list.append(entry).unwrap();
        }
        list
    }

    // ── Tier 2 observability (RivexSyncServer) ──
    //
    // The four built-in observability middlewares all run on
    // the same code path as the async server, so the flags
    // here are identical — the dispatcher decides which ones
    // to install when `run()` is called.

    #[pyo3(signature = (path="/metrics"))]
    fn set_metrics(&mut self, path: &str) {
        self.obs_metrics = true;
        self.obs_metrics_path = path.to_string();
    }
    fn clear_metrics(&mut self) { self.obs_metrics = false; }

    #[pyo3(signature = (span_name="http_request"))]
    fn set_tracing(&mut self, span_name: &str) {
        self.obs_tracing = true;
        self.obs_tracing_span_name = span_name.to_string();
    }
    fn clear_tracing(&mut self) { self.obs_tracing = false; }

    fn set_json_logging(&mut self) { self.obs_json_logging = true; }
    fn clear_json_logging(&mut self) { self.obs_json_logging = false; }

    #[pyo3(signature = (liveness_path="/healthz", readiness_path="/readyz"))]
    fn set_health(&mut self, liveness_path: &str, readiness_path: &str) {
        self.obs_health = true;
        self.obs_health_liveness = liveness_path.to_string();
        self.obs_health_readiness = readiness_path.to_string();
    }
    fn clear_health(&mut self) { self.obs_health = false; }

    /// Enable JWT authentication middleware. The `jsonwebtoken`
    /// crate validates every request's `Authorization: Bearer …`
    /// header. Invalid / missing tokens get a 401 response.
    #[pyo3(signature = (secret, algorithm="HS256", issuer=None, audience=None, required=true))]
    fn set_jwt_auth(&mut self, secret: &str, algorithm: &str, issuer: Option<&str>, audience: Option<&str>, required: bool) {
        self.auth_jwt = Some(rivex_middleware::JwtAuthConfig {
            secret: secret.to_string(),
            algorithm: algorithm.to_string(),
            issuer: issuer.map(String::from),
            audience: audience.map(String::from),
            required,
            ..Default::default()
        });
    }
    fn clear_jwt_auth(&mut self) { self.auth_jwt = None; }

    /// Install Tier 1 security middleware (CORS, CSRF, HSTS,
    /// trusted hosts, XSS escaping, body size limit). Pass
    /// ``None`` to clear. The config is built on the Python side
    /// via the helper constructors in ``rivex.security`` and
    /// passed as a plain Python dict (no Rust types involved).
    #[pyo3(signature = (config=None))]
    fn set_security(
        &mut self,
        py: Python<'_>,
        config: Option<pyo3::Bound<'_, pyo3::types::PyAny>>,
    ) -> PyResult<()> {
        self.security = match config {
            Some(c) if !c.is_none() => Some(pydict_to_security_config(py, &c)?),
            _ => None,
        };
        Ok(())
    }

    /// Read the currently-installed Tier 1 security config.
    /// Returns ``None`` if no security middleware is installed.
    fn get_security<'py>(
        &self,
        py: Python<'py>,
    ) -> pyo3::Bound<'py, pyo3::PyAny> {
        match &self.security {
            Some(c) => security_config_to_pydict(py, c).into_any(),
            None => {
                let none = Python::None(py);
                // SAFETY: `none` is a borrowed reference to a Python
                // object with valid lifetime `'py`. Re-wrap as a Bound
                // so the lifetime matches the function return type.
                let raw = none.as_ptr();
                unsafe { pyo3::Bound::from_owned_ptr(py, raw) }
            }
        }
    }

    // ── Tier 2 observability (RivexServer) ──
    //
    // Each `set_*` is a small typed setter for one of the four
    // built-in observability middlewares. They're separate
    // methods (not a single big config dict) so the Python API
    // matches `app.add_middleware(PrometheusMetricsMiddleware)`
    // exactly — one `add_middleware` call → one Rust setter.

    /// Enable the Prometheus metrics middleware. The
    /// ``/metrics`` endpoint serves the standard

    fn add_route(&mut self, py: Python<'_>, method: &str, path: &str, handler: PyObject) {
        let is_async = py
            .import_bound("asyncio")
            .and_then(|asyncio| asyncio.call_method1("iscoroutinefunction", (&handler,)))
            .and_then(|r| r.is_truthy())
            .unwrap_or(false);
        let skip_request = handler
            .getattr(py, "_rivex_skip_request")
            .and_then(|value| value.extract::<bool>(py))
            .unwrap_or(false);
        let direct_response = handler
            .getattr(py, "_rivex_direct_response")
            .and_then(|value| value.extract::<bool>(py))
            .unwrap_or(false);
        let status_code = handler
            .getattr(py, "_rivex_status_code")
            .and_then(|value| value.extract::<u16>(py))
            .unwrap_or(200);
        let debug = handler
            .getattr(py, "_rivex_debug")
            .and_then(|value| value.extract::<bool>(py))
            .unwrap_or(false);

        self.routes.push((
            method.to_uppercase(),
            path.to_string(),
            Arc::new(handler),
            is_async,
            skip_request,
            direct_response,
            status_code,
            debug,
        ));
    }
    fn run(&self, py: Python<'_>, host: &str, port: u16) -> PyResult<()> {
        let routes: Vec<(String, String, Arc<PyObject>, bool, bool, bool, u16, bool)> =
            self.routes.clone();
        let ws_routes: Vec<(String, Arc<PyObject>)> = self.ws_routes.clone();
        let const_routes: Vec<(String, String, u16, Vec<u8>, rivex_http::HeaderMap)> =
            self.const_routes.clone();
        let mut security: Option<rivex_server::SecurityConfig> = self.security.clone();
        let host = host.to_string();

        py.allow_threads(move || {
            let rt = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?;

            rt.block_on(async move {
                let mut server = Server::with_config(ServerConfig {
                    host,
                    port,
                    max_requests: 1000,
                    idle_timeout: 60,
                });
                if let Some(sec) = security.take() {
                    server = server.with_security(sec);
                }
                // Tier 2: build an ObservabilityConfig from the
                // per-server flags. `with_observability` is a no-op
                // when every field is empty (the default), so we
                // only call it when at least one flag is set.
                let obs = rivex_middleware::ObservabilityConfig {
                    metrics_path: if self.obs_metrics {
                        Some(self.obs_metrics_path.clone())
                    } else {
                        None
                    },
                    tracing: self.obs_tracing,
                    json_logging: self.obs_json_logging,
                    liveness_path: if self.obs_health {
                        Some(self.obs_health_liveness.clone())
                    } else {
                        None
                    },
                    readiness_path: if self.obs_health {
                        Some(self.obs_health_readiness.clone())
                    } else {
                        None
                    },
                };
                if obs.metrics_path.is_some()
                    || obs.tracing
                    || obs.json_logging
                    || obs.liveness_path.is_some()
                {
                    server = server.with_observability(obs);
                }

                // Tier 4: JWT auth
                if let Some(jwt) = self.auth_jwt.clone() {
                    server = server.with_jwt_auth(jwt);
                }

                for (
                    method,
                    path,
                    callback,
                    is_async,
                    skip_request,
                    direct_response,
                    status_code,
                    debug,
                ) in routes
                {
                    let matchit_path = convert_path_pattern(&path);
                    let handler = make_handler(
                        callback,
                        is_async,
                        skip_request,
                        direct_response,
                        status_code,
                        debug,
                    );
                    server
                        .add_route(&method, &matchit_path, handler)
                        .map_err(|e| {
                            pyo3::exceptions::PyValueError::new_err(format!(
                                "Failed to add route {} {}: {}",
                                method, path, e
                            ))
                        })?;
                }

                for (path, callback) in ws_routes {
                    let handler = make_ws_handler(callback);
                    server.add_websocket_route(&path, handler);
                }

                // Wire up const routes — pre-baked responses that bypass
                // the router and middleware stack on every match.
                for (method, path, status, body, headers) in const_routes {
                    let response = rivex_http::RivexResponse {
                        status: rivex_http::StatusCode::from_u16(status)
                            .unwrap_or(rivex_http::StatusCode::OK),
                        headers,
                        body: bytes::Bytes::copy_from_slice(&body),
                    };
                    if let Err(e) = server.add_const_route(&method, &path, response) {
                        return Err(pyo3::exceptions::PyValueError::new_err(e.to_string()));
                    }
                }


                server
                    .run()
                    .await
                    .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))
            })
        })
    }
}

// ---------------------------------------------------------------------------
// WebSocket: PyWebSocket class + handler glue
// ---------------------------------------------------------------------------

/// Python-facing handle over a half-duplex Tokio mpsc pair connected to
/// the upgraded TCP socket.
///
/// All methods are *blocking* — they release the GIL via
/// ``py.allow_threads`` while waiting on the channel, so other Python
/// work (other WS connections, HTTP handlers) can run concurrently
/// despite the GIL. The Python wrapper in ``rivex/websockets.py`` runs
/// these on an executor so they look ``async`` to user code.
#[pyclass]
pub struct PyWebSocket {
    in_rx: Mutex<Option<tokio::sync::mpsc::Receiver<rivex_ws::Message>>>,
    out_tx: tokio::sync::mpsc::Sender<rivex_ws::Message>,
    closed: std::sync::atomic::AtomicBool,
}

#[pymethods]
impl PyWebSocket {
    /// Block until the next text/binary message (or close) arrives.
    ///
    /// Returns ``("text", str)``, ``("binary", bytes)``, or ``None``
    /// when the peer has closed the connection. Ping/Pong are handled
    /// by the reader pump and never surface here.
    fn recv<'py>(&self, py: Python<'py>) -> PyResult<Option<Bound<'py, PyTuple>>> {
        let msg_opt = py.allow_threads(|| {
            let mut guard = self.in_rx.lock().unwrap();
            let rx = guard.as_mut()?;
            rx.blocking_recv()
        });
        match msg_opt {
            Some(rivex_ws::Message::Text(s)) => Ok(Some(PyTuple::new_bound(
                py,
                &["text".to_object(py), s.to_object(py)],
            ))),
            Some(rivex_ws::Message::Binary(b)) => Ok(Some(PyTuple::new_bound(
                py,
                &[
                    "binary".to_object(py),
                    PyBytes::new_bound(py, &b).to_object(py),
                ],
            ))),
            Some(rivex_ws::Message::Close(_)) | None => Ok(None),
            // Ping/Pong are filtered by the reader pump — these shouldn't
            // surface, but be defensive.
            _ => Ok(None),
        }
    }

    fn send_text(&self, py: Python<'_>, data: &str) -> PyResult<()> {
        if self.closed.load(std::sync::atomic::Ordering::Acquire) {
            return Err(pyo3::exceptions::PyRuntimeError::new_err(
                "websocket already closed",
            ));
        }
        let msg = rivex_ws::Message::Text(data.to_string());
        py.allow_threads(|| self.out_tx.blocking_send(msg))
            .map_err(|_| pyo3::exceptions::PyRuntimeError::new_err("websocket closed"))
    }

    fn send_bytes(&self, py: Python<'_>, data: &[u8]) -> PyResult<()> {
        if self.closed.load(std::sync::atomic::Ordering::Acquire) {
            return Err(pyo3::exceptions::PyRuntimeError::new_err(
                "websocket already closed",
            ));
        }
        let msg = rivex_ws::Message::Binary(data.to_vec());
        py.allow_threads(|| self.out_tx.blocking_send(msg))
            .map_err(|_| pyo3::exceptions::PyRuntimeError::new_err("websocket closed"))
    }

    #[pyo3(signature = (code=1000, reason=String::new()))]
    fn close(&self, py: Python<'_>, code: u16, reason: String) -> PyResult<()> {
        if self.closed.swap(true, std::sync::atomic::Ordering::AcqRel) {
            return Ok(());
        }
        let frame = rivex_ws::Message::Close(Some(rivex_ws::CloseFrame { code, reason }));
        let _ = py.allow_threads(|| self.out_tx.blocking_send(frame));
        Ok(())
    }
}

/// Build the rivex-server-shaped handler that bridges an upgraded
/// connection to a Python coroutine.
///
/// The body runs on a Tokio task; we use ``spawn_blocking`` to escape
/// to a dedicated thread for the GIL-bound Python work (running the
/// user's async function via a per-connection asyncio event loop).
/// When the user's coroutine returns, the ``out_tx`` drops out of
/// scope, closing the writer pump and the underlying socket.
fn make_ws_handler(callback: Arc<PyObject>) -> WsHandlerFn {
    Arc::new(move |conn: WsConnection| -> BoxFuture<'static, ()> {
        let callback = Arc::clone(&callback);
        Box::pin(async move {
            let _ = tokio::task::spawn_blocking(move || run_ws_handler(callback, conn)).await;
        })
    })
}

fn run_ws_handler(callback: Arc<PyObject>, conn: WsConnection) {
    Python::with_gil(|py| {
        // Per-connection asyncio event loop. We do NOT share the loop
        // across connections — different loops keep coroutine state
        // isolated and we don't pay any synchronisation cost beyond
        // the GIL itself.
        let asyncio = match py.import_bound("asyncio") {
            Ok(m) => m,
            Err(e) => {
                eprintln!("  ws: failed to import asyncio: {}", e);
                return;
            }
        };
        let event_loop = match asyncio.call_method0("new_event_loop") {
            Ok(l) => l,
            Err(e) => {
                eprintln!("  ws: failed to create event loop: {}", e);
                return;
            }
        };
        let _ = asyncio.call_method1("set_event_loop", (&event_loop,));

        let ws = PyWebSocket {
            in_rx: Mutex::new(Some(conn.in_rx)),
            out_tx: conn.out_tx,
            closed: std::sync::atomic::AtomicBool::new(false),
        };
        let ws_py = match Py::new(py, ws) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("  ws: failed to allocate PyWebSocket: {}", e);
                return;
            }
        };

        // Call user(ws) — if it's an ``async def`` we get a coroutine
        // back and drive it with ``run_until_complete``. Sync handlers
        // also work (they just return None immediately).
        match callback.call1(py, (ws_py,)) {
            Ok(result) => {
                let result = result.bind(py);
                if let Ok(asyncio_mod) = py.import_bound("asyncio") {
                    let is_coro = asyncio_mod
                        .call_method1("iscoroutine", (result,))
                        .and_then(|r| r.is_truthy())
                        .unwrap_or(false);
                    if is_coro {
                        if let Err(e) = event_loop.call_method1("run_until_complete", (result,)) {
                            eprintln!("  ws handler error: {}", e);
                        }
                    }
                }
            }
            Err(e) => {
                eprintln!("  ws handler raised: {}", e);
            }
        }

        let _ = event_loop.call_method0("close");
    });
}

fn make_handler(
    callback: Arc<PyObject>,
    is_async: bool,
    skip_request: bool,
    direct_response: bool,
    status_code: u16,
    debug: bool,
) -> HandlerFn {
    Arc::new(
        move |request: RivexRequest| -> BoxFuture<'static, HandlerResponse> {
            let cb = Arc::clone(&callback);
            Box::pin(async move {
                let (tx, rx) = tokio::sync::oneshot::channel();

                if WORK_TX
                    .send(WorkItem {
                        callback: cb,
                        is_async,
                        skip_request,
                        direct_response,
                        status_code,
                        debug,
                        request,
                        tx,
                    })
                    .is_err()
                {
                    eprintln!("  Python worker thread died");
                    return HandlerResponse::Full(RivexResponse::internal_error());
                }

                match rx.await {
                    Ok(Ok(response)) => response,
                    Ok(Err(_)) => HandlerResponse::Full(RivexResponse::internal_error()),
                    Err(_) => {
                        eprintln!("  Worker response channel dropped");
                        HandlerResponse::Full(RivexResponse::internal_error())
                    }
                }
            })
        },
    )
}

// ---------------------------------------------------------------------------
// ASGI Route Resolver
// ---------------------------------------------------------------------------

#[pyclass]
pub struct RivexASGI {
    router: rivex_routing::Router<usize>,
    handlers: Vec<PyObject>,
}

#[pymethods]
impl RivexASGI {
    #[new]
    fn new() -> Self {
        Self {
            router: rivex_routing::Router::new(),
            handlers: Vec::new(),
        }
    }

    fn add_route(&mut self, method: &str, path: &str, handler: PyObject) -> PyResult<()> {
        let idx = self.handlers.len();
        let matchit_path = convert_path_pattern(path);
        self.router
            .insert(method, &matchit_path, idx)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        self.handlers.push(handler);
        Ok(())
    }

    fn resolve<'py>(
        &self,
        py: Python<'py>,
        method: &str,
        path: &str,
    ) -> PyResult<Option<Bound<'py, PyTuple>>> {
        match self.router.resolve(method, path) {
            Some(matched) => {
                let idx = *matched.handler;
                let handler = &self.handlers[idx];
                let params = PyDict::new_bound(py);
                for (k, v) in matched.params.iter() {
                    params.set_item(k, v)?;
                }
                let tuple = PyTuple::new_bound(
                    py,
                    &[
                        handler.clone_ref(py).into_bound(py).into_any(),
                        params.into_any(),
                    ],
                );
                Ok(Some(tuple))
            }
            None => Ok(None),
        }
    }

    fn methods_for_path(&self, path: &str) -> Vec<String> {
        self.router.methods_for_path(path)
    }

    #[pyo3(signature = (method, path, query_string, headers, body, path_params, client_host=None, client_port=None))]
    fn scope_to_request<'py>(
        &self,
        py: Python<'py>,
        method: &str,
        path: &str,
        query_string: &[u8],
        headers: &Bound<'py, PyList>,
        body: &[u8],
        path_params: &Bound<'py, PyDict>,
        client_host: Option<&str>,
        client_port: Option<u16>,
    ) -> PyResult<Bound<'py, PyDict>> {
        let dict = PyDict::new_bound(py);
        dict.set_item("method", method)?;
        dict.set_item("path", path)?;
        dict.set_item(
            "query_string",
            simdutf8::basic::from_utf8(query_string).unwrap_or(""),
        )?;
        dict.set_item("body", PyBytes::new_bound(py, body))?;
        dict.set_item("headers", headers)?;
        dict.set_item("path_params", path_params)?;
        if let Some(host) = client_host {
            dict.set_item("client_host", host)?;
        }
        if let Some(port) = client_port {
            dict.set_item("client_port", port)?;
        }
        Ok(dict)
    }
}

// ---------------------------------------------------------------------------
// Shared Concurrent State
// ---------------------------------------------------------------------------

#[pyclass]
pub struct SharedState {
    inner: Arc<dashmap::DashMap<String, StateValue>>,
}

enum StateValue {
    Str(String),
    Int(i64),
    Float(f64),
    Bytes(Vec<u8>),
    Bool(bool),
}

#[pymethods]
impl SharedState {
    #[new]
    fn new() -> Self {
        Self {
            inner: Arc::new(dashmap::DashMap::new()),
        }
    }

    fn get(&self, py: Python<'_>, key: &str) -> Option<PyObject> {
        self.inner.get(key).map(|v| match v.value() {
            StateValue::Str(s) => s.to_object(py),
            StateValue::Int(i) => i.to_object(py),
            StateValue::Float(f) => f.to_object(py),
            StateValue::Bytes(b) => PyBytes::new_bound(py, b).to_object(py),
            StateValue::Bool(b) => b.to_object(py),
        })
    }

    fn set_str(&self, key: &str, value: &str) {
        self.inner
            .insert(key.to_string(), StateValue::Str(value.to_string()));
    }

    fn set_int(&self, key: &str, value: i64) {
        self.inner.insert(key.to_string(), StateValue::Int(value));
    }

    fn set_float(&self, key: &str, value: f64) {
        self.inner.insert(key.to_string(), StateValue::Float(value));
    }

    fn set_bytes(&self, key: &str, value: &[u8]) {
        self.inner
            .insert(key.to_string(), StateValue::Bytes(value.to_vec()));
    }

    fn set_bool(&self, key: &str, value: bool) {
        self.inner.insert(key.to_string(), StateValue::Bool(value));
    }

    fn delete(&self, key: &str) -> bool {
        self.inner.remove(key).is_some()
    }

    fn contains(&self, key: &str) -> bool {
        self.inner.contains_key(key)
    }

    fn len(&self) -> usize {
        self.inner.len()
    }

    fn clear(&self) {
        self.inner.clear();
    }

    fn increment(&self, key: &str, delta: i64) -> i64 {
        let mut entry = self
            .inner
            .entry(key.to_string())
            .or_insert(StateValue::Int(0));
        if let StateValue::Int(ref mut v) = entry.value_mut() {
            *v += delta;
            *v
        } else {
            0
        }
    }

    fn keys(&self, py: Python<'_>) -> PyObject {
        let keys: Vec<String> = self.inner.iter().map(|r| r.key().clone()).collect();
        keys.to_object(py)
    }
}

#[pyclass]
pub struct RateLimitState {
    windows: Arc<dashmap::DashMap<String, Vec<f64>>>,
}

#[pymethods]
impl RateLimitState {
    #[new]
    fn new() -> Self {
        Self {
            windows: Arc::new(dashmap::DashMap::new()),
        }
    }

    fn check_rate_limit(&self, key: &str, max_requests: usize, window_seconds: f64) -> bool {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs_f64();
        let cutoff = now - window_seconds;

        let mut entry = self.windows.entry(key.to_string()).or_default();
        let timestamps = entry.value_mut();

        timestamps.retain(|&t| t > cutoff);

        if timestamps.len() < max_requests {
            timestamps.push(now);
            true
        } else {
            false
        }
    }

    fn get_remaining(&self, key: &str, max_requests: usize, window_seconds: f64) -> usize {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs_f64();
        let cutoff = now - window_seconds;

        match self.windows.get(key) {
            Some(entry) => {
                let count = entry.value().iter().filter(|&&t| t > cutoff).count();
                max_requests.saturating_sub(count)
            }
            None => max_requests,
        }
    }

    fn clear_key(&self, key: &str) {
        self.windows.remove(key);
    }

    fn clear_all(&self) {
        self.windows.clear();
    }
}

// ---------------------------------------------------------------------------
// Streaming helpers
// ---------------------------------------------------------------------------

#[pyfunction]
#[pyo3(signature = (buffer_size=None))]
fn create_stream(buffer_size: Option<usize>) -> u64 {
    let size = buffer_size.unwrap_or(32);
    let (tx, rx) = tokio::sync::mpsc::channel(size);
    let id = STREAM_ID.fetch_add(1, Ordering::Relaxed);
    STREAM_PAIRS
        .lock()
        .unwrap()
        .insert(id, StreamPair { tx, rx });
    id
}

#[pyclass]
pub struct StreamSender {
    tx: Option<tokio::sync::mpsc::Sender<Bytes>>,
}

#[pymethods]
impl StreamSender {
    fn send_chunk(&self, data: &[u8]) -> PyResult<bool> {
        match &self.tx {
            Some(tx) => match tx.blocking_send(Bytes::copy_from_slice(data)) {
                Ok(()) => Ok(true),
                Err(_) => Ok(false),
            },
            None => Ok(false),
        }
    }

    fn close(&mut self) {
        self.tx = None;
    }

    fn is_closed(&self) -> bool {
        self.tx.is_none()
    }
}

#[pyfunction]
#[pyo3(signature = (buffer_size=None))]
fn create_stream_sender(buffer_size: Option<usize>) -> (u64, StreamSender) {
    let size = buffer_size.unwrap_or(32);
    let (tx, rx) = tokio::sync::mpsc::channel(size);
    let id = STREAM_ID.fetch_add(1, Ordering::Relaxed);
    STREAM_PAIRS
        .lock()
        .unwrap()
        .insert(id, StreamPair { tx: tx.clone(), rx });
    (id, StreamSender { tx: Some(tx) })
}

// ---------------------------------------------------------------------------
// Request / Response conversion helpers
// ---------------------------------------------------------------------------

fn request_to_py_dict<'py>(
    py: Python<'py>,
    request: &RivexRequest,
) -> PyResult<Bound<'py, PyDict>> {
    let dict = PyDict::new_bound(py);

    dict.set_item("method", request.method.as_str())?;
    dict.set_item("path", request.path())?;
    let qs = request.query_string();
    dict.set_item("query_string", qs)?;
    dict.set_item("body", PyBytes::new_bound(py, &request.body))?;

    let header_vec: Vec<Bound<'py, PyTuple>> = request
        .headers
        .iter()
        .map(|(name, value)| {
            PyTuple::new_bound(
                py,
                &[
                    name.as_str().to_object(py),
                    value.to_str().unwrap_or("").to_object(py),
                ],
            )
        })
        .collect();
    let headers = PyList::new_bound(py, &header_vec);
    dict.set_item("headers", headers)?;

    let path_params = PyDict::new_bound(py);
    for (k, v) in &request.path_params {
        path_params.set_item(k, v)?;
    }
    dict.set_item("path_params", path_params)?;

    // Pre-parse query string in Rust — avoids Python-side urllib.parse.parse_qs
    if !qs.is_empty() {
        let parsed = rivex_http::parse::parse_query_string(qs);
        let qp = PyDict::new_bound(py);
        for (key, values) in parsed {
            let list = PyList::new_bound(py, &values);
            qp.set_item(key, list)?;
        }
        dict.set_item("query_params", qp)?;
    }

    if let Some(addr) = request.remote_addr {
        dict.set_item("client_host", addr.ip().to_string())?;
        dict.set_item("client_port", addr.port())?;
    }

    Ok(dict)
}

fn extract_headers_from_pydict(_py: Python<'_>, dict: &Bound<'_, PyDict>) -> PyResult<HeaderMap> {
    let mut headers = HeaderMap::new();
    if let Some(header_list) = dict.get_item("headers")? {
        if let Ok(list) = header_list.downcast::<PyList>() {
            for item in list.iter() {
                if let Ok(tuple) = item.extract::<(String, String)>() {
                    if let (Ok(name), Ok(value)) = (
                        HeaderName::from_bytes(tuple.0.as_bytes()),
                        HeaderValue::from_str(&tuple.1),
                    ) {
                        headers.append(name, value);
                    }
                }
            }
        }
    }
    Ok(headers)
}

/// Convert a `HeaderMap` into a Python `[(name, value), ...]` list
/// of `(str, str)` tuples. Used by `get_const_routes` to serialize
/// the registered const-routes for the ASGI dispatcher.
fn headermap_to_pylist<'py>(
    py: Python<'py>,
    headers: &HeaderMap,
) -> pyo3::Bound<'py, pyo3::types::PyList> {
    let list = pyo3::types::PyList::empty_bound(py);
    for (name, value) in headers.iter() {
        let name_str = name.as_str();
        // `HeaderValue` bytes are always ASCII for header names/values
        // (validated at insert time). Use lossy() as a safety net for
        // any non-ASCII bytes that slipped through.
        let value_str = String::from_utf8_lossy(value.as_bytes()).into_owned();
        let tuple = pyo3::types::PyTuple::new_bound(
            py,
            &[
                name_str.to_object(py),
                value_str.to_object(py),
            ],
        );
        list.append(tuple).unwrap();
    }
    list
}

/// Convert a Python dict to a `SecurityConfig`. Mirrors the
/// `security_config_to_pydict` schema but in reverse. Each tier
/// (``cors``, ``csrf``, ``hsts``, ``trusted_hosts``, ``xss``,
/// ``max_body_size``) is optional — pass a partial dict to enable
/// just one protection. Unrecognised keys raise `ValueError`.
fn pydict_to_security_config<'py>(
    _py: Python<'py>,
    obj: &pyo3::Bound<'py, pyo3::types::PyAny>,
) -> PyResult<rivex_server::SecurityConfig> {
    use rivex_server::{CorsConfig, CsrfConfig, HstsConfig, SecurityConfig, TrustedHostsConfig, XssConfig};

    let dict = obj.downcast::<pyo3::types::PyDict>().map_err(|e| {
        pyo3::exceptions::PyTypeError::new_err(format!(
            "security config must be a dict, got {e}"
        ))
    })?;

    fn get<'py, T>(
        dict: &pyo3::Bound<'py, pyo3::types::PyDict>,
        key: &str,
    ) -> PyResult<Option<T>>
    where
        T: pyo3::FromPyObject<'py>,
    {
        match dict.get_item(key)? {
            Some(v) if !v.is_none() => Ok(Some(v.extract::<T>()?)),
            _ => Ok(None),
        }
    }

    fn get_str_vec<'py>(
        dict: &pyo3::Bound<'py, pyo3::types::PyDict>,
        key: &str,
    ) -> PyResult<Vec<String>> {
        let val = match dict.get_item(key)? {
            Some(v) if !v.is_none() => v,
            _ => return Ok(Vec::new()),
        };
        if val.is_none() {
            return Ok(Vec::new());
        }
        let list = val.downcast::<pyo3::types::PyList>().map_err(|e| {
            pyo3::exceptions::PyTypeError::new_err(format!(
                "{key} must be a list of strings, got {e}"
            ))
        })?;
        let mut out = Vec::with_capacity(list.len());
        for item in list.iter() {
            out.push(item.extract::<String>()?);
        }
        Ok(out)
    }

    let mut cfg = SecurityConfig::default();

    if let Some(cors_dict) = dict.get_item("cors")? {
        if !cors_dict.is_none() {
            let cors_dict = cors_dict.downcast::<pyo3::types::PyDict>().map_err(|e| {
                pyo3::exceptions::PyTypeError::new_err(format!(
                    "cors must be a dict, got {e}"
                ))
            })?;
            cfg.cors = Some(CorsConfig {
                allow_origins: get_str_vec(&cors_dict, "allow_origins")?,
                allow_methods: get_str_vec(&cors_dict, "allow_methods")?,
                allow_headers: get_str_vec(&cors_dict, "allow_headers")?,
                expose_headers: get_str_vec(&cors_dict, "expose_headers")?,
                allow_credentials: get(&cors_dict, "allow_credentials")?.unwrap_or(false),
                max_age: get(&cors_dict, "max_age")?.unwrap_or(86_400),
            });
        }
    }

    if let Some(csrf_dict) = dict.get_item("csrf")? {
        if !csrf_dict.is_none() {
            let csrf_dict = csrf_dict.downcast::<pyo3::types::PyDict>().map_err(|e| {
                pyo3::exceptions::PyTypeError::new_err(format!(
                    "csrf must be a dict, got {e}"
                ))
            })?;
            // `safe_methods` defaults to the standard safe-method list
            // (GET, HEAD, OPTIONS) if the user doesn't pass one.
            // Empty Vec means "no method is safe" which would lock
            // out GETs — almost certainly a footgun.
            let safe_methods = {
                let m = get_str_vec(&csrf_dict, "safe_methods")?;
                if m.is_empty() {
                    vec!["GET".into(), "HEAD".into(), "OPTIONS".into()]
                } else {
                    m
                }
            };
            cfg.csrf = Some(CsrfConfig {
                header_name: get(&csrf_dict, "header_name")?
                    .unwrap_or_else(|| "X-CSRF-Token".into()),
                cookie_name: get(&csrf_dict, "cookie_name")?
                    .unwrap_or_else(|| "XSRF-TOKEN".into()),
                safe_methods,
                enforce: get(&csrf_dict, "enforce")?.unwrap_or(true),
            });
        }
    }

    if let Some(hsts_dict) = dict.get_item("hsts")? {
        if !hsts_dict.is_none() {
            let hsts_dict = hsts_dict.downcast::<pyo3::types::PyDict>().map_err(|e| {
                pyo3::exceptions::PyTypeError::new_err(format!(
                    "hsts must be a dict, got {e}"
                ))
            })?;
            cfg.hsts = Some(HstsConfig {
                max_age: get(&hsts_dict, "max_age")?.unwrap_or(31_536_000),
                include_subdomains: get(&hsts_dict, "include_subdomains")?
                    .unwrap_or(true),
                preload: get(&hsts_dict, "preload")?.unwrap_or(false),
            });
        }
    }

    if let Some(th_dict) = dict.get_item("trusted_hosts")? {
        if !th_dict.is_none() {
            let th_dict = th_dict.downcast::<pyo3::types::PyDict>().map_err(|e| {
                pyo3::exceptions::PyTypeError::new_err(format!(
                    "trusted_hosts must be a dict, got {e}"
                ))
            })?;
            cfg.trusted_hosts = Some(TrustedHostsConfig {
                allowed: get_str_vec(&th_dict, "allowed")?,
                enforce: get(&th_dict, "enforce")?.unwrap_or(true),
            });
        }
    }

    if let Some(xss_dict) = dict.get_item("xss")? {
        if !xss_dict.is_none() {
            let xss_dict = xss_dict.downcast::<pyo3::types::PyDict>().map_err(|e| {
                pyo3::exceptions::PyTypeError::new_err(format!(
                    "xss must be a dict, got {e}"
                ))
            })?;
            cfg.xss = Some(XssConfig {
                auto_escape_html: get(&xss_dict, "auto_escape_html")?
                    .unwrap_or(false),
            });
        }
    }

    cfg.max_body_size = get::<usize>(&dict, "max_body_size")?;

    Ok(cfg)
}

/// Serialize a `SecurityConfig` as a Python dict so the SDK can
/// inspect what's currently installed on a server. Mirrors the
/// structure of ``rivex.security.SecurityConfig``.
fn security_config_to_pydict<'py>(
    py: Python<'py>,
    cfg: &rivex_server::SecurityConfig,
) -> pyo3::Bound<'py, pyo3::types::PyDict> {
    let dict = pyo3::types::PyDict::new_bound(py);
    if let Some(c) = &cfg.cors {
        let cors = pyo3::types::PyDict::new_bound(py);
        cors.set_item("allow_origins", c.allow_origins.to_object(py)).unwrap();
        cors.set_item("allow_methods", c.allow_methods.to_object(py)).unwrap();
        cors.set_item("allow_headers", c.allow_headers.to_object(py)).unwrap();
        cors.set_item("expose_headers", c.expose_headers.to_object(py)).unwrap();
        cors.set_item("allow_credentials", c.allow_credentials).unwrap();
        cors.set_item("max_age", c.max_age).unwrap();
        dict.set_item("cors", cors).unwrap();
    }
    if let Some(c) = &cfg.csrf {
        let csrf = pyo3::types::PyDict::new_bound(py);
        csrf.set_item("header_name", c.header_name.to_object(py)).unwrap();
        csrf.set_item("cookie_name", c.cookie_name.to_object(py)).unwrap();
        csrf.set_item("safe_methods", c.safe_methods.to_object(py)).unwrap();
        csrf.set_item("enforce", c.enforce).unwrap();
        dict.set_item("csrf", csrf).unwrap();
    }
    if let Some(c) = &cfg.hsts {
        let hsts = pyo3::types::PyDict::new_bound(py);
        hsts.set_item("max_age", c.max_age).unwrap();
        hsts.set_item("include_subdomains", c.include_subdomains).unwrap();
        hsts.set_item("preload", c.preload).unwrap();
        dict.set_item("hsts", hsts).unwrap();
    }
    if let Some(c) = &cfg.trusted_hosts {
        let th = pyo3::types::PyDict::new_bound(py);
        th.set_item("allowed", c.allowed.to_object(py)).unwrap();
        th.set_item("enforce", c.enforce).unwrap();
        dict.set_item("trusted_hosts", th).unwrap();
    }
    if let Some(c) = &cfg.xss {
        let x = pyo3::types::PyDict::new_bound(py);
        x.set_item("auto_escape_html", c.auto_escape_html).unwrap();
        dict.set_item("xss", x).unwrap();
    }
    if let Some(n) = cfg.max_body_size {
        dict.set_item("max_body_size", n).unwrap();
    }
    dict
}

/// Convert a Python value (dict, list of (k,v) tuples, or None) into
/// a `HeaderMap`. Used by `add_const_route`.
fn pyheaders_to_headermap(
    py: Python<'_>,
    obj: &pyo3::Bound<'_, pyo3::types::PyAny>,
) -> PyResult<HeaderMap> {
    let mut headers = HeaderMap::new();
    if obj.is_none() {
        return Ok(headers);
    }
    if let Ok(list) = obj.downcast::<PyList>() {
        for item in list.iter() {
            if let Ok(tuple) = item.extract::<(String, String)>() {
                if let (Ok(name), Ok(value)) = (
                    HeaderName::from_bytes(tuple.0.as_bytes()),
                    HeaderValue::from_str(&tuple.1),
                ) {
                    headers.append(name, value);
                }
            }
        }
        return Ok(headers);
    }
    if let Ok(dict) = obj.downcast::<PyDict>() {
        for (k, v) in dict.iter() {
            let name = k.extract::<String>()?;
            let value = v.extract::<String>()?;
            if let (Ok(name), Ok(value)) = (
                HeaderName::from_bytes(name.as_bytes()),
                HeaderValue::from_str(&value),
            ) {
                headers.append(name, value);
            }
        }
    }
    let _ = py; // silence unused warning when feature flags drop it
    Ok(headers)
}

fn py_result_to_response(py: Python<'_>, result: PyObject) -> PyResult<RivexResponse> {
    let dict = result.downcast_bound::<PyDict>(py)?;

    let status_code = dict
        .get_item("status")?
        .map(|v| v.extract::<u16>())
        .transpose()?
        .unwrap_or(200);

    let status = StatusCode::from_u16(status_code).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);

    let body: Bytes = if let Some(body_json) = dict.get_item("body_json")? {
        // Direct PyObject -> JSON bytes path (no serde_json::Value intermediate).
        Bytes::from(json::dumps(py, &body_json)?)
    } else {
        extract_body(dict)?
    };

    let mut headers = HeaderMap::new();
    if let Some(header_list) = dict.get_item("headers")? {
        if let Ok(list) = header_list.downcast::<PyList>() {
            for item in list.iter() {
                if let Ok(tuple) = item.extract::<(String, String)>() {
                    if let (Ok(name), Ok(value)) = (
                        HeaderName::from_bytes(tuple.0.as_bytes()),
                        HeaderValue::from_str(&tuple.1),
                    ) {
                        headers.append(name, value);
                    }
                }
            }
        }
    }

    let mut response = RivexResponse::new(status).with_body(body);
    for (name, value) in headers.iter() {
        response.headers.append(name.clone(), value.clone());
    }
    Ok(response)
}

fn py_direct_result_to_response(
    py: Python<'_>,
    result: PyObject,
    status_code: u16,
    _debug: bool,
) -> PyResult<RivexResponse> {
    let status = StatusCode::from_u16(status_code).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    let obj = result.bind(py);

    if obj.is_none() {
        return Ok(RivexResponse::new(StatusCode::NO_CONTENT));
    }

    if let Ok(s) = obj.extract::<String>() {
        return Ok(RivexResponse::text(status, &s));
    }

    if let Ok(b) = obj.downcast::<PyBytes>() {
        return Ok(RivexResponse::new(status).with_body(Bytes::copy_from_slice(b.as_bytes())));
    }

    // Direct PyObject -> JSON bytes path (no serde_json::Value intermediate).
    match json::dumps(py, obj) {
        Ok(bytes) => {
            let mut resp = RivexResponse::new(status).with_body(Bytes::from(bytes));
            resp.headers.insert(
                http::header::CONTENT_TYPE,
                HeaderValue::from_static("application/json"),
            );
            Ok(resp)
        }
        Err(_) => Ok(RivexResponse::error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Could not serialize response",
        )),
    }
}

#[inline]
fn extract_body(dict: &Bound<'_, PyDict>) -> PyResult<Bytes> {
    if let Some(body_val) = dict.get_item("body")? {
        if let Ok(b) = body_val.extract::<Vec<u8>>() {
            Ok(Bytes::from(b))
        } else if let Ok(s) = body_val.extract::<String>() {
            Ok(Bytes::from(s))
        } else {
            Ok(Bytes::new())
        }
    } else {
        Ok(Bytes::new())
    }
}

// ---------------------------------------------------------------------------
// Exposed helper functions
// ---------------------------------------------------------------------------

#[pyfunction]
fn parse_cookies(py: Python<'_>, header: &str) -> PyResult<PyObject> {
    let cookies = rivex_http::parse_cookies(header);
    let dict = PyDict::new_bound(py);
    for (k, v) in cookies {
        dict.set_item(k, v)?;
    }
    Ok(dict.into())
}

#[pyfunction]
#[pyo3(signature = (name, value, max_age=None, expires=None, path=None, domain=None, secure=false, http_only=false, same_site=None))]
fn build_set_cookie(
    name: &str,
    value: &str,
    max_age: Option<i64>,
    expires: Option<i64>,
    path: Option<&str>,
    domain: Option<&str>,
    secure: bool,
    http_only: bool,
    same_site: Option<&str>,
) -> String {
    let mut cookie = rivex_http::SetCookie::new(name, value);
    if let Some(ma) = max_age {
        cookie = cookie.max_age(ma);
    }
    if let Some(exp) = expires {
        cookie = cookie.expires(exp);
    }
    if let Some(p) = path {
        cookie = cookie.path(p);
    }
    if let Some(d) = domain {
        cookie = cookie.domain(d);
    }
    if secure {
        cookie = cookie.secure();
    }
    if http_only {
        cookie = cookie.http_only();
    }
    if let Some(ss) = same_site {
        cookie = cookie.same_site(ss);
    }
    cookie.build()
}

#[pyfunction]
fn mime_from_path(path: &str) -> &'static str {
    rivex_http::mime_from_path(std::path::Path::new(path))
}

#[pyfunction]
fn read_static_file(py: Python<'_>, path: &str) -> PyResult<Option<PyObject>> {
    match rivex_http::read_file(std::path::Path::new(path)) {
        Some((body, mime, size)) => {
            let tuple = PyTuple::new_bound(
                py,
                &[
                    PyBytes::new_bound(py, &body).to_object(py),
                    mime.to_object(py),
                    size.to_object(py),
                ],
            );
            Ok(Some(tuple.into()))
        }
        None => Ok(None),
    }
}

#[pyfunction]
fn resolve_static_path(directory: &str, request_path: &str) -> Option<String> {
    rivex_http::resolve_static_path(std::path::Path::new(directory), request_path)
        .map(|p| p.to_string_lossy().into_owned())
}

#[pyfunction]
#[pyo3(signature = (value, name, gt=None, ge=None, lt=None, le=None))]
fn validate_number(
    value: f64,
    name: &str,
    gt: Option<f64>,
    ge: Option<f64>,
    lt: Option<f64>,
    le: Option<f64>,
) -> Option<String> {
    if let Some(gt_val) = gt {
        if value <= gt_val {
            return Some(format!("{}: must be > {}", name, gt_val));
        }
    }
    if let Some(ge_val) = ge {
        if value < ge_val {
            return Some(format!("{}: must be >= {}", name, ge_val));
        }
    }
    if let Some(lt_val) = lt {
        if value >= lt_val {
            return Some(format!("{}: must be < {}", name, lt_val));
        }
    }
    if let Some(le_val) = le {
        if value > le_val {
            return Some(format!("{}: must be <= {}", name, le_val));
        }
    }
    None
}

#[pyfunction]
#[pyo3(signature = (value, name, min_length=None, max_length=None, pattern=None))]
fn validate_string(
    value: &str,
    name: &str,
    min_length: Option<usize>,
    max_length: Option<usize>,
    pattern: Option<&str>,
) -> Option<String> {
    if let Some(min) = min_length {
        if value.len() < min {
            return Some(format!("{}: min length is {}", name, min));
        }
    }
    if let Some(max) = max_length {
        if value.len() > max {
            return Some(format!("{}: max length is {}", name, max));
        }
    }
    if let Some(pat) = pattern {
        if !value.contains(pat) && pat != value {
            return Some(format!("{}: does not match pattern {}", name, pat));
        }
    }
    None
}

#[pyfunction]
fn ws_encode_text(py: Python<'_>, data: &str) -> PyObject {
    let frame = rivex_ws::encode_frame(&rivex_ws::Message::Text(data.to_string()));
    PyBytes::new_bound(py, &frame).into()
}

#[pyfunction]
fn ws_encode_binary(py: Python<'_>, data: &[u8]) -> PyObject {
    let frame = rivex_ws::encode_frame(&rivex_ws::Message::Binary(data.to_vec()));
    PyBytes::new_bound(py, &frame).into()
}

#[pyfunction]
fn ws_encode_close(py: Python<'_>, code: u16, reason: &str) -> PyObject {
    let frame = rivex_ws::encode_frame(&rivex_ws::Message::Close(Some(rivex_ws::CloseFrame {
        code,
        reason: reason.to_string(),
    })));
    PyBytes::new_bound(py, &frame).into()
}

#[pyfunction]
fn ws_decode_frame(py: Python<'_>, data: &[u8]) -> PyResult<Option<PyObject>> {
    match rivex_ws::decode_frame(data) {
        Ok(Some((msg, consumed))) => {
            let (opcode, payload): (u8, Vec<u8>) = match msg {
                rivex_ws::Message::Text(s) => (1, s.into_bytes()),
                rivex_ws::Message::Binary(b) => (2, b),
                rivex_ws::Message::Close(frame) => {
                    let mut buf = Vec::new();
                    if let Some(f) = frame {
                        buf.extend_from_slice(&f.code.to_be_bytes());
                        buf.extend_from_slice(f.reason.as_bytes());
                    }
                    (8, buf)
                }
                rivex_ws::Message::Ping(b) => (9, b),
                rivex_ws::Message::Pong(b) => (10, b),
            };
            let tuple = PyTuple::new_bound(
                py,
                &[
                    opcode.to_object(py),
                    PyBytes::new_bound(py, &payload).to_object(py),
                    consumed.to_object(py),
                ],
            );
            Ok(Some(tuple.into()))
        }
        Ok(None) => Ok(None),
        Err(e) => Err(pyo3::exceptions::PyValueError::new_err(e.to_string())),
    }
}

#[pyfunction]
#[pyo3(signature = (title, openapi_url, logo_url=None, description=None, favicon_url=None))]
fn render_docs_html(
    title: &str,
    openapi_url: &str,
    logo_url: Option<&str>,
    description: Option<&str>,
    favicon_url: Option<&str>,
) -> String {
    rivex_http::render_docs_html(title, openapi_url, logo_url, description, favicon_url)
}

#[pyfunction]
#[pyo3(signature = (title, openapi_url, favicon_url=None))]
fn render_redoc_html(title: &str, openapi_url: &str, favicon_url: Option<&str>) -> String {
    rivex_http::render_redoc_html(title, openapi_url, favicon_url)
}

#[pyfunction]
#[pyo3(signature = (title, version, docs_url=None, favicon_url=None))]
fn render_health_html(
    title: &str,
    version: &str,
    docs_url: Option<&str>,
    favicon_url: Option<&str>,
) -> String {
    rivex_http::render_health_html(title, version, docs_url, favicon_url)
}

// ---------------------------------------------------------------------------
// Sync request dispatcher (used by TestClient)
// ---------------------------------------------------------------------------

struct RouteInfo {
    method: String,
    path_pattern: String,
    constraints: HashMap<String, rivex_routing::TypeConstraint>,
    host: Option<String>,
    handler: PyObject,
    in_trie: bool,
}

#[pyclass]
pub struct RivexSyncApp {
    router: rivex_routing::Router<usize>,
    routes: Vec<RouteInfo>,
}

#[pymethods]
impl RivexSyncApp {
    #[new]
    fn new() -> Self {
        Self {
            router: rivex_routing::Router::new(),
            routes: Vec::new(),
        }
    }

    #[pyo3(signature = (method, path, handler, host=None))]
    fn add_route(
        &mut self,
        method: &str,
        path: &str,
        handler: PyObject,
        host: Option<&str>,
    ) -> PyResult<()> {
        let constraints = rivex_routing::extract_type_constraints(path);
        let has_host = host.is_some();
        let idx = self.routes.len();

        let mut in_trie = false;
        if !has_host {
            let matchit_path = convert_path_pattern(path);
            if self.router.insert(method, &matchit_path, idx).is_ok() {
                in_trie = true;
            }
        }

        self.routes.push(RouteInfo {
            method: method.to_uppercase(),
            path_pattern: path.to_string(),
            constraints,
            host: host.map(|h| h.to_string()),
            handler,
            in_trie,
        });

        Ok(())
    }

    fn dispatch(&self, py: Python<'_>, request_data: &Bound<'_, PyDict>) -> PyResult<PyObject> {
        let method: String = request_data
            .get_item("method")?
            .ok_or_else(|| pyo3::exceptions::PyKeyError::new_err("missing 'method'"))?
            .extract()?;
        let path: String = request_data
            .get_item("path")?
            .ok_or_else(|| pyo3::exceptions::PyKeyError::new_err("missing 'path'"))?
            .extract()?;

        let req_host = extract_host_from_request(request_data)?;

        if let Some((handler, params_map)) =
            self.resolve_internal(&method, &path, req_host.as_deref())
        {
            let params = PyDict::new_bound(py);
            for (k, v) in &params_map {
                params.set_item(k, v)?;
            }
            request_data.set_item("path_params", params)?;
            return handler.call1(py, (request_data,));
        }

        let resp = PyDict::new_bound(py);
        let has_method_match = self.routes.iter().any(|r| {
            if r.method == method || r.host.is_some() {
                return false;
            }
            if let Some(m) = rivex_routing::match_path(&r.path_pattern, &path) {
                let str_params: HashMap<String, String> =
                    m.into_iter().map(|(k, v)| (k, v.as_str())).collect();
                r.constraints.is_empty()
                    || rivex_routing::validate_path_params(&str_params, &r.constraints)
            } else {
                false
            }
        });

        if has_method_match {
            resp.set_item("status", 405u16)?;
            let hdr = PyTuple::new_bound(
                py,
                &[
                    "content-type".to_object(py),
                    "application/json".to_object(py),
                ],
            );
            resp.set_item("headers", PyList::new_bound(py, &[hdr]))?;
            resp.set_item(
                "body",
                PyBytes::new_bound(py, b"{\"detail\": \"Method Not Allowed\"}"),
            )?;
        } else {
            resp.set_item("status", 404u16)?;
            let hdr = PyTuple::new_bound(
                py,
                &[
                    "content-type".to_object(py),
                    "application/json".to_object(py),
                ],
            );
            resp.set_item("headers", PyList::new_bound(py, &[hdr]))?;
            resp.set_item(
                "body",
                PyBytes::new_bound(py, b"{\"detail\": \"Not Found\"}"),
            )?;
        }
        Ok(resp.into())
    }

    #[pyo3(signature = (method, path, host=None))]
    fn resolve<'py>(
        &self,
        py: Python<'py>,
        method: &str,
        path: &str,
        host: Option<&str>,
    ) -> PyResult<Option<Bound<'py, PyTuple>>> {
        match self.resolve_internal(method, path, host) {
            Some((handler, params_map)) => {
                let params = PyDict::new_bound(py);
                for (k, v) in &params_map {
                    params.set_item(k, v)?;
                }
                let tuple = PyTuple::new_bound(
                    py,
                    &[
                        handler.clone_ref(py).into_bound(py).into_any(),
                        params.into_any(),
                    ],
                );
                Ok(Some(tuple))
            }
            None => Ok(None),
        }
    }

    #[pyo3(signature = (method, path, host=None))]
    fn has_route(&self, method: &str, path: &str, host: Option<&str>) -> bool {
        self.resolve_internal(method, path, host).is_some()
    }

    fn methods_for_path(&self, path: &str) -> Vec<String> {
        self.router.methods_for_path(path)
    }
}

impl RivexSyncApp {
    fn resolve_internal(
        &self,
        method: &str,
        path: &str,
        host: Option<&str>,
    ) -> Option<(&PyObject, HashMap<String, String>)> {
        // First: try host-specific routes (not in trie) via regex match
        if let Some(req_host) = host {
            for route in &self.routes {
                if route.method != method {
                    continue;
                }
                if let Some(route_host) = &route.host {
                    if route_host != req_host {
                        continue;
                    }
                    let m = rivex_routing::match_path(&route.path_pattern, path)?;
                    let str_params: HashMap<String, String> =
                        m.into_iter().map(|(k, v)| (k, v.as_str())).collect();
                    if !route.constraints.is_empty()
                        && !rivex_routing::validate_path_params(&str_params, &route.constraints)
                    {
                        continue;
                    }
                    return Some((&route.handler, str_params));
                }
            }
        }

        // Second: try trie-based resolution (fast path)
        if let Some(matched) = self.router.resolve(method, path) {
            let route = &self.routes[*matched.handler];
            let str_params = matched.params.into_map();
            if route.constraints.is_empty()
                || rivex_routing::validate_path_params(&str_params, &route.constraints)
            {
                return Some((&route.handler, str_params));
            }
        }

        // Third: fallback linear scan for non-trie routes without host
        for route in &self.routes {
            if route.method != method || route.in_trie || route.host.is_some() {
                continue;
            }
            if let Some(m) = rivex_routing::match_path(&route.path_pattern, path) {
                let str_params: HashMap<String, String> =
                    m.into_iter().map(|(k, v)| (k, v.as_str())).collect();
                if !route.constraints.is_empty()
                    && !rivex_routing::validate_path_params(&str_params, &route.constraints)
                {
                    continue;
                }
                return Some((&route.handler, str_params));
            }
        }

        None
    }
}

fn extract_host_from_request(request_data: &Bound<'_, PyDict>) -> PyResult<Option<String>> {
    if let Some(headers_val) = request_data.get_item("headers")? {
        if let Ok(list) = headers_val.downcast::<PyList>() {
            for item in list.iter() {
                if let Ok(tuple) = item.extract::<(String, String)>() {
                    if tuple.0.eq_ignore_ascii_case("host") {
                        return Ok(Some(tuple.1));
                    }
                }
            }
        }
    }
    Ok(None)
}

// ---------------------------------------------------------------------------
// Sync HTTP server (std::net + httparse, no tokio for networking)
// ---------------------------------------------------------------------------

#[pyclass]
pub struct RivexSyncServer {
    routes: Vec<(String, String, Arc<PyObject>, bool, bool, bool, u16, bool)>,
    /// Const-route registrations. Each entry is (method, path,
    /// status, body_bytes, headers_map). We store the rendered
    /// RivexResponse next to it so the const_router can be built
    /// once at sync-server start, not per request.
    const_routes: Vec<(String, String, u16, Vec<u8>, rivex_http::HeaderMap)>,
    /// Tier 1 security config (CORS, CSRF, HSTS, trusted hosts,
    /// XSS escaping, body size limit). `None` means no security
    /// middleware is installed.
    security: Option<rivex_server::SecurityConfig>,
    /// Tier 2 observability flags (mirrors the async server).
    obs_metrics: bool,
    obs_metrics_path: String,
    obs_tracing: bool,
    obs_tracing_span_name: String,
    obs_json_logging: bool,
    obs_health: bool,
    obs_health_liveness: String,
    obs_health_readiness: String,
    /// Tier 4 JWT auth config.
    auth_jwt: Option<rivex_middleware::auth::JwtAuthConfig>,
}

#[pymethods]
impl RivexSyncServer {
    #[new]
    fn new() -> Self {
        Self {
            routes: Vec::new(),
            const_routes: Vec::new(),
            security: None,
            obs_metrics: false,
            obs_metrics_path: "/metrics".to_string(),
            obs_tracing: false,
            obs_tracing_span_name: "http_request".to_string(),
            obs_json_logging: false,
            obs_health: false,
            obs_health_liveness: "/healthz".to_string(),
            obs_health_readiness: "/readyz".to_string(),
            auth_jwt: None,
        }
    }

    /// Register a const (pre-baked) response for the given
    /// (method, path). The response is fully constructed here and
    /// served as-is on every match — no Python handler, no
    /// middleware, no trie walk. Same API as the async server's
    /// ``RivexServer.add_const_route``.
    #[pyo3(signature = (method, path, status=200, body=None, headers=None))]
    fn add_const_route(
        &mut self,
        py: Python<'_>,
        method: &str,
        path: &str,
        status: u16,
        body: Option<Vec<u8>>,
        headers: Option<pyo3::Bound<'_, pyo3::types::PyAny>>,
    ) -> PyResult<()> {
        if path.contains('{') {
            return Err(pyo3::exceptions::PyValueError::new_err(
                "const_route does not support path parameters (use a regular route)",
            ));
        }
        // Convert body. Accepts bytes/bytearray, falls back to utf-8 str.
        let body_bytes: Vec<u8> = match body {
            Some(b) => b,
            None => Vec::new(),
        };
        // Convert headers. Accepts list[(str, str)], dict, or None.
        let header_map = headers
            .map(|h| pyheaders_to_headermap(py, &h))
            .transpose()?
            .unwrap_or_default();
        self.const_routes.push((
            method.to_ascii_uppercase(),
            path.to_string(),
            status,
            body_bytes,
            header_map,
        ));
        Ok(())
    }

    /// Install Tier 1 security middleware on the sync engine.
    /// Same semantics as ``RivexServer.set_security``.
    #[pyo3(signature = (config=None))]
    fn set_security(
        &mut self,
        py: Python<'_>,
        config: Option<pyo3::Bound<'_, pyo3::types::PyAny>>,
    ) -> PyResult<()> {
        self.security = match config {
            Some(c) if !c.is_none() => Some(pydict_to_security_config(py, &c)?),
            _ => None,
        };
        Ok(())
    }

    /// Read the currently-installed Tier 1 security config.
    /// Returns ``None`` if no security middleware is installed.
    fn get_security<'py>(
        &self,
        py: Python<'py>,
    ) -> pyo3::Bound<'py, pyo3::types::PyAny> {
        match &self.security {
            Some(c) => security_config_to_pydict(py, c).into_any(),
            None => {
                let none = Python::None(py);
                let raw = none.as_ptr();
                unsafe { pyo3::Bound::from_owned_ptr(py, raw) }
            }
        }
    }

    /// Return the const-routes registered via ``add_const_route``
    /// as a list of ``(method, path, status, body, headers)`` tuples.
    /// See ``RivexServer.get_const_routes`` for the schema; both
    /// servers share the same wire format so the ASGI dispatcher
    /// can iterate them uniformly.
    fn get_const_routes<'py>(
        &self,
        py: Python<'py>,
    ) -> pyo3::Bound<'py, pyo3::types::PyList> {
        let list = pyo3::types::PyList::empty_bound(py);
        for (method, path, status, body, headers) in &self.const_routes {
            let entry = pyo3::types::PyTuple::new_bound(
                py,
                &[
                    method.to_object(py),
                    path.to_object(py),
                    status.to_object(py),
                    pyo3::types::PyBytes::new_bound(py, body).to_object(py),
                    headermap_to_pylist(py, headers).to_object(py),
                ],
            );
            list.append(entry).unwrap();
        }
        list
    }

    // ── Tier 2 observability (RivexSyncServer) ──
    //
    // The four built-in observability middlewares all run on
    // the same code path as the async server, so the flags
    // here are identical — the dispatcher decides which ones
    // to install when `run()` is called.

    #[pyo3(signature = (path="/metrics"))]
    fn set_metrics(&mut self, path: &str) {
        self.obs_metrics = true;
        self.obs_metrics_path = path.to_string();
    }
    fn clear_metrics(&mut self) { self.obs_metrics = false; }

    #[pyo3(signature = (span_name="http_request"))]
    fn set_tracing(&mut self, span_name: &str) {
        self.obs_tracing = true;
        self.obs_tracing_span_name = span_name.to_string();
    }
    fn clear_tracing(&mut self) { self.obs_tracing = false; }

    fn set_json_logging(&mut self) { self.obs_json_logging = true; }
    fn clear_json_logging(&mut self) { self.obs_json_logging = false; }

    #[pyo3(signature = (liveness_path="/healthz", readiness_path="/readyz"))]
    fn set_health(&mut self, liveness_path: &str, readiness_path: &str) {
        self.obs_health = true;
        self.obs_health_liveness = liveness_path.to_string();
        self.obs_health_readiness = readiness_path.to_string();
    }
    fn clear_health(&mut self) { self.obs_health = false; }

    #[pyo3(signature = (secret, algorithm="HS256", issuer=None, audience=None, required=true))]
    fn set_jwt_auth(&mut self, secret: &str, algorithm: &str, issuer: Option<&str>, audience: Option<&str>, required: bool) {
        self.auth_jwt = Some(rivex_middleware::JwtAuthConfig {
            secret: secret.to_string(),
            algorithm: algorithm.to_string(),
            issuer: issuer.map(String::from),
            audience: audience.map(String::from),
            required,
            ..Default::default()
        });
    }
    fn clear_jwt_auth(&mut self) { self.auth_jwt = None; }

    fn add_route(&mut self, py: Python<'_>, method: &str, path: &str, handler: PyObject) {
        let is_async = py
            .import_bound("asyncio")
            .and_then(|asyncio| asyncio.call_method1("iscoroutinefunction", (&handler,)))
            .and_then(|r| r.is_truthy())
            .unwrap_or(false);
        let skip_request = handler
            .getattr(py, "_rivex_skip_request")
            .and_then(|v| v.extract::<bool>(py))
            .unwrap_or(false);
        let direct_response = handler
            .getattr(py, "_rivex_direct_response")
            .and_then(|v| v.extract::<bool>(py))
            .unwrap_or(false);
        let status_code = handler
            .getattr(py, "_rivex_status_code")
            .and_then(|v| v.extract::<u16>(py))
            .unwrap_or(200);
        let debug = handler
            .getattr(py, "_rivex_debug")
            .and_then(|v| v.extract::<bool>(py))
            .unwrap_or(false);

        self.routes.push((
            method.to_uppercase(),
            path.to_string(),
            Arc::new(handler),
            is_async,
            skip_request,
            direct_response,
            status_code,
            debug,
        ));
    }

    #[pyo3(signature = (host, port, num_threads=None))]
    fn run(
        &self,
        py: Python<'_>,
        host: &str,
        port: u16,
        num_threads: Option<usize>,
    ) -> PyResult<()> {
        let routes = self.routes.clone();
        let _security: Option<rivex_server::SecurityConfig> = self.security.clone();
        let host = host.to_string();
        let threads = num_threads.unwrap_or(4);

        py.allow_threads(move || {
            let mut router = rivex_routing::Router::new();

            for (
                method,
                path,
                callback,
                is_async,
                skip_request,
                direct_response,
                status_code,
                debug,
            ) in routes
            {
                let matchit_path = convert_path_pattern(&path);
                let handler = make_sync_handler(
                    callback,
                    is_async,
                    skip_request,
                    direct_response,
                    status_code,
                    debug,
                );
                router
                    .insert(&method, &matchit_path, handler)
                    .map_err(|e| {
                        pyo3::exceptions::PyValueError::new_err(format!(
                            "Failed to add route {} {}: {}",
                            method, path, e
                        ))
                    })?;
            }

            // ── Wire the const routes into the const-router ────
            // Each pre-baked response becomes a (method, path) →
            // RivexResponse lookup that's O(1) on the hot path. The
            // const-router also pre-encodes the HTTP/1.1 wire
            // bytes at insert time, so the per-request cost is one
            // `Bytes::clone` + one `write_all` syscall.
            let mut const_router = rivex_routing::ConstRouter::new();
            for (method, path, status, body, headers) in &self.const_routes {
                let response = rivex_http::RivexResponse {
                    status: rivex_http::StatusCode::from_u16(*status)
                        .unwrap_or(rivex_http::StatusCode::OK),
                    headers: headers.clone(),
                    body: bytes::Bytes::copy_from_slice(body),
                };
                if let Err(e) = const_router.insert(method, path, response) {
                    return Err(pyo3::exceptions::PyValueError::new_err(
                        e.to_string(),
                    ));
                }
            }
            // Tier 2 observability on the sync server. We only
            // wire the const-router-friendly middlewares here
            // (health + metrics body); tracing and JSON-log are
            // accepted by the API but no-op until the sync
            // pipeline exists.
            let obs = rivex_middleware::ObservabilityConfig {
                metrics_path: if self.obs_metrics {
                    Some(self.obs_metrics_path.clone())
                } else {
                    None
                },
                tracing: self.obs_tracing,
                json_logging: self.obs_json_logging,
                liveness_path: if self.obs_health {
                    Some(self.obs_health_liveness.clone())
                } else {
                    None
                },
                readiness_path: if self.obs_health {
                    Some(self.obs_health_readiness.clone())
                } else {
                    None
                },
            };
            // Health endpoints on the sync const-router.
            if let (Some(live), Some(ready)) =
                (&obs.liveness_path, &obs.readiness_path)
            {
                let make_health_resp = |status: u16| {
                    let mut r = rivex_http::RivexResponse::new(
                        rivex_http::StatusCode::from_u16(status)
                            .unwrap_or(rivex_http::StatusCode::OK),
                    );
                    r.body = bytes::Bytes::from_static(b"{\"status\":\"ok\"}");
                    r.headers.insert(
                        rivex_http::header::CONTENT_TYPE,
                        rivex_http::HeaderValue::from_static("application/json"),
                    );
                    r
                };
                let _ = const_router.insert("GET", live, make_health_resp(200));
                let _ = const_router.insert("GET", ready, make_health_resp(200));
            }
            // Metrics endpoint on the sync const-router. The
            // /metrics body is rendered per-request by the sync
            // dispatcher (see sync_server.rs). The const-router
            // gets a sentinel "metrics" entry; the dispatcher
            // short-circuits on a special path.
            //
            // For the sync server, the metrics path is served by
            // the dispatcher in the same way as the async server
            // — the dispatcher checks the observability config
            // and renders the body when the request path matches.
            // We do NOT insert a const-route here because the
            // /metrics body is dynamic (changes per request).
            if obs.metrics_path.is_some() {
                rivex_middleware::init_metrics_registry();
            }
            if obs.json_logging {
                rivex_middleware::init_tracing_subscriber();
            }
            let state = Arc::new(SyncServerState {
                router,
                const_router,
                security: self.security.clone(),
                observability: Some(obs),
                date_header: Arc::new(rivex_http::DateHeader::spawn()),
                max_requests: 1000,
                idle_timeout: 60,
            });
            let addr = format!("{}:{}", host, port);

            serve_sync(&addr, state, threads)
                .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))
        })
    }
}

fn make_sync_handler(
    callback: Arc<PyObject>,
    is_async: bool,
    skip_request: bool,
    direct_response: bool,
    status_code: u16,
    debug: bool,
) -> SyncHandlerFn {
    Arc::new(move |request: RivexRequest| -> HandlerResponse {
        let cb = Arc::clone(&callback);
        let (tx, rx) = tokio::sync::oneshot::channel();

        if WORK_TX
            .send(WorkItem {
                callback: cb,
                is_async,
                skip_request,
                direct_response,
                status_code,
                debug,
                request,
                tx,
            })
            .is_err()
        {
            return HandlerResponse::Full(RivexResponse::internal_error());
        }

        match rx.blocking_recv() {
            Ok(Ok(response)) => response,
            Ok(Err(_)) => HandlerResponse::Full(RivexResponse::internal_error()),
            Err(_) => HandlerResponse::Full(RivexResponse::internal_error()),
        }
    })
}

// ---------------------------------------------------------------------------
// Routing helpers exposed to Python
// ---------------------------------------------------------------------------

#[pyfunction]
fn match_path<'py>(
    py: Python<'py>,
    pattern: &str,
    path: &str,
) -> PyResult<Option<Bound<'py, PyDict>>> {
    match rivex_routing::match_path(pattern, path) {
        Some(m) => {
            let dict = PyDict::new_bound(py);
            for (k, v) in m {
                match v {
                    MatchValue::Int(i) => dict.set_item(k, i)?,
                    MatchValue::Float(f) => dict.set_item(k, f)?,
                    MatchValue::Str(s) => dict.set_item(k, s)?,
                }
            }
            Ok(Some(dict))
        }
        None => Ok(None),
    }
}

#[pyfunction]
fn extract_type_constraints<'py>(py: Python<'py>, path: &str) -> PyResult<Bound<'py, PyDict>> {
    let constraints = rivex_routing::extract_type_constraints(path);
    let dict = PyDict::new_bound(py);
    for (name, tc) in constraints {
        let (kind, pattern): (&str, Option<&str>) = match &tc {
            rivex_routing::TypeConstraint::Int => ("int", None),
            rivex_routing::TypeConstraint::Float => ("float", None),
            rivex_routing::TypeConstraint::Uuid => ("uuid", None),
            rivex_routing::TypeConstraint::Str => ("str", None),
            rivex_routing::TypeConstraint::Path => ("path", None),
            rivex_routing::TypeConstraint::Re(p) => ("re", Some(p.as_str())),
        };
        let val = PyTuple::new_bound(py, &[kind.to_object(py), pattern.to_object(py)]);
        dict.set_item(name, val)?;
    }
    Ok(dict)
}

#[pyfunction]
fn validate_path_params(
    params: HashMap<String, String>,
    constraints: HashMap<String, (String, Option<String>)>,
) -> bool {
    let tc_map: HashMap<String, rivex_routing::TypeConstraint> = constraints
        .into_iter()
        .map(|(name, (kind, pattern))| {
            let tc = match kind.as_str() {
                "int" => rivex_routing::TypeConstraint::Int,
                "float" => rivex_routing::TypeConstraint::Float,
                "uuid" => rivex_routing::TypeConstraint::Uuid,
                "path" => rivex_routing::TypeConstraint::Path,
                "re" => rivex_routing::TypeConstraint::Re(pattern.unwrap_or_default()),
                _ => rivex_routing::TypeConstraint::Str,
            };
            (name, tc)
        })
        .collect();
    rivex_routing::validate_path_params(&params, &tc_map)
}

// ---------------------------------------------------------------------------
// JSON helpers for ASGI
// ---------------------------------------------------------------------------

#[pyfunction]
fn json_serialize(py: Python<'_>, obj: &Bound<'_, pyo3::PyAny>) -> PyResult<PyObject> {
    let bytes = json::dumps(py, obj)?;
    Ok(PyBytes::new_bound(py, &bytes).into())
}

#[pyfunction]
fn json_deserialize(py: Python<'_>, data: &[u8]) -> PyResult<PyObject> {
    json::loads(py, data)
}

// ---------------------------------------------------------------------------
// Crypto + parsing helpers exposed to Python
// ---------------------------------------------------------------------------

#[pyfunction]
#[pyo3(signature = (payload_json, secret, expires_in=None))]
fn jwt_encode(payload_json: &str, secret: &str, expires_in: Option<u64>) -> PyResult<String> {
    rivex_http::crypto::jwt_encode(payload_json, secret, expires_in)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
}

#[pyfunction]
#[pyo3(signature = (token, secret, verify=true))]
fn jwt_decode(token: &str, secret: &str, verify: bool) -> PyResult<String> {
    rivex_http::crypto::jwt_decode(token, secret, verify).map_err(|e| match e {
        rivex_http::crypto::JwtError::ExpiredToken => {
            pyo3::exceptions::PyValueError::new_err("expired")
        }
        _ => pyo3::exceptions::PyValueError::new_err(e.to_string()),
    })
}

#[pyfunction]
fn session_sign(py: Python<'_>, data: &[u8], secret: &[u8]) -> String {
    let _ = py;
    rivex_http::crypto::session_sign(data, secret)
}

#[pyfunction]
fn session_verify(py: Python<'_>, token: &str, secret: &[u8]) -> Option<PyObject> {
    rivex_http::crypto::session_verify(token, secret)
        .map(|data| PyBytes::new_bound(py, &data).into())
}

#[pyfunction]
fn csrf_generate_token(secret: &[u8]) -> String {
    rivex_http::crypto::csrf_generate_token(secret)
}

#[pyfunction]
fn hmac_compare(a: &str, b: &str) -> bool {
    rivex_http::crypto::constant_time_eq(a, b)
}

#[pyfunction]
fn md5_hex(py: Python<'_>, data: &[u8]) -> String {
    let _ = py;
    rivex_http::crypto::md5_hex(data)
}

#[pyfunction]
fn parse_accept<'py>(py: Python<'py>, header: &str) -> PyResult<Bound<'py, PyList>> {
    let parsed = rivex_http::negotiate::parse_accept(header);
    let items: Vec<Bound<'_, PyTuple>> = parsed
        .into_iter()
        .map(|(media, q)| PyTuple::new_bound(py, &[media.to_object(py), q.to_object(py)]))
        .collect();
    Ok(PyList::new_bound(py, &items))
}

#[pyfunction]
fn best_match(header: &str, available: Vec<String>) -> Option<String> {
    let refs: Vec<&str> = available.iter().map(|s| s.as_str()).collect();
    rivex_http::negotiate::best_match(header, &refs)
}

#[pyfunction]
fn parse_query_string<'py>(py: Python<'py>, qs: &str) -> PyResult<Bound<'py, PyDict>> {
    let parsed = rivex_http::parse::parse_query_string(qs);
    let dict = PyDict::new_bound(py);
    for (key, values) in parsed {
        if values.len() == 1 {
            dict.set_item(key, &values[0])?;
        } else {
            let list = PyList::new_bound(py, &values);
            dict.set_item(key, list)?;
        }
    }
    Ok(dict)
}

#[pyfunction]
fn parse_bearer_token(authorization: &str) -> Option<String> {
    rivex_http::parse::parse_bearer_token(authorization)
}

#[pyfunction]
fn parse_basic_auth<'py>(
    py: Python<'py>,
    authorization: &str,
) -> PyResult<Option<Bound<'py, PyTuple>>> {
    match rivex_http::parse::parse_basic_auth(authorization) {
        Some(creds) => {
            let tuple = PyTuple::new_bound(
                py,
                &[creds.username.to_object(py), creds.password.to_object(py)],
            );
            Ok(Some(tuple))
        }
        None => Ok(None),
    }
}

#[pyfunction]
#[pyo3(signature = (headers, remote_addr=None))]
fn extract_client_ip(headers: Vec<(String, String)>, remote_addr: Option<&str>) -> String {
    rivex_http::parse::extract_client_ip(&headers, remote_addr)
}

#[pyfunction]
#[pyo3(signature = (data, event=None, id=None, retry=None))]
fn format_sse_event(
    data: &str,
    event: Option<&str>,
    id: Option<&str>,
    retry: Option<u32>,
) -> String {
    rivex_http::parse::format_sse_event(data, event, id, retry)
}

// ---------------------------------------------------------------------------
// Compression + middleware
// ---------------------------------------------------------------------------

#[pyfunction]
fn gzip_compress(py: Python<'_>, data: &[u8]) -> PyResult<PyObject> {
    rivex_http::compress::gzip_encode(data)
        .map(|compressed| PyBytes::new_bound(py, &compressed).into())
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
}

#[pyfunction]
fn gzip_decompress(py: Python<'_>, data: &[u8]) -> PyResult<PyObject> {
    rivex_http::compress::gzip_decode(data)
        .map(|decompressed| PyBytes::new_bound(py, &decompressed).into())
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
}

#[pyfunction]
fn should_compress(content_type: &str, body_len: usize) -> bool {
    rivex_http::compress::should_compress(content_type, body_len)
}

#[pyfunction]
fn parse_multipart<'py>(
    py: Python<'py>,
    content_type: &str,
    body: &[u8],
) -> PyResult<Bound<'py, PyList>> {
    let form = rivex_http::multipart::MultipartForm::parse(content_type, body)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
    let items: Vec<Bound<'_, PyDict>> = form
        .fields
        .into_iter()
        .map(|field| {
            let dict = PyDict::new_bound(py);
            dict.set_item("name", &field.name).unwrap();
            dict.set_item("filename", field.filename.as_deref())
                .unwrap();
            dict.set_item("content_type", field.content_type.as_deref())
                .unwrap();
            dict.set_item("data", PyBytes::new_bound(py, &field.data))
                .unwrap();
            dict
        })
        .collect();
    Ok(PyList::new_bound(py, &items))
}

#[pyfunction]
fn coerce_value(py: Python<'_>, value: &str, target_type: &str) -> PyResult<PyObject> {
    match rivex_http::parse::coerce_value(value, target_type) {
        Ok(v) => match v {
            rivex_http::parse::CoercedValue::Int(i) => Ok(i.to_object(py)),
            rivex_http::parse::CoercedValue::Float(f) => Ok(f.to_object(py)),
            rivex_http::parse::CoercedValue::Bool(b) => Ok(b.to_object(py)),
            rivex_http::parse::CoercedValue::Str(s) => Ok(s.to_object(py)),
        },
        Err(e) => Err(pyo3::exceptions::PyValueError::new_err(e)),
    }
}

#[pyfunction]
fn extract_content_type(headers: Vec<(String, String)>) -> Option<String> {
    rivex_http::parse::extract_content_type(&headers)
}

#[pyfunction]
fn generate_request_id() -> String {
    rivex_http::parse::generate_uuid_v4()
}

#[pyfunction]
fn build_redirect_url(path: &str, query_string: &str, host: &str) -> String {
    rivex_http::parse::build_redirect_url(path, query_string, host)
}

#[pyfunction]
fn check_trusted_host(host_header: &str, allowed_hosts: Vec<String>) -> bool {
    let refs: Vec<&str> = allowed_hosts.iter().map(|s| s.as_str()).collect();
    rivex_http::parse::check_trusted_host(host_header, &refs)
}

#[pyfunction]
fn etag_matches(etag: &str, if_none_match: &str) -> bool {
    rivex_http::parse::etag_matches(etag, if_none_match)
}

#[pyfunction]
fn is_origin_allowed(origin: &str, allowed_origins: Vec<String>) -> bool {
    let refs: Vec<&str> = allowed_origins.iter().map(|s| s.as_str()).collect();
    rivex_http::cors::is_origin_allowed(origin, &refs)
}

#[pyfunction]
#[pyo3(signature = (origin, allow_origins, allow_methods, allow_headers, expose_headers, allow_credentials, max_age, is_preflight))]
fn build_cors_headers<'py>(
    py: Python<'py>,
    origin: &str,
    allow_origins: Vec<String>,
    allow_methods: Vec<String>,
    allow_headers: Vec<String>,
    expose_headers: Vec<String>,
    allow_credentials: bool,
    max_age: u64,
    is_preflight: bool,
) -> PyResult<Bound<'py, PyList>> {
    let config = rivex_http::cors::CorsConfig {
        allow_origins,
        allow_methods,
        allow_headers,
        expose_headers,
        allow_credentials,
        max_age,
    };
    let headers = rivex_http::cors::build_cors_headers(origin, &config, is_preflight);
    let items: Vec<Bound<'_, PyTuple>> = headers
        .into_iter()
        .map(|(k, v)| PyTuple::new_bound(py, &[k.to_object(py), v.to_object(py)]))
        .collect();
    Ok(PyList::new_bound(py, &items))
}

#[pyfunction]
fn headers_get(headers: Vec<(String, String)>, name: &str) -> Option<String> {
    rivex_http::headers::headers_get(&headers, name)
}

#[pyfunction]
fn headers_get_all(headers: Vec<(String, String)>, name: &str) -> Vec<String> {
    rivex_http::headers::headers_get_all(&headers, name)
}

// ---------------------------------------------------------------------------
// Webhook verification (migrated from Python webhooks.py)
// ---------------------------------------------------------------------------

#[pyfunction]
#[pyo3(signature = (payload, signature, secret, provider="generic", tolerance=300))]
fn webhook_verify(
    payload: &[u8],
    signature: &str,
    secret: &[u8],
    provider: &str,
    tolerance: u64,
) -> PyResult<bool> {
    rivex_http::crypto::webhook_verify(payload, signature, secret, provider, tolerance)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e))
}

// ---------------------------------------------------------------------------
// WebSocket accept key (migrated from Python websocket.py)
// ---------------------------------------------------------------------------

#[pyfunction]
fn ws_compute_accept_key(key: &str) -> String {
    rivex_ws::compute_accept_key(key)
}

#[pyfunction]
fn ws_is_upgrade(headers: Vec<(String, String)>) -> bool {
    rivex_ws::is_websocket_upgrade(&headers)
}

// ---------------------------------------------------------------------------
// jsonable_encoder (migrated from Python encoders.py)
// ---------------------------------------------------------------------------

#[pyfunction]
#[pyo3(signature = (value, include=None, exclude=None, exclude_none=false))]
fn jsonable_encoder_py(
    py: Python<'_>,
    value: &Bound<'_, pyo3::PyAny>,
    include: Option<Vec<String>>,
    exclude: Option<Vec<String>>,
    exclude_none: bool,
) -> PyResult<PyObject> {
    let json_bytes = json::dumps(py, value)?;
    let value_json: serde_json::Value = serde_json::from_slice(&json_bytes)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
    let include_set = include.map(|v| v.into_iter().collect::<std::collections::HashSet<_>>());
    let exclude_set = exclude.map(|v| v.into_iter().collect::<std::collections::HashSet<_>>());
    let result = rivex_http::crypto::jsonable_encoder(&value_json, include_set.as_ref(), exclude_set.as_ref(), exclude_none);
    let result_bytes = serde_json::to_vec(&result)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
    json::loads(py, &result_bytes)
}

/// Fast path: input and output are already JSON strings, skipping
/// Python Object <-> JSON text conversion entirely. ~2× faster when
/// you already have serialised JSON (e.g. stored in a cache).
#[pyfunction]
#[pyo3(signature = (value, include=None, exclude=None, exclude_none=false))]
fn jsonable_encoder_json(
    value: &str,
    include: Option<Vec<String>>,
    exclude: Option<Vec<String>>,
    exclude_none: bool,
) -> PyResult<String> {
    let value_json: serde_json::Value = serde_json::from_str(value)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(format!("invalid JSON: {}", e)))?;
    let include_set = include.map(|v| v.into_iter().collect::<std::collections::HashSet<_>>());
    let exclude_set = exclude.map(|v| v.into_iter().collect::<std::collections::HashSet<_>>());
    let result = rivex_http::crypto::jsonable_encoder(&value_json, include_set.as_ref(), exclude_set.as_ref(), exclude_none);
    serde_json::to_string(&result)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(format!("serialization error: {}", e)))
}

// ---------------------------------------------------------------------------
// AsyncAPI spec generation (migrated from Python asyncapi.py)
// ---------------------------------------------------------------------------

#[pyfunction]
#[pyo3(signature = (title, version, ws_routes, description=None, servers=None))]
fn generate_asyncapi(
    py: Python<'_>,
    title: &str,
    version: &str,
    ws_routes: Vec<(String, Option<String>, Option<String>)>,
    description: Option<&str>,
    servers: Option<Vec<(String, String, Option<String>)>>,
) -> PyResult<PyObject> {
    let routes: Vec<rivex_asyncapi::WsRoute> = ws_routes
        .into_iter()
        .map(|(path, summary, desc)| rivex_asyncapi::WsRoute {
            path,
            description: desc,
            summary,
        })
        .collect();
    let svrs = servers.unwrap_or_default()
        .into_iter()
        .map(|(url, protocol, description)| rivex_asyncapi::Server {
            url,
            protocol,
            description,
        })
        .collect();
    let spec = rivex_asyncapi::generate_asyncapi(title, version, description, &routes, svrs);
    let json_bytes = serde_json::to_vec(&spec)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
    json::loads(py, &json_bytes)
}

#[pyfunction]
fn build_asyncapi_html(asyncapi_url: &str, title: &str) -> String {
    rivex_asyncapi::build_asyncapi_html(asyncapi_url, title)
}

// ---------------------------------------------------------------------------
// Module registration
// ---------------------------------------------------------------------------

#[pymodule]
fn rivex_core(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<RivexServer>()?;
    m.add_class::<RivexSyncServer>()?;
    m.add_class::<RivexSyncApp>()?;
    m.add_class::<RivexASGI>()?;
    m.add_class::<SharedState>()?;
    m.add_class::<RateLimitState>()?;
    m.add_class::<StreamSender>()?;
    m.add_class::<PyWebSocket>()?;
    m.add_function(wrap_pyfunction!(create_stream, m)?)?;
    m.add_function(wrap_pyfunction!(create_stream_sender, m)?)?;
    m.add_function(wrap_pyfunction!(parse_cookies, m)?)?;
    m.add_function(wrap_pyfunction!(build_set_cookie, m)?)?;
    m.add_function(wrap_pyfunction!(mime_from_path, m)?)?;
    m.add_function(wrap_pyfunction!(read_static_file, m)?)?;
    m.add_function(wrap_pyfunction!(resolve_static_path, m)?)?;
    m.add_function(wrap_pyfunction!(validate_number, m)?)?;
    m.add_function(wrap_pyfunction!(validate_string, m)?)?;
    m.add_function(wrap_pyfunction!(ws_encode_text, m)?)?;
    m.add_function(wrap_pyfunction!(ws_encode_binary, m)?)?;
    m.add_function(wrap_pyfunction!(ws_encode_close, m)?)?;
    m.add_function(wrap_pyfunction!(ws_decode_frame, m)?)?;
    m.add_function(wrap_pyfunction!(render_docs_html, m)?)?;
    m.add_function(wrap_pyfunction!(render_redoc_html, m)?)?;
    m.add_function(wrap_pyfunction!(render_health_html, m)?)?;
    m.add_function(wrap_pyfunction!(json_serialize, m)?)?;
    m.add_function(wrap_pyfunction!(json_deserialize, m)?)?;
    m.add_function(wrap_pyfunction!(match_path, m)?)?;
    m.add_function(wrap_pyfunction!(extract_type_constraints, m)?)?;
    m.add_function(wrap_pyfunction!(validate_path_params, m)?)?;
    // Crypto
    m.add_function(wrap_pyfunction!(jwt_encode, m)?)?;
    m.add_function(wrap_pyfunction!(jwt_decode, m)?)?;
    m.add_function(wrap_pyfunction!(session_sign, m)?)?;
    m.add_function(wrap_pyfunction!(session_verify, m)?)?;
    m.add_function(wrap_pyfunction!(csrf_generate_token, m)?)?;
    m.add_function(wrap_pyfunction!(hmac_compare, m)?)?;
    m.add_function(wrap_pyfunction!(md5_hex, m)?)?;
    // Parsing
    m.add_function(wrap_pyfunction!(parse_accept, m)?)?;
    m.add_function(wrap_pyfunction!(best_match, m)?)?;
    m.add_function(wrap_pyfunction!(parse_query_string, m)?)?;
    m.add_function(wrap_pyfunction!(parse_bearer_token, m)?)?;
    m.add_function(wrap_pyfunction!(parse_basic_auth, m)?)?;
    m.add_function(wrap_pyfunction!(extract_client_ip, m)?)?;
    m.add_function(wrap_pyfunction!(format_sse_event, m)?)?;
    // Compression + middleware
    m.add_function(wrap_pyfunction!(gzip_compress, m)?)?;
    m.add_function(wrap_pyfunction!(gzip_decompress, m)?)?;
    m.add_function(wrap_pyfunction!(should_compress, m)?)?;
    m.add_function(wrap_pyfunction!(parse_multipart, m)?)?;
    m.add_function(wrap_pyfunction!(coerce_value, m)?)?;
    m.add_function(wrap_pyfunction!(extract_content_type, m)?)?;
    m.add_function(wrap_pyfunction!(generate_request_id, m)?)?;
    m.add_function(wrap_pyfunction!(build_redirect_url, m)?)?;
    m.add_function(wrap_pyfunction!(check_trusted_host, m)?)?;
    m.add_function(wrap_pyfunction!(etag_matches, m)?)?;
    m.add_function(wrap_pyfunction!(is_origin_allowed, m)?)?;
    m.add_function(wrap_pyfunction!(build_cors_headers, m)?)?;
    m.add_function(wrap_pyfunction!(headers_get, m)?)?;
    m.add_function(wrap_pyfunction!(headers_get_all, m)?)?;
    // Webhook verification
    m.add_function(wrap_pyfunction!(webhook_verify, m)?)?;
    // WebSocket accept key + upgrade check
    m.add_function(wrap_pyfunction!(ws_compute_accept_key, m)?)?;
    m.add_function(wrap_pyfunction!(ws_is_upgrade, m)?)?;
    // jsonable_encoder
    m.add_function(wrap_pyfunction!(jsonable_encoder_py, m)?)?;
    m.add_function(wrap_pyfunction!(jsonable_encoder_json, m)?)?;
    // AsyncAPI spec generation
    m.add_function(wrap_pyfunction!(generate_asyncapi, m)?)?;
    m.add_function(wrap_pyfunction!(build_asyncapi_html, m)?)?;
    // Password hashing
    m.add_function(wrap_pyfunction!(hasher::hash_password, m)?)?;
    m.add_function(wrap_pyfunction!(hasher::verify_password, m)?)?;
    m.add_function(wrap_pyfunction!(hasher::hash_bcrypt, m)?)?;
    m.add_function(wrap_pyfunction!(hasher::hash_argon2, m)?)?;
    // Encoding
    m.add_function(wrap_pyfunction!(encoding::b64_encode, m)?)?;
    m.add_function(wrap_pyfunction!(encoding::b64_decode, m)?)?;
    m.add_function(wrap_pyfunction!(encoding::b64url_encode, m)?)?;
    m.add_function(wrap_pyfunction!(encoding::b64url_decode, m)?)?;
    m.add_function(wrap_pyfunction!(encoding::hex_encode, m)?)?;
    m.add_function(wrap_pyfunction!(encoding::hex_decode, m)?)?;
    m.add_function(wrap_pyfunction!(encoding::url_encode, m)?)?;
    m.add_function(wrap_pyfunction!(encoding::url_decode, m)?)?;
    // Cache
    m.add_class::<cache::RustCache>()?;
    // Gen (Rust-native list comprehension → JSON)
    m.add_class::<gen::GenField>()?;
    m.add_class::<gen::CompiledGen>()?;
    m.add_function(wrap_pyfunction!(gen::gen_list_json, m)?)?;
    m.add_function(wrap_pyfunction!(gen::gen_wrapped_list_json, m)?)?;
    m.add_function(wrap_pyfunction!(gen::gen_object_json, m)?)?;
    m.add_function(wrap_pyfunction!(gen::gen_array_json, m)?)?;
    m.add_function(wrap_pyfunction!(gen::gen_dict_py, m)?)?;
    m.add_function(wrap_pyfunction!(gen::gen_set_py, m)?)?;
    m.add_function(wrap_pyfunction!(gen::gen_frozenset_py, m)?)?;
    m.add_function(wrap_pyfunction!(gen::gen_tuple_py, m)?)?;
    m.add_function(wrap_pyfunction!(gen::gen_pylist, m)?)?;
    m.add_function(wrap_pyfunction!(gen::gen_csv, m)?)?;
    m.add_function(wrap_pyfunction!(gen::gen_ndjson, m)?)?;
    m.add_function(wrap_pyfunction!(gen::gen_matrix_json, m)?)?;
    m.add_function(wrap_pyfunction!(gen::gen_pairs_json, m)?)?;
    m.add_function(wrap_pyfunction!(gen::gen_namedtuple_py, m)?)?;
    m.add_function(wrap_pyfunction!(gen::gen_counter_py, m)?)?;
    m.add_function(wrap_pyfunction!(gen::gen_bytes_raw, m)?)?;
    m.add_function(wrap_pyfunction!(gen::gen_merge_json, m)?)?;
    m.add_function(wrap_pyfunction!(gen::gen_list_json_offset, m)?)?;
    m.add_function(wrap_pyfunction!(gen::gen_par_json, m)?)?;
    // Text utilities
    text::register(m)?;
    // Regex
    m.add_class::<re::RustRegex>()?;
    m.add_function(wrap_pyfunction!(re::re_match, m)?)?;
    m.add_function(wrap_pyfunction!(re::re_find_all, m)?)?;
    m.add_function(wrap_pyfunction!(re::re_replace, m)?)?;
    m.add_function(wrap_pyfunction!(re::re_split, m)?)?;
    // Validators
    m.add_function(wrap_pyfunction!(validate::validate_email, m)?)?;
    m.add_function(wrap_pyfunction!(validate::validate_url, m)?)?;
    m.add_function(wrap_pyfunction!(validate::validate_ip, m)?)?;
    m.add_function(wrap_pyfunction!(validate::validate_uuid, m)?)?;
    m.add_function(wrap_pyfunction!(validate::validate_json_schema, m)?)?;
    m.add_function(wrap_pyfunction!(validate::is_ascii, m)?)?;
    m.add_function(wrap_pyfunction!(validate::validate_phone, m)?)?;
    // Datetime (ISO 8601 + HTTP-date)
    m.add_function(wrap_pyfunction!(datetime::parse_iso8601, m)?)?;
    m.add_function(wrap_pyfunction!(datetime::format_iso8601, m)?)?;
    m.add_function(wrap_pyfunction!(datetime::timestamp_to_iso, m)?)?;
    m.add_function(wrap_pyfunction!(datetime::iso_to_timestamp, m)?)?;
    m.add_function(wrap_pyfunction!(datetime::now_iso, m)?)?;
    m.add_function(wrap_pyfunction!(datetime::now_timestamp, m)?)?;
    m.add_function(wrap_pyfunction!(datetime::parse_http_date, m)?)?;
    m.add_function(wrap_pyfunction!(datetime::format_http_date, m)?)?;
    // HMAC + SHA digests
    crypto::register(m)?;
    protocol::register(m)?;
    ids::register(m)?;
    mw::register(m)?;
    // Serialization (JSON, MessagePack, YAML, TOML, CSV, XML)
    serde_ext::register(m)?;
    // Compression (Gzip, Brotli, Zstd, LZ4)
    compress::register(m)?;
    // Text processing (Markdown, diff, Levenshtein, tokenizer)
    text_ext::register(m)?;
    // Validation (Luhn, card type, IBAN, HTML sanitization)
    validate_ext::register(m)?;
    // Encoding (Multipart, query string, cookie, JWT)
    encoding_ext::register(m)?;
    // Datetime (cron, timezone)
    datetime_ext::register(m)?;
    // Data structures (BloomFilter, HyperLogLog, PriorityQueue, SortedSet, RingBuffer)
    data_structures::register(m)?;
    // File/IO (image, zip, checksums)
    file_io::register(m)?;
    // WebSocket features
    ws_features::register(m)?;
    // Metrics (Counter, Gauge, Histogram, Registry)
    metrics::register(m)?;
    // Platform metrics (cross-language monitoring store)
    platform_metrics::register(m)?;
    // Feeds (Sitemap, SitemapIndex, RSS, Atom)
    feeds::register(m)?;
    // Path composition (PathBuilder + join_paths; language-agnostic primitive
    // for hierarchical controller path building across all SDKs)
    path::register(m)?;
    Ok(())
}
