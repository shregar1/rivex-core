use napi::bindgen_prelude::*;
use napi::threadsafe_function::{ErrorStrategy, ThreadSafeCallContext, ThreadsafeFunction};
use napi_derive::napi;
use std::collections::HashMap;
use std::sync::Arc;

use rivex_http::{
    BoxFuture, Bytes, HeaderName, HeaderValue, Request, Response, StatusCode,
};
use rivex_extras::routing::convert_path_pattern;
use rivex_server::{HandlerFn, HandlerResponse, Server, ServerConfig};

// ---------------------------------------------------------------------------
// JS-facing data structures
// ---------------------------------------------------------------------------

/// Request data passed to JS handlers as a plain object.
#[napi(object)]
pub struct JsRequestData {
    pub method: String,
    pub path: String,
    pub query_string: String,
    pub body: Buffer,
    pub headers: Vec<JsHeaderPair>,
    pub path_params: HashMap<String, String>,
    pub client_host: Option<String>,
    pub client_port: Option<u16>,
}

#[napi(object)]
pub struct JsHeaderPair {
    pub name: String,
    pub value: String,
}

/// Response data returned from JS handlers.
#[napi(object)]
pub struct JsResponseData {
    pub status: Option<u16>,
    pub body: Option<Buffer>,
    /// Fast-path: pass a JSON-serialisable value and let Rust serialise it
    /// with serde_json instead of paying for `JSON.stringify` in JS.
    pub body_json: Option<serde_json::Value>,
    pub headers: Option<Vec<JsHeaderPair>>,
}

// ---------------------------------------------------------------------------
// Internal route storage
// ---------------------------------------------------------------------------

/// A route registered before the server starts.
struct RouteEntry {
    method: String,
    path: String,
    handler: Arc<ThreadsafeFunction<JsRequestData, ErrorStrategy::Fatal>>,
    status_code: u16,
}

// ---------------------------------------------------------------------------
// RivexServer
// ---------------------------------------------------------------------------

#[napi]
pub struct RivexServer {
    routes: Vec<RouteEntry>,
}

impl Default for RivexServer {
    fn default() -> Self {
        Self::new()
    }
}

#[napi]
impl RivexServer {
    #[napi(constructor)]
    pub fn new() -> Self {
        Self { routes: Vec::new() }
    }

    /// Register a route handler.
    ///
    /// `handler` is a JS function (sync or async) that receives a
    /// `JsRequestData` object and returns a `JsResponseData` (or a
    /// `Promise<JsResponseData>`).
    #[napi]
    pub fn add_route(
        &mut self,
        method: String,
        path: String,
        #[napi(
            ts_arg_type = "(request: JsRequestData) => JsResponseData | Promise<JsResponseData>"
        )]
        handler: JsFunction,
        status_code: Option<u16>,
    ) -> Result<()> {
        let tsfn: ThreadsafeFunction<JsRequestData, ErrorStrategy::Fatal> = handler
            .create_threadsafe_function(0, |ctx: ThreadSafeCallContext<JsRequestData>| {
                Ok(vec![ctx.value])
            })?;

        self.routes.push(RouteEntry {
            method: method.to_uppercase(),
            path,
            handler: Arc::new(tsfn),
            status_code: status_code.unwrap_or(200),
        });
        Ok(())
    }

    /// Start the server.  Returns a `Promise<void>` that resolves when the
    /// server shuts down (e.g. on `SIGINT`).
    #[napi]
    pub async fn run(&self, host: Option<String>, port: Option<u16>) -> Result<()> {
        let host = host.unwrap_or_else(|| "127.0.0.1".to_string());
        let port = port.unwrap_or(8000);

        let mut server = Server::with_config(ServerConfig {
            host: host.clone(),
            port,
            max_requests: 1000,
            idle_timeout: 60,
        });

        for route in &self.routes {
            let matchit_path = convert_path_pattern(&route.path);
            let handler = make_napi_handler(Arc::clone(&route.handler), route.status_code);
            server
                .add_route(&route.method, &matchit_path, handler)
                .map_err(|e| Error::from_reason(format!("Failed to add route: {}", e)))?;
        }

        server
            .run()
            .await
            .map_err(|e| Error::from_reason(format!("Server error: {}", e)))
    }
}

// ---------------------------------------------------------------------------
// Handler bridge
// ---------------------------------------------------------------------------

/// Build a `HandlerFn` that forwards every request to the JS world via a
/// `ThreadsafeFunction`, awaits the (possibly async) JS result, and converts
/// it back into a `Response`.
fn make_napi_handler(
    tsfn: Arc<ThreadsafeFunction<JsRequestData, ErrorStrategy::Fatal>>,
    _status_code: u16,
) -> HandlerFn {
    Arc::new(
        move |request: Request| -> BoxFuture<'static, HandlerResponse> {
            let tsfn = Arc::clone(&tsfn);
            Box::pin(async move {
                let js_request = rivex_request_to_js(&request);

                // Call the JS handler.  `call_async` returns a Future that
                // resolves to the handler's return value.  If the handler
                // itself returns a Promise, NAPI-RS awaits it for us when we
                // specify `Promise<JsResponseData>` as the type parameter.
                match tsfn.call_async::<Promise<JsResponseData>>(js_request).await {
                    Ok(promise) => match promise.await {
                        Ok(response_data) => {
                            HandlerResponse::Full(js_response_to_rivex(response_data))
                        }
                        Err(e) => {
                            eprintln!("JS handler error: {}", e);
                            HandlerResponse::Full(Response::internal_error())
                        }
                    },
                    Err(e) => {
                        eprintln!("NAPI call error: {}", e);
                        HandlerResponse::Full(Response::internal_error())
                    }
                }
            })
        },
    )
}

// ---------------------------------------------------------------------------
// Conversion helpers
// ---------------------------------------------------------------------------

/// Map a Rust `Request` into the JS-compatible struct.
fn rivex_request_to_js(request: &Request) -> JsRequestData {
    JsRequestData {
        method: request.method.to_string(),
        path: request.path().to_string(),
        query_string: request.query_string().to_string(),
        body: Buffer::from(request.body.to_vec()),
        headers: request
            .headers
            .iter()
            .map(|(name, value)| JsHeaderPair {
                name: name.as_str().to_string(),
                value: value.to_str().unwrap_or("").to_string(),
            })
            .collect(),
        path_params: request.path_params.clone(),
        client_host: request.remote_addr.map(|a| a.ip().to_string()),
        client_port: request.remote_addr.map(|a| a.port()),
    }
}

/// Map a JS response object back to a `Response`.
fn js_response_to_rivex(data: JsResponseData) -> Response {
    let status_code = data.status.unwrap_or(200);
    let status = StatusCode::from_u16(status_code).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);

    // Fast path: if the JS side supplied `body_json` we serialise with
    // serde_json in Rust (avoids `JSON.stringify` on the JS side).
    let body: Bytes = if let Some(json_val) = data.body_json {
        Bytes::from(serde_json::to_vec(&json_val).unwrap_or_default())
    } else if let Some(buf) = data.body {
        Bytes::from(buf.to_vec())
    } else {
        Bytes::new()
    };

    let mut response = Response::new(status).with_body(body);

    if let Some(headers) = data.headers {
        for header in headers {
            if let (Ok(name), Ok(value)) = (
                HeaderName::from_bytes(header.name.as_bytes()),
                HeaderValue::from_str(&header.value),
            ) {
                response.headers.append(name, value);
            }
        }
    }

    response
}

// ---------------------------------------------------------------------------
// Standalone helpers
// ---------------------------------------------------------------------------

#[napi]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

// ---------------------------------------------------------------------------
// Cookie helpers
// ---------------------------------------------------------------------------

#[napi]
pub fn parse_cookies(header: String) -> HashMap<String, String> {
    rivex_http::parse_cookies(&header)
}

#[napi(object)]
pub struct CookieOptions {
    pub max_age: Option<i64>,
    pub expires: Option<i64>,
    pub path: Option<String>,
    pub domain: Option<String>,
    pub secure: Option<bool>,
    pub http_only: Option<bool>,
    pub same_site: Option<String>,
}

#[napi]
pub fn build_set_cookie(name: String, value: String, options: Option<CookieOptions>) -> String {
    let mut cookie = rivex_http::Cookie::new(&name, &value);
    if let Some(opts) = options {
        if let Some(ma) = opts.max_age {
            cookie = cookie.max_age(ma);
        }
        if let Some(exp) = opts.expires {
            cookie = cookie.expires(exp);
        }
        if let Some(ref p) = opts.path {
            cookie = cookie.path(p);
        }
        if let Some(ref d) = opts.domain {
            cookie = cookie.domain(d);
        }
        if opts.secure.unwrap_or(false) {
            cookie = cookie.secure();
        }
        if opts.http_only.unwrap_or(false) {
            cookie = cookie.http_only();
        }
        if let Some(ref ss) = opts.same_site {
            cookie = cookie.same_site(ss);
        }
    }
    cookie.build()
}

// ---------------------------------------------------------------------------
// Static file helpers
// ---------------------------------------------------------------------------

#[napi]
pub fn mime_from_path(path: String) -> String {
    rivex_http::mime_from_path(std::path::Path::new(&path)).to_string()
}

#[napi(object)]
pub struct StaticFileResult {
    pub body: Buffer,
    pub mime: String,
    pub size: i64,
}

#[napi]
pub fn read_static_file(path: String) -> Option<StaticFileResult> {
    rivex_http::read_file(std::path::Path::new(&path)).map(|(body, mime, size)| StaticFileResult {
        body: Buffer::from(body.to_vec()),
        mime: mime.to_string(),
        size: size as i64,
    })
}

#[napi]
pub fn resolve_static_path(directory: String, request_path: String) -> Option<String> {
    rivex_http::resolve_static_path(std::path::Path::new(&directory), &request_path)
        .map(|p| p.to_string_lossy().into_owned())
}

// ---------------------------------------------------------------------------
// Validation
// ---------------------------------------------------------------------------

#[napi(object)]
pub struct NumberValidationOptions {
    pub gt: Option<f64>,
    pub ge: Option<f64>,
    pub lt: Option<f64>,
    pub le: Option<f64>,
}

#[napi]
pub fn validate_number(
    value: f64,
    name: String,
    opts: Option<NumberValidationOptions>,
) -> Option<String> {
    let opts = opts.unwrap_or(NumberValidationOptions {
        gt: None,
        ge: None,
        lt: None,
        le: None,
    });
    if let Some(gt_val) = opts.gt {
        if value <= gt_val {
            return Some(format!("{}: must be > {}", name, gt_val));
        }
    }
    if let Some(ge_val) = opts.ge {
        if value < ge_val {
            return Some(format!("{}: must be >= {}", name, ge_val));
        }
    }
    if let Some(lt_val) = opts.lt {
        if value >= lt_val {
            return Some(format!("{}: must be < {}", name, lt_val));
        }
    }
    if let Some(le_val) = opts.le {
        if value > le_val {
            return Some(format!("{}: must be <= {}", name, le_val));
        }
    }
    None
}

#[napi(object)]
pub struct StringValidationOptions {
    pub min_length: Option<u32>,
    pub max_length: Option<u32>,
    pub pattern: Option<String>,
}

#[napi]
pub fn validate_string(
    value: String,
    name: String,
    opts: Option<StringValidationOptions>,
) -> Option<String> {
    let opts = opts.unwrap_or(StringValidationOptions {
        min_length: None,
        max_length: None,
        pattern: None,
    });
    if let Some(min) = opts.min_length {
        if value.len() < min as usize {
            return Some(format!("{}: min length is {}", name, min));
        }
    }
    if let Some(max) = opts.max_length {
        if value.len() > max as usize {
            return Some(format!("{}: max length is {}", name, max));
        }
    }
    if let Some(ref pat) = opts.pattern {
        if !value.contains(pat.as_str()) && pat.as_str() != value {
            return Some(format!("{}: does not match pattern {}", name, pat));
        }
    }
    None
}

// ---------------------------------------------------------------------------
// WebSocket
// ---------------------------------------------------------------------------

#[napi]
pub fn ws_encode_text(data: String) -> Buffer {
    Buffer::from(rivex_ws::encode_frame(&rivex_ws::Message::Text(data)))
}

#[napi]
pub fn ws_encode_binary(data: Buffer) -> Buffer {
    Buffer::from(rivex_ws::encode_frame(&rivex_ws::Message::Binary(
        data.to_vec(),
    )))
}

#[napi]
pub fn ws_encode_close(code: u16, reason: String) -> Buffer {
    Buffer::from(rivex_ws::encode_frame(&rivex_ws::Message::Close(Some(
        rivex_ws::CloseFrame { code, reason },
    ))))
}

#[napi(object)]
pub struct WsFrameResult {
    pub opcode: u8,
    pub payload: Buffer,
    pub consumed: i64,
}

#[napi]
pub fn ws_decode_frame(data: Buffer) -> Result<Option<WsFrameResult>> {
    match rivex_ws::decode_frame(&data) {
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
            Ok(Some(WsFrameResult {
                opcode,
                payload: Buffer::from(payload),
                consumed: consumed as i64,
            }))
        }
        Ok(None) => Ok(None),
        Err(e) => Err(Error::from_reason(e.to_string())),
    }
}

// ---------------------------------------------------------------------------
// HTML rendering
// ---------------------------------------------------------------------------

#[napi]
pub fn render_docs_html(
    title: String,
    openapi_url: String,
    logo_url: Option<String>,
    description: Option<String>,
    favicon_url: Option<String>,
) -> String {
    rivex_http::render_docs_html(
        &title,
        &openapi_url,
        logo_url.as_deref(),
        description.as_deref(),
        favicon_url.as_deref(),
    )
}

#[napi]
pub fn render_redoc_html(
    title: String,
    openapi_url: String,
    favicon_url: Option<String>,
) -> String {
    rivex_http::render_redoc_html(&title, &openapi_url, favicon_url.as_deref())
}

#[napi]
pub fn render_health_html(
    title: String,
    ver: String,
    docs_url: Option<String>,
    favicon_url: Option<String>,
) -> String {
    rivex_http::render_health_html(&title, &ver, docs_url.as_deref(), favicon_url.as_deref())
}

// ---------------------------------------------------------------------------
// Path / routing helpers
// ---------------------------------------------------------------------------

#[napi]
pub fn match_path(pattern: String, path: String) -> Option<HashMap<String, serde_json::Value>> {
    rivex_extras::routing::match_path(&pattern, &path).map(|m| {
        m.into_iter()
            .map(|(k, v)| {
                let val = match v {
                    rivex_extras::routing::MatchValue::Int(i) => serde_json::Value::from(i),
                    rivex_extras::routing::MatchValue::Float(f) => serde_json::json!(f),
                    rivex_extras::routing::MatchValue::Str(s) => serde_json::Value::from(s),
                };
                (k, val)
            })
            .collect()
    })
}

#[napi(object)]
pub struct TypeConstraintInfo {
    pub kind: String,
    pub pattern: Option<String>,
}

#[napi]
pub fn extract_type_constraints(path: String) -> HashMap<String, TypeConstraintInfo> {
    rivex_extras::routing::extract_type_constraints(&path)
        .into_iter()
        .map(|(name, tc)| {
            let (kind, pattern) = match &tc {
                rivex_extras::routing::TypeConstraint::Int => ("int", None),
                rivex_extras::routing::TypeConstraint::Float => ("float", None),
                rivex_extras::routing::TypeConstraint::Uuid => ("uuid", None),
                rivex_extras::routing::TypeConstraint::Str => ("str", None),
                rivex_extras::routing::TypeConstraint::Path => ("path", None),
                rivex_extras::routing::TypeConstraint::Re(p) => ("re", Some(p.clone())),
            };
            (
                name,
                TypeConstraintInfo {
                    kind: kind.to_string(),
                    pattern,
                },
            )
        })
        .collect()
}

#[napi]
pub fn validate_path_params(
    params: HashMap<String, String>,
    constraints: HashMap<String, TypeConstraintInfo>,
) -> bool {
    let tc_map: HashMap<String, rivex_extras::routing::TypeConstraint> = constraints
        .into_iter()
        .map(|(name, info)| {
            let tc = match info.kind.as_str() {
                "int" => rivex_extras::routing::TypeConstraint::Int,
                "float" => rivex_extras::routing::TypeConstraint::Float,
                "uuid" => rivex_extras::routing::TypeConstraint::Uuid,
                "path" => rivex_extras::routing::TypeConstraint::Path,
                "re" => rivex_extras::routing::TypeConstraint::Re(info.pattern.unwrap_or_default()),
                _ => rivex_extras::routing::TypeConstraint::Str,
            };
            (name, tc)
        })
        .collect();
    rivex_extras::routing::validate_path_params(&params, &tc_map)
}

// ---------------------------------------------------------------------------
// Crypto
// ---------------------------------------------------------------------------

#[napi]
pub fn jwt_encode(payload_json: String, secret: String, expires_in: Option<i64>) -> Result<String> {
    rivex_utility::jwt::JwtUtil::encode(&payload_json, &secret, expires_in.map(|v| v as u64))
        .map_err(|e| Error::from_reason(e.to_string()))
}

#[napi]
pub fn jwt_decode(token: String, secret: String, verify: Option<bool>) -> Result<String> {
    rivex_utility::jwt::JwtUtil::decode(&token, &secret, verify.unwrap_or(true)).map_err(|e| match e {
        rivex_utility::jwt::JWTError::ExpiredToken => Error::from_reason("expired"),
        _ => Error::from_reason(e.to_string()),
    })
}

#[napi]
pub fn session_sign(data: Buffer, secret: Buffer) -> String {
    rivex_utility::session::SessionUtil::sign(&data, &secret)
}

#[napi]
pub fn session_verify(token: String, secret: Buffer) -> Option<Buffer> {
    rivex_utility::session::SessionUtil::verify(&token, &secret).map(Buffer::from)
}

#[napi]
pub fn csrf_generate_token(secret: Buffer) -> String {
    rivex_utility::session::SessionUtil::csrf_token(&secret)
}

#[napi]
pub fn hmac_compare(a: String, b: String) -> bool {
    rivex_utility::crypto::CryptoUtil::constant_time_str_eq(&a, &b)
}

#[napi]
pub fn md5_hex(data: Buffer) -> String {
    rivex_utility::crypto::CryptoUtil::md5_hex(&data)
}

// ---------------------------------------------------------------------------
// Content negotiation
// ---------------------------------------------------------------------------

#[napi(object)]
pub struct AcceptEntry {
    pub media: String,
    pub quality: f64,
}

#[napi]
pub fn parse_accept(header: String) -> Vec<AcceptEntry> {
    rivex_utility::Negotiate::parse_accept(&header)
        .into_iter()
        .map(|(media, q)| AcceptEntry {
            media,
            quality: q as f64,
        })
        .collect()
}

#[napi]
pub fn best_match(header: String, available: Vec<String>) -> Option<String> {
    let refs: Vec<&str> = available.iter().map(|s| s.as_str()).collect();
    rivex_utility::Negotiate::best_match(&header, &refs)
}

// ---------------------------------------------------------------------------
// Query / header parsing
// ---------------------------------------------------------------------------

#[napi]
pub fn parse_query_string(qs: String) -> HashMap<String, serde_json::Value> {
    rivex_http::parse::parse_query_string(&qs)
        .into_iter()
        .map(|(k, v)| {
            let val = if v.len() == 1 {
                serde_json::Value::from(v.into_iter().next().unwrap())
            } else {
                serde_json::Value::from(v)
            };
            (k, val)
        })
        .collect()
}

#[napi]
pub fn parse_bearer_token(authorization: String) -> Option<String> {
    rivex_http::parse::parse_bearer_token(&authorization)
}

#[napi(object)]
pub struct BasicAuthCredentials {
    pub username: String,
    pub password: String,
}

#[napi]
pub fn parse_basic_auth(authorization: String) -> Option<BasicAuthCredentials> {
    rivex_http::parse::parse_basic_auth(&authorization).map(|c| BasicAuthCredentials {
        username: c.username,
        password: c.password,
    })
}

#[napi]
pub fn extract_client_ip(headers: Vec<JsHeaderPair>, remote_addr: Option<String>) -> String {
    let h: Vec<(String, String)> = headers.into_iter().map(|p| (p.name, p.value)).collect();
    rivex_http::parse::extract_client_ip(&h, remote_addr.as_deref())
}

#[napi]
pub fn format_sse_event(
    data: String,
    event: Option<String>,
    id: Option<String>,
    retry: Option<u32>,
) -> String {
    rivex_http::parse::format_sse_event(&data, event.as_deref(), id.as_deref(), retry)
}

// ---------------------------------------------------------------------------
// Platform metrics (cross-language monitoring)
// ---------------------------------------------------------------------------

use rivex_utility::metric as pm;

#[napi(object)]
pub struct JsRouteMetrics {
    pub method: String,
    pub path: String,
    pub requests: f64,
    pub errors_4xx: f64,
    pub errors_5xx: f64,
    pub latency_p50_ms: f64,
    pub latency_p95_ms: f64,
    pub latency_p99_ms: f64,
}

#[napi(object)]
pub struct JsPlatformInfo {
    pub uptime_seconds: f64,
    pub http_routes: f64,
    pub ws_active_connections: f64,
    pub webrtc_peers: f64,
    pub grpc_calls: f64,
}

#[napi]
pub fn platform_info() -> JsPlatformInfo {
    let m = pm::global();
    let grpc_total: u64 = m
        .grpc
        .methods
        .lock()
        .unwrap()
        .iter()
        .map(|h| h.calls.load(std::sync::atomic::Ordering::Relaxed))
        .sum();
    JsPlatformInfo {
        uptime_seconds: m.uptime_secs(),
        http_routes: m.http.lock().unwrap().len() as f64,
        ws_active_connections: m.websocket.active_connections.load(std::sync::atomic::Ordering::Relaxed) as f64,
        webrtc_peers: m.webrtc.total_peers.load(std::sync::atomic::Ordering::Relaxed) as f64,
        grpc_calls: grpc_total as f64,
    }
}

#[napi]
pub fn platform_http_routes() -> Vec<JsRouteMetrics> {
    pm::global()
        .http_routes_snapshot()
        .into_iter()
        .map(|r| JsRouteMetrics {
            method: r.method,
            path: r.path,
            requests: r.requests as f64,
            errors_4xx: r.errors_4xx as f64,
            errors_5xx: r.errors_5xx as f64,
            latency_p50_ms: r.latency_p50_ms,
            latency_p95_ms: r.latency_p95_ms,
            latency_p99_ms: r.latency_p99_ms,
        })
        .collect()
}

#[napi]
pub fn platform_http_observe(method: String, path: String, status: f64, latency_ms: f64) {
    let pm = pm::global();
    let route = pm.http_route(&method, &path);
    route.observe(status as u16, latency_ms);
}

#[napi]
pub fn platform_ws_connect() {
    pm::global().websocket.connect();
}

#[napi]
pub fn platform_ws_disconnect() {
    pm::global().websocket.disconnect();
}

#[napi]
pub fn platform_ws_message(direction: String, size: f64) {
    if direction == "in" {
        pm::global().websocket.message_in(size as u64);
    } else {
        pm::global().websocket.message_out(size as u64);
    }
}

#[napi]
pub fn platform_grpc_observe(service: String, method: String, latency_ms: f64, is_error: bool) {
    pm::global().grpc.observe(&service, &method, latency_ms, is_error);
}

#[napi(object)]
pub struct JsGRPCMethodMetrics {
    pub service: String,
    pub method: String,
    pub calls: f64,
    pub errors: f64,
    pub latency_p50_ms: f64,
    pub latency_p95_ms: f64,
}

#[napi(object)]
pub struct JsGRPCMetrics {
    pub total_calls: f64,
    pub total_errors: f64,
    pub uptime_seconds: f64,
    pub methods: Vec<JsGRPCMethodMetrics>,
}

#[napi]
pub fn platform_grpc_metrics() -> JsGRPCMetrics {
    let s = pm::global().grpc.snapshot();
    JsGRPCMetrics {
        total_calls: s.total_calls as f64,
        total_errors: s.total_errors as f64,
        uptime_seconds: s.uptime_seconds,
        methods: s.methods.into_iter().map(|m| JsGRPCMethodMetrics {
            service: m.service,
            method: m.method,
            calls: m.calls as f64,
            errors: m.errors as f64,
            latency_p50_ms: m.latency_p50_ms,
            latency_p95_ms: m.latency_p95_ms,
        }).collect(),
    }
}

#[napi(object)]
pub struct JsWsMetrics {
    pub active_connections: f64,
    pub total_connections: f64,
    pub messages_in: f64,
    pub messages_out: f64,
    pub bytes_in: f64,
    pub bytes_out: f64,
    pub errors: f64,
}

#[napi]
pub fn platform_ws_metrics() -> JsWsMetrics {
    let s = pm::global().websocket.snapshot();
    JsWsMetrics {
        active_connections: s.active_connections as f64,
        total_connections: s.total_connections as f64,
        messages_in: s.messages_in as f64,
        messages_out: s.messages_out as f64,
        bytes_in: s.bytes_in as f64,
        bytes_out: s.bytes_out as f64,
        errors: s.errors as f64,
    }
}

#[napi]
pub fn platform_adapter_register(name: String, protocol: String, detail: String) {
    pm::global().adapters.register(&name, &protocol, &detail);
}

#[napi]
pub fn platform_adapter_set_healthy(name: String, healthy: bool) {
    pm::global().adapters.set_healthy(&name, healthy);
}

#[napi(object)]
pub struct JsAdapterInfo {
    pub name: String,
    pub protocol: String,
    pub healthy: bool,
    pub detail: String,
    pub started_at: f64,
}

#[napi(object)]
pub struct JsWebrtcMetrics {
    pub total_peers: f64,
    pub rooms: Vec<String>,
    pub total_packets_lost: f64,
}

#[napi]
pub fn platform_metrics_reset() {
    pm::reset();
}

#[napi]
pub fn platform_webrtc_metrics() -> JsWebrtcMetrics {
    let s = pm::global().webrtc.snapshot();
    JsWebrtcMetrics {
        total_peers: s.total_peers as f64,
        rooms: s.rooms,
        total_packets_lost: s.total_packets_lost as f64,
    }
}

#[napi]
pub fn platform_health() -> std::collections::HashMap<String, bool> {
    let mut map = std::collections::HashMap::new();
    let pm = pm::global();
    let adapters = pm.adapters.list();
    let mut healthy = true;
    for a in &adapters {
        map.insert(format!("{}:{}", a.protocol, a.name), a.healthy);
        if !a.healthy {
            healthy = false;
        }
    }
    map.insert("overall".into(), healthy);
    map
}

#[napi]
pub fn platform_http_status_breakdown() -> std::collections::HashMap<String, f64> {
    let snapshot = pm::global().http_routes_snapshot();
    let mut map = std::collections::HashMap::new();
    let mut ok: u64 = 0;
    let mut e4: u64 = 0;
    let mut e5: u64 = 0;
    for r in &snapshot {
        e4 += r.errors_4xx;
        e5 += r.errors_5xx;
        ok += r.requests.saturating_sub(r.errors_4xx + r.errors_5xx);
    }
    map.insert("2xx".into(), ok as f64);
    map.insert("4xx".into(), e4 as f64);
    map.insert("5xx".into(), e5 as f64);
    map
}

#[napi]
pub fn platform_adapter_count() -> i32 {
    pm::global().adapters.count() as i32
}

#[napi]
pub fn platform_adapter_list() -> Vec<JsAdapterInfo> {
    pm::global()
        .adapters
        .list()
        .into_iter()
        .map(|a| JsAdapterInfo {
            name: a.name,
            protocol: a.protocol,
            healthy: a.healthy,
            detail: a.detail,
            started_at: a.started_at,
        })
        .collect()
}
