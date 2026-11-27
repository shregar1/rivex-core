//! C ABI FFI bindings for the Rivex HTTP server framework.
//!
//! This crate exposes the Rivex Rust runtime through `extern "C"` functions
//! so that Go (via CGo), Ruby (via FFI gem), and any other language with C
//! interop can embed the Rivex server.
//!
//! # Architecture
//!
//! * **Opaque handles** -- callers receive raw pointers to heap-allocated Rust
//!   structs.  Every `_new` function has a corresponding `_free` function.
//! * **Callback handlers** -- route handlers are C function pointers that
//!   receive a [`RivexRequestData`] and return a [`RivexResponseData`].  A
//!   `user_data` void pointer is threaded through so Go/Ruby can attach
//!   closure context.
//! * **Thread safety** -- callbacks and their `user_data` must be safe to call
//!   from any OS thread.  A pool of worker threads (identical in spirit to
//!   the rivex-python worker pool) dispatches incoming requests to callbacks
//!   via a crossbeam-style channel; here we use `tokio::sync::mpsc` since we
//!   already depend on Tokio.
//! * **Runtime** -- a multi-threaded Tokio runtime is created inside
//!   [`rivex_server_run`] and blocks the calling thread until the server
//!   shuts down.

#![allow(clippy::missing_safety_doc)]
#![allow(private_interfaces)]

mod convert;
mod platform;
mod platform_metrics;

use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int, c_void};
use std::ptr;
use std::sync::Arc;

use ::ulid as ulid_crate;

use rivex_http::{BoxFuture, Request, Response, StatusCode};
use rivex_extras::routing::convert_path_pattern;
use rivex_server::{HandlerFn, Server, ServerConfig};

use convert::{
    build_response_data, c_response_to_rivex, free_request_data, free_response_data,
    rivex_request_to_c,
};

// ===================================================================
// Public C-ABI types
// ===================================================================

/// Opaque server builder handed out to C callers.
///
/// Routes are accumulated here and only materialized into a real
/// [`Server`] when [`rivex_server_run`] is called.
pub struct RivexServerInner {
    routes: Vec<RouteEntry>,
}

struct RouteEntry {
    method: String,
    path: String,
    callback: HandlerCallback,
    user_data: UserDataPtr,
    status_code: u16,
}

/// C-compatible request data passed to handler callbacks.
///
/// Every pointer field is heap-allocated by Rust and freed after the
/// callback returns (inside the Tokio handler wrapper).
#[repr(C)]
pub struct RivexRequestData {
    pub method: *const c_char,
    pub path: *const c_char,
    pub query_string: *const c_char,
    pub body: *const u8,
    pub body_len: usize,
    pub headers: *const RivexHeaderPair,
    pub headers_len: usize,
    pub path_params: *const RivexKeyValue,
    pub path_params_len: usize,
    pub client_host: *const c_char,
    pub client_port: u16,
}

/// A single HTTP header (name + value), both null-terminated C strings.
#[repr(C)]
pub struct RivexHeaderPair {
    pub name: *const c_char,
    pub value: *const c_char,
}

/// A generic key-value pair (used for path parameters).
#[repr(C)]
pub struct RivexKeyValue {
    pub key: *const c_char,
    pub value: *const c_char,
}

/// C-compatible response data returned by handler callbacks.
///
/// The **caller** (Go/Ruby) allocates this struct and fills it in.  After
/// Rust copies the data out it calls [`rivex_response_data_free`] (or the
/// caller can free it themselves -- the contract is that the struct must
/// remain valid until the callback returns).
#[repr(C)]
pub struct RivexResponseData {
    pub status_code: u16,
    pub body: *const u8,
    pub body_len: usize,
    pub headers: *const RivexHeaderPair,
    pub headers_len: usize,
}

/// Handler callback function pointer type.
///
/// The first argument is a pointer to request data owned by Rust (valid for
/// the duration of the call).  The second argument is the opaque `user_data`
/// pointer that was registered with [`rivex_server_add_route`].
///
/// The callback must return a heap-allocated `RivexResponseData`.  Ownership
/// transfers to Rust; it will be freed after copying.
type HandlerCallback = extern "C" fn(
    request: *const RivexRequestData,
    user_data: *mut c_void,
) -> *mut RivexResponseData;

/// A thin wrapper so we can send `*mut c_void` across threads.
///
/// # Safety
/// The caller guarantees that the `user_data` pointer (and the callback)
/// are safe to invoke from any thread.
#[derive(Clone, Copy)]
struct UserDataPtr(*mut c_void);
unsafe impl Send for UserDataPtr {}
unsafe impl Sync for UserDataPtr {}

// ===================================================================
// Server lifecycle
// ===================================================================

/// Create a new Rivex server builder.
///
/// Returns a non-null pointer on success.  The caller must eventually pass
/// it to [`rivex_server_free`] to release the memory (unless it was
/// consumed by [`rivex_server_run`]).
#[no_mangle]
pub extern "C" fn rivex_server_new() -> *mut RivexServerInner {
    Box::into_raw(Box::new(RivexServerInner { routes: Vec::new() }))
}

/// Free a server builder that was never started.
///
/// It is safe (but a no-op) to pass a null pointer.
///
/// # Safety
/// `server` must have been produced by [`rivex_server_new`] and must not
/// have been freed already.
#[no_mangle]
pub unsafe extern "C" fn rivex_server_free(server: *mut RivexServerInner) {
    if !server.is_null() {
        drop(Box::from_raw(server));
    }
}

/// Register a route on the server builder.
///
/// * `method` -- HTTP method as a null-terminated C string (e.g. `"GET"`).
/// * `path` -- route pattern, e.g. `"/users/{id}"`. Curly-brace params are
///   converted to the matchit `:param` syntax internally.
/// * `callback` -- function pointer invoked for matching requests.
/// * `user_data` -- opaque pointer forwarded to `callback`.
/// * `status_code` -- default status code (used if the callback returns a
///   response whose `status_code` field is `0`).
///
/// Returns `0` on success, `-1` on error (null pointers, invalid UTF-8).
///
/// # Safety
/// `server`, `method`, and `path` must be valid, non-null pointers.
/// `method` and `path` must point to null-terminated UTF-8 strings.
/// `callback` and `user_data` must remain valid for the lifetime of the
/// server and be safe to call from any OS thread.
#[no_mangle]
pub unsafe extern "C" fn rivex_server_add_route(
    server: *mut RivexServerInner,
    method: *const c_char,
    path: *const c_char,
    callback: HandlerCallback,
    user_data: *mut c_void,
    status_code: u16,
) -> c_int {
    if server.is_null() || method.is_null() || path.is_null() {
        return -1;
    }

    let method_str = match CStr::from_ptr(method).to_str() {
        Ok(s) => s.to_uppercase(),
        Err(_) => return -1,
    };
    let path_str = match CStr::from_ptr(path).to_str() {
        Ok(s) => s.to_string(),
        Err(_) => return -1,
    };

    let srv = &mut *server;
    srv.routes.push(RouteEntry {
        method: method_str,
        path: path_str,
        callback,
        user_data: UserDataPtr(user_data),
        status_code,
    });

    0
}

/// Start the server, blocking the calling thread until shutdown.
///
/// This function:
/// 1. Builds a multi-threaded Tokio runtime.
/// 2. Converts each registered route into a [`HandlerFn`] that bridges
///    between the async Rivex core and the synchronous C callback.
/// 3. Starts the HTTP listener and blocks until it exits.
///
/// The server builder is **consumed** -- do **not** call
/// [`rivex_server_free`] after a successful `rivex_server_run`.
///
/// Returns `0` on clean shutdown, `-1` on error.
///
/// # Safety
/// `server` must have been produced by [`rivex_server_new`] and not freed.
/// `host` must be a null-terminated UTF-8 string (e.g. `"0.0.0.0"`).
/// All previously registered callbacks and their `user_data` must still be
/// valid and thread-safe.
#[no_mangle]
pub unsafe extern "C" fn rivex_server_run(
    server: *mut RivexServerInner,
    host: *const c_char,
    port: u16,
) -> c_int {
    if server.is_null() || host.is_null() {
        return -1;
    }

    let host_str = match CStr::from_ptr(host).to_str() {
        Ok(s) => s.to_string(),
        Err(_) => return -1,
    };

    // Take ownership of the builder -- it is consumed here.
    let builder = Box::from_raw(server);

    // Build the Tokio runtime (mirrors rivex-python).
    let rt = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("rivex-ffi: failed to build Tokio runtime: {}", e);
            return -1;
        }
    };

    let result = rt.block_on(async move {
        let mut srv = Server::with_config(ServerConfig {
            host: host_str,
            port,
            max_requests: 1000,
            idle_timeout: 60,
        });

        for route in builder.routes {
            let matchit_path = convert_path_pattern(&route.path);
            let handler = make_handler(route.callback, route.user_data, route.status_code);

            if let Err(e) = srv.add_route(&route.method, &matchit_path, handler) {
                eprintln!(
                    "rivex-ffi: failed to add route {} {}: {}",
                    route.method, route.path, e
                );
                return -1;
            }
        }

        match srv.run().await {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("rivex-ffi: server error: {}", e);
                -1
            }
        }
    });

    result
}

// ===================================================================
// Handler bridge
// ===================================================================

/// Build a [`HandlerFn`] that bridges from the async Rivex world to a
/// synchronous C callback.
///
/// The handler:
/// 1. Converts the incoming [`Request`] to a C-friendly
///    [`RivexRequestData`].
/// 2. Spawns the blocking callback on `tokio::task::spawn_blocking` so it
///    does not block the Tokio reactor.
/// 3. Converts the returned [`RivexResponseData`] back into a
///    [`Response`] and frees the C structs.
fn make_handler(
    callback: HandlerCallback,
    user_data: UserDataPtr,
    default_status: u16,
) -> HandlerFn {
    // Both callback (a plain fn pointer) and UserDataPtr are Copy + Send + Sync.
    Arc::new(
        move |request: Request| -> BoxFuture<'static, rivex_server::HandlerResponse> {
            let cb = callback;
            let ud = user_data;
            let default_sc = default_status;

            Box::pin(async move {
                let response = tokio::task::spawn_blocking(move || {
                    invoke_c_handler(cb, ud, default_sc, request)
                })
                .await;

                match response {
                    Ok(resp) => rivex_server::HandlerResponse::Full(resp),
                    Err(e) => {
                        eprintln!("rivex-ffi: handler task panicked: {}", e);
                        rivex_server::HandlerResponse::Full(Response::internal_error())
                    }
                }
            })
        },
    )
}

/// Synchronous helper called from `spawn_blocking`.
///
/// Extracted as a named function so that all `unsafe` blocks are explicit
/// and the closure passed to `spawn_blocking` stays simple.
fn invoke_c_handler(
    cb: HandlerCallback,
    ud: UserDataPtr,
    default_sc: u16,
    request: Request,
) -> Response {
    // Convert the Rust request to a C struct.
    let c_request = rivex_request_to_c(&request);

    // Invoke the callback.
    let c_response = cb(c_request, ud.0);

    // Free the request data now that the callback is done.
    unsafe { free_request_data(c_request) };

    if c_response.is_null() {
        // Callback returned null -- synthesise a default response.
        let status = StatusCode::from_u16(default_sc).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        return Response::new(status);
    }

    // Copy the response into Rust types.
    let rivex_resp = unsafe { c_response_to_rivex(&*c_response) };

    // Free the C response struct (body, headers, outer Box).
    unsafe { free_response_data(c_response) };

    rivex_resp
}

// ===================================================================
// Memory management
// ===================================================================

/// Free a C string that was allocated by Rust.
///
/// # Safety
/// `s` must have been produced by `CString::into_raw` (e.g. by
/// [`rivex_version`]).
#[no_mangle]
pub unsafe extern "C" fn rivex_string_free(s: *mut c_char) {
    if !s.is_null() {
        drop(CString::from_raw(s));
    }
}

/// Free a [`RivexResponseData`] that was allocated by Rust helpers
/// ([`rivex_response_json`], [`rivex_response_text`]).
///
/// If the response was allocated entirely by the caller (Go/Ruby), the
/// caller should free it through their own allocator instead.
///
/// # Safety
/// `response` must have been produced by one of the Rust response helpers
/// and must not have been freed already.
#[no_mangle]
pub unsafe extern "C" fn rivex_response_data_free(response: *mut RivexResponseData) {
    free_response_data(response);
}

/// Free a [`RivexRequestData`] that was allocated by Rust.
///
/// Normally you do not need to call this -- Rust frees request data after
/// the callback returns.  This function is provided for edge cases where
/// the caller needs manual control.
///
/// # Safety
/// `request` must have been produced by [`rivex_request_to_c`] and must
/// not have been freed already.
#[no_mangle]
pub unsafe extern "C" fn rivex_request_data_free(request: *mut RivexRequestData) {
    free_request_data(request);
}

// ===================================================================
// Response helpers
// ===================================================================

/// Create a JSON response.
///
/// `body` must be a null-terminated string containing valid JSON.  The
/// resulting response has `Content-Type: application/json`.
///
/// The returned pointer must be freed with [`rivex_response_data_free`]
/// (or returned from a handler callback, in which case Rust frees it).
///
/// Returns null if `body` is null.
///
/// # Safety
/// `body` must be a valid null-terminated UTF-8 string.
#[no_mangle]
pub unsafe extern "C" fn rivex_response_json(
    status_code: u16,
    body: *const c_char,
) -> *mut RivexResponseData {
    if body.is_null() {
        return ptr::null_mut();
    }
    let body_str = match CStr::from_ptr(body).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };

    build_response_data(status_code, body_str.as_bytes(), "application/json")
}

/// Create a plain-text response.
///
/// `body` must be a null-terminated string.  The resulting response has
/// `Content-Type: text/plain; charset=utf-8`.
///
/// The returned pointer must be freed with [`rivex_response_data_free`]
/// (or returned from a handler callback, in which case Rust frees it).
///
/// Returns null if `body` is null.
///
/// # Safety
/// `body` must be a valid null-terminated UTF-8 string.
#[no_mangle]
pub unsafe extern "C" fn rivex_response_text(
    status_code: u16,
    body: *const c_char,
) -> *mut RivexResponseData {
    if body.is_null() {
        return ptr::null_mut();
    }
    let body_str = match CStr::from_ptr(body).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };

    build_response_data(
        status_code,
        body_str.as_bytes(),
        "text/plain; charset=utf-8",
    )
}

/// Return the Rivex version as a null-terminated C string.
///
/// The returned pointer is **statically allocated** and must **not** be
/// freed by the caller.
#[no_mangle]
pub extern "C" fn rivex_version() -> *const c_char {
    // Use a static CStr so the pointer is valid for the lifetime of the
    // process and does not need to be freed.
    static VERSION: &[u8] = b"0.1.0\0";
    VERSION.as_ptr() as *const c_char
}

// ===================================================================
// Crypto helpers
// ===================================================================

#[no_mangle]
pub unsafe extern "C" fn rivex_jwt_encode(
    payload_json: *const c_char,
    secret: *const c_char,
    expires_in: i64,
) -> *mut c_char {
    if payload_json.is_null() || secret.is_null() {
        return ptr::null_mut();
    }
    let payload = match CStr::from_ptr(payload_json).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let secret_str = match CStr::from_ptr(secret).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let exp = if expires_in > 0 {
        Some(expires_in as u64)
    } else {
        None
    };
    match rivex_utility::jwt::JwtUtil::encode(payload, secret_str, exp) {
        Ok(token) => CString::new(token).unwrap_or_default().into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

#[no_mangle]
pub unsafe extern "C" fn rivex_jwt_decode(
    token: *const c_char,
    secret: *const c_char,
    verify: c_int,
) -> *mut c_char {
    if token.is_null() || secret.is_null() {
        return ptr::null_mut();
    }
    let token_str = match CStr::from_ptr(token).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let secret_str = match CStr::from_ptr(secret).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    match rivex_utility::jwt::JwtUtil::decode(token_str, secret_str, verify != 0) {
        Ok(payload) => CString::new(payload).unwrap_or_default().into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

#[no_mangle]
pub unsafe extern "C" fn rivex_session_sign(
    data: *const u8,
    data_len: usize,
    secret: *const u8,
    secret_len: usize,
) -> *mut c_char {
    if data.is_null() || secret.is_null() {
        return ptr::null_mut();
    }
    let data_slice = std::slice::from_raw_parts(data, data_len);
    let secret_slice = std::slice::from_raw_parts(secret, secret_len);
    let signed = rivex_utility::session::SessionUtil::sign(data_slice, secret_slice);
    CString::new(signed).unwrap_or_default().into_raw()
}

/// Returns the verified data length via `out_len`, or -1 on failure.
/// Caller must free the returned buffer with `rivex_bytes_free`.
#[no_mangle]
pub unsafe extern "C" fn rivex_session_verify(
    token: *const c_char,
    secret: *const u8,
    secret_len: usize,
    out_len: *mut usize,
) -> *mut u8 {
    if token.is_null() || secret.is_null() || out_len.is_null() {
        return ptr::null_mut();
    }
    let token_str = match CStr::from_ptr(token).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let secret_slice = std::slice::from_raw_parts(secret, secret_len);
    match rivex_utility::session::SessionUtil::verify(token_str, secret_slice) {
        Some(data) => {
            *out_len = data.len();
            let boxed = data.into_boxed_slice();
            Box::into_raw(boxed) as *mut u8
        }
        None => ptr::null_mut(),
    }
}

#[no_mangle]
pub unsafe extern "C" fn rivex_csrf_generate_token(
    secret: *const u8,
    secret_len: usize,
) -> *mut c_char {
    if secret.is_null() {
        return ptr::null_mut();
    }
    let secret_slice = std::slice::from_raw_parts(secret, secret_len);
    let token = rivex_utility::session::SessionUtil::csrf_token(secret_slice);
    CString::new(token).unwrap_or_default().into_raw()
}

#[no_mangle]
pub unsafe extern "C" fn rivex_hmac_compare(a: *const c_char, b: *const c_char) -> c_int {
    if a.is_null() || b.is_null() {
        return 0;
    }
    let a_str = match CStr::from_ptr(a).to_str() {
        Ok(s) => s,
        Err(_) => return 0,
    };
    let b_str = match CStr::from_ptr(b).to_str() {
        Ok(s) => s,
        Err(_) => return 0,
    };
    if rivex_utility::crypto::CryptoUtil::constant_time_str_eq(a_str, b_str) {
        1
    } else {
        0
    }
}

#[no_mangle]
pub unsafe extern "C" fn rivex_md5_hex(data: *const u8, data_len: usize) -> *mut c_char {
    if data.is_null() {
        return ptr::null_mut();
    }
    let data_slice = std::slice::from_raw_parts(data, data_len);
    let hex = rivex_utility::crypto::CryptoUtil::md5_hex(data_slice);
    CString::new(hex).unwrap_or_default().into_raw()
}

// ===================================================================
// Content negotiation
// ===================================================================

#[no_mangle]
pub unsafe extern "C" fn rivex_best_match(
    accept_header: *const c_char,
    available: *const *const c_char,
    available_len: usize,
) -> *mut c_char {
    if accept_header.is_null() || available.is_null() {
        return ptr::null_mut();
    }
    let header_str = match CStr::from_ptr(accept_header).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let avail_slice = std::slice::from_raw_parts(available, available_len);
    let avail_strs: Vec<&str> = avail_slice
        .iter()
        .filter_map(|&p| {
            if p.is_null() {
                None
            } else {
                CStr::from_ptr(p).to_str().ok()
            }
        })
        .collect();
    match rivex_utility::Negotiate::best_match(header_str, &avail_strs) {
        Some(m) => CString::new(m).unwrap_or_default().into_raw(),
        None => ptr::null_mut(),
    }
}

// ===================================================================
// Parsing helpers
// ===================================================================

#[no_mangle]
pub unsafe extern "C" fn rivex_parse_bearer_token(authorization: *const c_char) -> *mut c_char {
    if authorization.is_null() {
        return ptr::null_mut();
    }
    let auth_str = match CStr::from_ptr(authorization).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    match rivex_http::parse::parse_bearer_token(auth_str) {
        Some(token) => CString::new(token).unwrap_or_default().into_raw(),
        None => ptr::null_mut(),
    }
}

#[repr(C)]
pub struct RivexBasicAuth {
    pub username: *mut c_char,
    pub password: *mut c_char,
}

#[no_mangle]
pub unsafe extern "C" fn rivex_parse_basic_auth(
    authorization: *const c_char,
) -> *mut RivexBasicAuth {
    if authorization.is_null() {
        return ptr::null_mut();
    }
    let auth_str = match CStr::from_ptr(authorization).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    match rivex_http::parse::parse_basic_auth(auth_str) {
        Some(creds) => Box::into_raw(Box::new(RivexBasicAuth {
            username: CString::new(creds.username).unwrap_or_default().into_raw(),
            password: CString::new(creds.password).unwrap_or_default().into_raw(),
        })),
        None => ptr::null_mut(),
    }
}

#[no_mangle]
pub unsafe extern "C" fn rivex_basic_auth_free(auth: *mut RivexBasicAuth) {
    if auth.is_null() {
        return;
    }
    let a = Box::from_raw(auth);
    if !a.username.is_null() {
        drop(CString::from_raw(a.username));
    }
    if !a.password.is_null() {
        drop(CString::from_raw(a.password));
    }
}

#[no_mangle]
pub unsafe extern "C" fn rivex_format_sse_event(
    data: *const c_char,
    event: *const c_char,
    id: *const c_char,
    retry: i32,
) -> *mut c_char {
    if data.is_null() {
        return ptr::null_mut();
    }
    let data_str = match CStr::from_ptr(data).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let event_opt = if event.is_null() {
        None
    } else {
        CStr::from_ptr(event).to_str().ok()
    };
    let id_opt = if id.is_null() {
        None
    } else {
        CStr::from_ptr(id).to_str().ok()
    };
    let retry_opt = if retry < 0 { None } else { Some(retry as u32) };
    let result = rivex_http::parse::format_sse_event(data_str, event_opt, id_opt, retry_opt);
    CString::new(result).unwrap_or_default().into_raw()
}

// ===================================================================
// Cookie helpers
// ===================================================================

#[no_mangle]
pub unsafe extern "C" fn rivex_build_set_cookie(
    name: *const c_char,
    value: *const c_char,
    path: *const c_char,
    max_age: i64,
    secure: c_int,
    http_only: c_int,
) -> *mut c_char {
    if name.is_null() || value.is_null() {
        return ptr::null_mut();
    }
    let n = match CStr::from_ptr(name).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let v = match CStr::from_ptr(value).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let mut cookie = rivex_http::Cookie::new(n, v);
    if max_age >= 0 {
        cookie = cookie.max_age(max_age);
    }
    if !path.is_null() {
        if let Ok(p) = CStr::from_ptr(path).to_str() {
            cookie = cookie.path(p);
        }
    }
    if secure != 0 {
        cookie = cookie.secure();
    }
    if http_only != 0 {
        cookie = cookie.http_only();
    }
    CString::new(cookie.build()).unwrap_or_default().into_raw()
}

// ===================================================================
// WebSocket helpers
// ===================================================================

#[no_mangle]
pub unsafe extern "C" fn rivex_ws_encode_text(data: *const c_char, out_len: *mut usize) -> *mut u8 {
    if data.is_null() || out_len.is_null() {
        return ptr::null_mut();
    }
    let s = match CStr::from_ptr(data).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let frame = rivex_ws::encode_frame(&rivex_ws::Message::Text(s.to_string()));
    *out_len = frame.len();
    let boxed = frame.into_boxed_slice();
    Box::into_raw(boxed) as *mut u8
}

#[no_mangle]
pub unsafe extern "C" fn rivex_ws_encode_binary(
    data: *const u8,
    data_len: usize,
    out_len: *mut usize,
) -> *mut u8 {
    if data.is_null() || out_len.is_null() {
        return ptr::null_mut();
    }
    let slice = std::slice::from_raw_parts(data, data_len);
    let frame = rivex_ws::encode_frame(&rivex_ws::Message::Binary(slice.to_vec()));
    *out_len = frame.len();
    let boxed = frame.into_boxed_slice();
    Box::into_raw(boxed) as *mut u8
}

#[no_mangle]
pub unsafe extern "C" fn rivex_ws_encode_close(
    code: u16,
    reason: *const c_char,
    out_len: *mut usize,
) -> *mut u8 {
    if out_len.is_null() {
        return ptr::null_mut();
    }
    let reason_str = if reason.is_null() {
        ""
    } else {
        CStr::from_ptr(reason).to_str().unwrap_or("")
    };
    let frame = rivex_ws::encode_frame(&rivex_ws::Message::Close(Some(rivex_ws::CloseFrame {
        code,
        reason: reason_str.to_string(),
    })));
    *out_len = frame.len();
    let boxed = frame.into_boxed_slice();
    Box::into_raw(boxed) as *mut u8
}

/// Free a byte buffer allocated by Rust (e.g. from ws_encode_* or session_verify).
#[no_mangle]
pub unsafe extern "C" fn rivex_bytes_free(ptr: *mut u8, len: usize) {
    if !ptr.is_null() && len > 0 {
        let slice = std::slice::from_raw_parts_mut(ptr, len);
        drop(Box::from_raw(slice as *mut [u8]));
    }
}

// ===================================================================
// HTML rendering
// ===================================================================

#[no_mangle]
pub unsafe extern "C" fn rivex_render_docs_html(
    title: *const c_char,
    openapi_url: *const c_char,
) -> *mut c_char {
    if title.is_null() || openapi_url.is_null() {
        return ptr::null_mut();
    }
    let t = match CStr::from_ptr(title).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let u = match CStr::from_ptr(openapi_url).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let html = rivex_http::render_docs_html(t, u, None, None, None);
    CString::new(html).unwrap_or_default().into_raw()
}

#[no_mangle]
pub unsafe extern "C" fn rivex_render_redoc_html(
    title: *const c_char,
    openapi_url: *const c_char,
) -> *mut c_char {
    if title.is_null() || openapi_url.is_null() {
        return ptr::null_mut();
    }
    let t = match CStr::from_ptr(title).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let u = match CStr::from_ptr(openapi_url).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let html = rivex_http::render_redoc_html(t, u, None);
    CString::new(html).unwrap_or_default().into_raw()
}

// ===================================================================
// Password hashing
// ===================================================================

/// Hash a password using the specified algorithm ("argon2" or "bcrypt").
///
/// Returns a heap-allocated C string with the hash, or null on error.
/// The caller must free the returned pointer with [`rivex_string_free`].
///
/// # Safety
/// `password` and `algorithm` must be valid null-terminated UTF-8 strings.
#[no_mangle]
pub unsafe extern "C" fn rivex_hash_password(
    password: *const c_char,
    algorithm: *const c_char,
) -> *mut c_char {
    if password.is_null() || algorithm.is_null() {
        return ptr::null_mut();
    }
    let password_str = match CStr::from_ptr(password).to_str() {
        Ok(s) => s.to_string(),
        Err(_) => return ptr::null_mut(),
    };
    let algorithm_str = match CStr::from_ptr(algorithm).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };

    let result = match algorithm_str {
        "argon2" => {
            let mut salt_bytes = [0u8; 16];
            if getrandom::getrandom(&mut salt_bytes).is_err() {
                return ptr::null_mut();
            }
            let salt = match argon2::password_hash::SaltString::encode_b64(&salt_bytes) {
                Ok(s) => s,
                Err(_) => return ptr::null_mut(),
            };
            let argon2 = argon2::Argon2::default();
            match argon2::PasswordHasher::hash_password(
                &argon2,
                password_str.as_bytes(),
                &salt,
            ) {
                Ok(h) => h.to_string(),
                Err(_) => return ptr::null_mut(),
            }
        }
        "bcrypt" => match bcrypt::hash(&password_str, 12) {
            Ok(h) => h,
            Err(_) => return ptr::null_mut(),
        },
        _ => return ptr::null_mut(),
    };

    CString::new(result).unwrap_or_default().into_raw()
}

/// Verify a password against a hash, auto-detecting the algorithm from the
/// hash prefix (`$argon2` or `$2b$`/`$2a$`/`$2y$`).
///
/// Returns `1` if the password matches, `0` otherwise.
///
/// # Safety
/// `password` and `hash` must be valid null-terminated UTF-8 strings.
#[no_mangle]
pub unsafe extern "C" fn rivex_verify_password(
    password: *const c_char,
    hash: *const c_char,
) -> c_int {
    if password.is_null() || hash.is_null() {
        return 0;
    }
    let password_str = match CStr::from_ptr(password).to_str() {
        Ok(s) => s,
        Err(_) => return 0,
    };
    let hash_str = match CStr::from_ptr(hash).to_str() {
        Ok(s) => s,
        Err(_) => return 0,
    };

    let ok = if hash_str.starts_with("$argon2") {
        use argon2::password_hash::PasswordHash;
        match PasswordHash::new(hash_str) {
            Ok(parsed) => argon2::PasswordVerifier::verify_password(
                &argon2::Argon2::default(),
                password_str.as_bytes(),
                &parsed,
            )
            .is_ok(),
            Err(_) => false,
        }
    } else if hash_str.starts_with("$2b$")
        || hash_str.starts_with("$2a$")
        || hash_str.starts_with("$2y$")
    {
        bcrypt::verify(password_str, hash_str).unwrap_or(false)
    } else {
        false
    };

    if ok { 1 } else { 0 }
}

// ===================================================================
// Text utilities
// ===================================================================

/// Convert text to a URL-friendly slug.
///
/// Returns a heap-allocated C string. The caller must free it with
/// [`rivex_string_free`].
///
/// # Safety
/// `text` and `separator` must be valid null-terminated UTF-8 strings.
#[no_mangle]
pub unsafe extern "C" fn rivex_slugify(
    text: *const c_char,
    separator: *const c_char,
) -> *mut c_char {
    if text.is_null() || separator.is_null() {
        return ptr::null_mut();
    }
    let text_str = match CStr::from_ptr(text).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let sep_str = match CStr::from_ptr(separator).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };

    use unicode_normalization::UnicodeNormalization;

    let lower = text_str.to_lowercase();
    let decomposed: String = lower
        .nfkd()
        .filter(|c| !unicode_normalization::char::is_combining_mark(*c))
        .collect();

    let mut result = String::with_capacity(decomposed.len());
    let mut prev_was_sep = true;
    for ch in decomposed.chars() {
        if ch.is_ascii_alphanumeric() {
            result.push(ch);
            prev_was_sep = false;
        } else if !prev_was_sep {
            result.push_str(sep_str);
            prev_was_sep = true;
        }
    }

    let slug = if let Some(stripped) = result.strip_suffix(sep_str) {
        stripped.to_string()
    } else {
        result
    };

    CString::new(slug).unwrap_or_default().into_raw()
}

/// Escape HTML special characters (`&`, `<`, `>`, `"`, `'`).
///
/// Returns a heap-allocated C string. The caller must free it with
/// [`rivex_string_free`].
///
/// # Safety
/// `text` must be a valid null-terminated UTF-8 string.
#[no_mangle]
pub unsafe extern "C" fn rivex_escape_html(text: *const c_char) -> *mut c_char {
    if text.is_null() {
        return ptr::null_mut();
    }
    let text_str = match CStr::from_ptr(text).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };

    let mut out = String::with_capacity(text_str.len());
    for ch in text_str.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#x27;"),
            _ => out.push(ch),
        }
    }

    CString::new(out).unwrap_or_default().into_raw()
}

// ===================================================================
// Validation
// ===================================================================

/// Validate an email address against RFC 5322 structure.
///
/// Returns `1` if valid, `0` otherwise.
///
/// # Safety
/// `email` must be a valid null-terminated UTF-8 string.
#[no_mangle]
pub unsafe extern "C" fn rivex_validate_email(email: *const c_char) -> c_int {
    if email.is_null() {
        return 0;
    }
    let email_str = match CStr::from_ptr(email).to_str() {
        Ok(s) => s,
        Err(_) => return 0,
    };

    static EMAIL_RE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(
            r"(?i)^[a-z0-9.!#$%&'*+/=?^_`{|}~-]+@[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?(?:\.[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?)*$",
        )
        .expect("email regex must compile")
    });

    if email_str.is_empty() || email_str.len() > 254 {
        return 0;
    }
    if EMAIL_RE.is_match(email_str) { 1 } else { 0 }
}

/// Validate a URL (scheme and host are required).
///
/// Returns `1` if valid, `0` otherwise.
///
/// # Safety
/// `input` must be a valid null-terminated UTF-8 string.
#[no_mangle]
pub unsafe extern "C" fn rivex_validate_url(input: *const c_char) -> c_int {
    if input.is_null() {
        return 0;
    }
    let input_str = match CStr::from_ptr(input).to_str() {
        Ok(s) => s,
        Err(_) => return 0,
    };

    match url::Url::parse(input_str) {
        Ok(parsed) => if parsed.has_host() { 1 } else { 0 },
        Err(_) => 0,
    }
}

// ===================================================================
// Base64 encoding/decoding
// ===================================================================

/// Encode binary data to a standard Base64 string (with padding).
///
/// Returns a heap-allocated C string. The caller must free it with
/// [`rivex_string_free`].
///
/// # Safety
/// `data` must point to at least `len` valid bytes.
#[no_mangle]
pub unsafe extern "C" fn rivex_b64_encode(
    data: *const u8,
    len: usize,
) -> *mut c_char {
    if data.is_null() && len > 0 {
        return ptr::null_mut();
    }
    use base64ct::Encoding;
    let slice = if len > 0 {
        std::slice::from_raw_parts(data, len)
    } else {
        &[]
    };
    let encoded = base64ct::Base64::encode_string(slice);
    CString::new(encoded).unwrap_or_default().into_raw()
}

/// Decode a standard Base64 string to bytes.
///
/// Returns a heap-allocated byte buffer. The caller must free it with
/// [`rivex_bytes_free`] using the length written to `out_len`.
/// Returns null on decode error.
///
/// # Safety
/// `data` must be a valid null-terminated C string.
/// `out_len` must be a valid pointer to a `usize`.
#[no_mangle]
pub unsafe extern "C" fn rivex_b64_decode(
    data: *const c_char,
    out_len: *mut usize,
) -> *mut u8 {
    if data.is_null() || out_len.is_null() {
        return ptr::null_mut();
    }
    let data_str = match CStr::from_ptr(data).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };

    use base64ct::Encoding;
    let bytes = base64ct::Base64::decode_vec(data_str)
        .or_else(|_| base64ct::Base64Unpadded::decode_vec(data_str));

    match bytes {
        Ok(decoded) => {
            *out_len = decoded.len();
            let boxed = decoded.into_boxed_slice();
            Box::into_raw(boxed) as *mut u8
        }
        Err(_) => ptr::null_mut(),
    }
}

// ===================================================================
// Date/time
// ===================================================================

/// Return the current UTC time as an ISO 8601 string.
///
/// Returns a heap-allocated C string. The caller must free it with
/// [`rivex_string_free`].
#[no_mangle]
pub extern "C" fn rivex_now_iso() -> *mut c_char {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::SystemTime::UNIX_EPOCH)
        .expect("system clock before epoch");
    let secs = now.as_secs() as i64;
    let nanos = now.subsec_nanos();
    let dt = chrono::DateTime::from_timestamp(secs, nanos).expect("current time out of range");
    let iso = dt.to_rfc3339_opts(chrono::SecondsFormat::Micros, true);
    CString::new(iso).unwrap_or_default().into_raw()
}

// ===================================================================
// Regex
// ===================================================================

/// One-shot regex match test. Returns `1` if the pattern matches anywhere
/// in `text`, `0` otherwise (including on invalid patterns).
///
/// # Safety
/// `pattern` and `text` must be valid null-terminated UTF-8 strings.
#[no_mangle]
pub unsafe extern "C" fn rivex_re_match(
    pattern: *const c_char,
    text: *const c_char,
) -> c_int {
    if pattern.is_null() || text.is_null() {
        return 0;
    }
    let pattern_str = match CStr::from_ptr(pattern).to_str() {
        Ok(s) => s,
        Err(_) => return 0,
    };
    let text_str = match CStr::from_ptr(text).to_str() {
        Ok(s) => s,
        Err(_) => return 0,
    };

    match regex::Regex::new(pattern_str) {
        Ok(re) => if re.is_match(text_str) { 1 } else { 0 },
        Err(_) => 0,
    }
}

// ===================================================================
// HMAC + SHA digests
// ===================================================================

use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256, Sha512};

type HmacSha256 = Hmac<Sha256>;
type HmacSha512 = Hmac<Sha512>;

/// Compute SHA-256 of `data` (length `len`). Returns a 64-char hex string.
///
/// Caller must free the result with [`rivex_free_string`].
///
/// # Safety
/// `data` must point to at least `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn rivex_sha256(data: *const u8, len: usize) -> *mut c_char {
    if data.is_null() {
        return ptr::null_mut();
    }
    let slice = std::slice::from_raw_parts(data, len);
    let digest = Sha256::digest(slice);
    let hex = hex_encode_bytes(&digest);
    CString::new(hex).unwrap_or_default().into_raw()
}

/// Compute SHA-512 of `data` (length `len`). Returns a 128-char hex string.
///
/// Caller must free the result with [`rivex_free_string`].
#[no_mangle]
pub unsafe extern "C" fn rivex_sha512(data: *const u8, len: usize) -> *mut c_char {
    if data.is_null() {
        return ptr::null_mut();
    }
    let slice = std::slice::from_raw_parts(data, len);
    let digest = Sha512::digest(slice);
    let hex = hex_encode_bytes(&digest);
    CString::new(hex).unwrap_or_default().into_raw()
}

/// Compute HMAC-SHA256 of `message` using `key`. Returns a 64-char hex string.
///
/// Caller must free the result with [`rivex_free_string`].
///
/// # Safety
/// All pointer arguments must be valid and point to at least their respective `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn rivex_hmac_sha256(
    key: *const u8,
    key_len: usize,
    message: *const u8,
    message_len: usize,
) -> *mut c_char {
    if key.is_null() || message.is_null() {
        return ptr::null_mut();
    }
    let key_slice = std::slice::from_raw_parts(key, key_len);
    let msg_slice = std::slice::from_raw_parts(message, message_len);

    let mut mac = match <HmacSha256 as Mac>::new_from_slice(key_slice) {
        Ok(m) => m,
        Err(_) => return ptr::null_mut(),
    };
    mac.update(msg_slice);
    let result = mac.finalize().into_bytes();
    let hex = hex_encode_bytes(&result);
    CString::new(hex).unwrap_or_default().into_raw()
}

/// Compute HMAC-SHA512 of `message` using `key`. Returns a 128-char hex string.
///
/// Caller must free the result with [`rivex_free_string`].
#[no_mangle]
pub unsafe extern "C" fn rivex_hmac_sha512(
    key: *const u8,
    key_len: usize,
    message: *const u8,
    message_len: usize,
) -> *mut c_char {
    if key.is_null() || message.is_null() {
        return ptr::null_mut();
    }
    let key_slice = std::slice::from_raw_parts(key, key_len);
    let msg_slice = std::slice::from_raw_parts(message, message_len);

    let mut mac = match <HmacSha512 as Mac>::new_from_slice(key_slice) {
        Ok(m) => m,
        Err(_) => return ptr::null_mut(),
    };
    mac.update(msg_slice);
    let result = mac.finalize().into_bytes();
    let hex = hex_encode_bytes(&result);
    CString::new(hex).unwrap_or_default().into_raw()
}

/// Verify an HMAC-SHA256 signature (constant-time comparison).
///
/// `signature_hex` is a null-terminated hex string.
/// Returns 1 if valid, 0 otherwise.
#[no_mangle]
pub unsafe extern "C" fn rivex_hmac_sha256_verify(
    key: *const u8,
    key_len: usize,
    message: *const u8,
    message_len: usize,
    signature_hex: *const c_char,
) -> c_int {
    if key.is_null() || message.is_null() || signature_hex.is_null() {
        return 0;
    }
    let key_slice = std::slice::from_raw_parts(key, key_len);
    let msg_slice = std::slice::from_raw_parts(message, message_len);
    let hex_str = match CStr::from_ptr(signature_hex).to_str() {
        Ok(s) => s,
        Err(_) => return 0,
    };
    let expected = match hex_decode_bytes(hex_str) {
        Some(v) => v,
        None => return 0,
    };

    let mut mac = match <HmacSha256 as Mac>::new_from_slice(key_slice) {
        Ok(m) => m,
        Err(_) => return 0,
    };
    mac.update(msg_slice);
    if mac.verify_slice(&expected).is_ok() { 1 } else { 0 }
}

/// Verify an HMAC-SHA512 signature (constant-time comparison).
///
/// Returns 1 if valid, 0 otherwise.
#[no_mangle]
pub unsafe extern "C" fn rivex_hmac_sha512_verify(
    key: *const u8,
    key_len: usize,
    message: *const u8,
    message_len: usize,
    signature_hex: *const c_char,
) -> c_int {
    if key.is_null() || message.is_null() || signature_hex.is_null() {
        return 0;
    }
    let key_slice = std::slice::from_raw_parts(key, key_len);
    let msg_slice = std::slice::from_raw_parts(message, message_len);
    let hex_str = match CStr::from_ptr(signature_hex).to_str() {
        Ok(s) => s,
        Err(_) => return 0,
    };
    let expected = match hex_decode_bytes(hex_str) {
        Some(v) => v,
        None => return 0,
    };

    let mut mac = match <HmacSha512 as Mac>::new_from_slice(key_slice) {
        Ok(m) => m,
        Err(_) => return 0,
    };
    mac.update(msg_slice);
    if mac.verify_slice(&expected).is_ok() { 1 } else { 0 }
}

// Hex helpers for FFI (avoid pulling in the hex crate)
fn hex_encode_bytes(bytes: &[u8]) -> String {
    const LUT: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        s.push(LUT[(b >> 4) as usize] as char);
        s.push(LUT[(b & 0x0f) as usize] as char);
    }
    s
}

fn hex_decode_bytes(hex: &str) -> Option<Vec<u8>> {
    if hex.len() % 2 != 0 { return None; }
    (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i+2], 16).ok()).collect()
}

// ===================================================================
// Free helper alias
// ===================================================================

// ===================================================================
// Webhook verification
// ===================================================================

/// Verify a webhook signature. Supports "generic", "github", and "stripe" providers.
///
/// Returns 1 if valid, 0 on mismatch or error.
///
/// # Safety
/// `payload`, `signature`, `secret`, and `provider` must be valid.
#[no_mangle]
pub unsafe extern "C" fn rivex_webhook_verify(
    payload: *const u8,
    payload_len: usize,
    signature: *const c_char,
    secret: *const u8,
    secret_len: usize,
    provider: *const c_char,
    tolerance: u64,
) -> c_int {
    if payload.is_null() || signature.is_null() || secret.is_null() || provider.is_null() {
        return 0;
    }
    let payload_slice = std::slice::from_raw_parts(payload, payload_len);
    let secret_slice = std::slice::from_raw_parts(secret, secret_len);
    let sig_str = match CStr::from_ptr(signature).to_str() {
        Ok(s) => s,
        Err(_) => return 0,
    };
    let provider_str = match CStr::from_ptr(provider).to_str() {
        Ok(s) => s,
        Err(_) => return 0,
    };
    let result = rivex_utility::webhook::WebhookVerifier::verify(payload_slice, sig_str, secret_slice, provider_str, tolerance);
    match result {
        Ok(true) => 1,
        _ => 0,
    }
}

// ===================================================================
// WebSocket helpers
// ===================================================================

/// Compute the WebSocket accept key for a given `Sec-WebSocket-Key`.
/// Returns a heap-allocated C string; caller must free with `rivex_string_free`.
///
/// # Safety
/// `key` must be a valid null-terminated UTF-8 string.
#[no_mangle]
pub unsafe extern "C" fn rivex_ws_compute_accept_key(key: *const c_char) -> *mut c_char {
    if key.is_null() {
        return ptr::null_mut();
    }
    let key_str = match CStr::from_ptr(key).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let accept = rivex_ws::compute_accept_key(key_str);
    CString::new(accept).unwrap_or_default().into_raw()
}

/// Check if headers indicate a WebSocket upgrade request.
/// `headers` is an array of `RivexHeaderPair`, `headers_len` is the count.
/// Returns 1 if upgrade, 0 otherwise.
///
/// # Safety
/// `headers` must point to at least `headers_len` valid entries.
#[no_mangle]
pub unsafe extern "C" fn rivex_ws_is_upgrade(
    headers: *const RivexHeaderPair,
    headers_len: usize,
) -> c_int {
    if headers.is_null() {
        return 0;
    }
    let slice = std::slice::from_raw_parts(headers, headers_len);
    let pairs: Vec<(String, String)> = slice
        .iter()
        .filter_map(|h| {
            let name = if h.name.is_null() {
                return None;
            } else {
                CStr::from_ptr(h.name).to_str().ok()?.to_string()
            };
            let value = if h.value.is_null() {
                return None;
            } else {
                CStr::from_ptr(h.value).to_str().ok()?.to_string()
            };
            Some((name, value))
        })
        .collect();
    if rivex_ws::is_websocket_upgrade(&pairs) { 1 } else { 0 }
}

// ===================================================================
// AsyncAPI
// ===================================================================

/// Generate an AsyncAPI spec and return it as a JSON C string.
/// Caller must free with `rivex_string_free`.
///
/// # Safety
/// All string parameters must be valid null-terminated UTF-8.
#[no_mangle]
pub unsafe extern "C" fn rivex_generate_asyncapi(
    title: *const c_char,
    version: *const c_char,
    description: *const c_char,
) -> *mut c_char {
    if title.is_null() || version.is_null() {
        return ptr::null_mut();
    }
    let t = CStr::from_ptr(title).to_str().unwrap_or("");
    let v = CStr::from_ptr(version).to_str().unwrap_or("");
    let desc = if description.is_null() {
        None
    } else {
        Some(CStr::from_ptr(description).to_str().unwrap_or(""))
    };
    let spec = rivex_extras::asyncapi::generate_asyncapi(t, v, desc, &[], vec![]);
    let json = serde_json::to_string(&spec).unwrap_or_default();
    CString::new(json).unwrap_or_default().into_raw()
}

/// Build the AsyncAPI HTML page (inline the asyncapi-component).
/// Returns a heap-allocated C string; caller must free with `rivex_string_free`.
///
/// # Safety
/// `url` and `title` must be valid null-terminated UTF-8 strings.
#[no_mangle]
pub unsafe extern "C" fn rivex_build_asyncapi_html(
    url: *const c_char,
    title: *const c_char,
) -> *mut c_char {
    if url.is_null() || title.is_null() {
        return ptr::null_mut();
    }
    let u = CStr::from_ptr(url).to_str().unwrap_or("");
    let t = CStr::from_ptr(title).to_str().unwrap_or("");
    let html = rivex_extras::asyncapi::build_asyncapi_html(u, t);
    CString::new(html).unwrap_or_default().into_raw()
}

// ===================================================================
// Free helper alias
// ===================================================================

/// Free a C string that was allocated by any `rivex_*` function returning
/// `*mut c_char`. This is an alias for [`rivex_string_free`] provided for
/// naming symmetry with the Go SDK.
///
/// # Safety
/// `ptr` must have been produced by `CString::into_raw`.
#[no_mangle]
pub unsafe extern "C" fn rivex_free_string(ptr: *mut c_char) {
    rivex_string_free(ptr);
}

// ===================================================================
// Cache — concurrent LRU/TTL key-value store
// ===================================================================

use std::sync::atomic::{AtomicU16, AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use dashmap::DashMap;

struct FFICacheEntry {
    value: String,
    expires_at: Option<Instant>,
    order: u64,
}

impl FFICacheEntry {
    fn is_expired(&self) -> bool {
        match self.expires_at {
            Some(t) => Instant::now() >= t,
            None => false,
        }
    }
}

/// Opaque cache handle.
pub struct RivexCache {
    store: DashMap<String, FFICacheEntry>,
    max_size: usize,
    default_ttl: f64,
    counter: AtomicU64,
}

impl RivexCache {
    fn evict_oldest(&self) {
        let mut oldest_key: Option<String> = None;
        let mut oldest_order = u64::MAX;
        for entry in self.store.iter() {
            let ord = entry.value().order;
            if ord < oldest_order {
                oldest_order = ord;
                oldest_key = Some(entry.key().clone());
            }
        }
        if let Some(key) = oldest_key {
            self.store.remove(&key);
        }
    }
}

/// Create a new cache instance.
///
/// # Arguments
/// * `max_size` — Maximum entries before LRU eviction (0 = unlimited).
/// * `ttl_seconds` — Default TTL in seconds (0.0 = no expiry).
///
/// Returns an opaque pointer. Must be freed with [`rivex_cache_free`].
#[no_mangle]
pub extern "C" fn rivex_cache_new(max_size: usize, ttl_seconds: f64) -> *mut RivexCache {
    let cache = Box::new(RivexCache {
        store: DashMap::new(),
        max_size: if max_size == 0 { usize::MAX } else { max_size },
        default_ttl: ttl_seconds,
        counter: AtomicU64::new(0),
    });
    Box::into_raw(cache)
}

/// Free a cache instance.
///
/// # Safety
/// `ptr` must have been returned by [`rivex_cache_new`].
#[no_mangle]
pub unsafe extern "C" fn rivex_cache_free(ptr: *mut RivexCache) {
    if !ptr.is_null() {
        drop(Box::from_raw(ptr));
    }
}

/// Store a key-value pair. Values are UTF-8 strings (serialize JSON if needed).
///
/// `ttl_seconds` overrides the default. Pass `0.0` for no expiry, or
/// a negative value to use the cache default.
///
/// # Safety
/// `cache`, `key`, and `value` must be valid pointers.
#[no_mangle]
pub unsafe extern "C" fn rivex_cache_set(
    cache: *mut RivexCache,
    key: *const c_char,
    value: *const c_char,
    ttl_seconds: f64,
) {
    if cache.is_null() || key.is_null() || value.is_null() {
        return;
    }
    let cache = &*cache;
    let key = CStr::from_ptr(key).to_string_lossy().into_owned();
    let value = CStr::from_ptr(value).to_string_lossy().into_owned();

    let effective_ttl = if ttl_seconds < 0.0 {
        cache.default_ttl
    } else {
        ttl_seconds
    };

    let expires_at = if effective_ttl > 0.0 {
        Some(Instant::now() + Duration::from_secs_f64(effective_ttl))
    } else {
        None
    };

    let order = cache.counter.fetch_add(1, Ordering::Relaxed);
    cache.store.insert(key, FFICacheEntry { value, expires_at, order });

    if cache.store.len() > cache.max_size {
        cache.evict_oldest();
    }
}

/// Retrieve a value by key. Returns null if missing or expired.
///
/// The caller must free the returned pointer with [`rivex_free_string`].
///
/// # Safety
/// `cache` and `key` must be valid pointers.
#[no_mangle]
pub unsafe extern "C" fn rivex_cache_get(
    cache: *mut RivexCache,
    key: *const c_char,
) -> *mut c_char {
    if cache.is_null() || key.is_null() {
        return ptr::null_mut();
    }
    let cache = &*cache;
    let key = CStr::from_ptr(key).to_string_lossy();

    match cache.store.get(key.as_ref()) {
        Some(entry) => {
            if entry.is_expired() {
                drop(entry);
                cache.store.remove(key.as_ref());
                ptr::null_mut()
            } else {
                CString::new(entry.value.as_str())
                    .unwrap_or_default()
                    .into_raw()
            }
        }
        None => ptr::null_mut(),
    }
}

/// Remove a key. Returns 1 if it existed, 0 otherwise.
///
/// # Safety
/// `cache` and `key` must be valid pointers.
#[no_mangle]
pub unsafe extern "C" fn rivex_cache_delete(
    cache: *mut RivexCache,
    key: *const c_char,
) -> c_int {
    if cache.is_null() || key.is_null() {
        return 0;
    }
    let cache = &*cache;
    let key = CStr::from_ptr(key).to_string_lossy();
    if cache.store.remove(key.as_ref()).is_some() { 1 } else { 0 }
}

/// Remove all entries.
///
/// # Safety
/// `cache` must be a valid pointer.
#[no_mangle]
pub unsafe extern "C" fn rivex_cache_clear(cache: *mut RivexCache) {
    if !cache.is_null() {
        (*cache).store.clear();
    }
}

/// Return the number of non-expired entries.
///
/// # Safety
/// `cache` must be a valid pointer.
#[no_mangle]
pub unsafe extern "C" fn rivex_cache_len(cache: *mut RivexCache) -> usize {
    if cache.is_null() {
        return 0;
    }
    let cache = &*cache;
    cache.store.iter().filter(|e| !e.value().is_expired()).count()
}

/// Check whether a non-expired entry exists for the given key.
///
/// Returns 1 if found and not expired, 0 otherwise.
///
/// # Safety
/// `cache` and `key` must be valid pointers.
#[no_mangle]
pub unsafe extern "C" fn rivex_cache_contains(
    cache: *mut RivexCache,
    key: *const c_char,
) -> c_int {
    if cache.is_null() || key.is_null() {
        return 0;
    }
    let cache = &*cache;
    let key = CStr::from_ptr(key).to_string_lossy();
    match cache.store.get(key.as_ref()) {
        Some(entry) => if entry.is_expired() { 0 } else { 1 },
        None => 0,
    }
}

/// Return all non-expired keys as a JSON array string.
///
/// The caller must free the returned pointer with [`rivex_free_string`].
///
/// # Safety
/// `cache` must be a valid pointer.
#[no_mangle]
pub unsafe extern "C" fn rivex_cache_keys(cache: *mut RivexCache) -> *mut c_char {
    if cache.is_null() {
        return CString::new("[]").unwrap().into_raw();
    }
    let cache = &*cache;
    let keys: Vec<String> = cache
        .store
        .iter()
        .filter(|e| !e.value().is_expired())
        .map(|e| e.key().clone())
        .collect();
    let json = serde_json::to_string(&keys).unwrap_or_else(|_| "[]".to_string());
    CString::new(json).unwrap_or_default().into_raw()
}

/// Remove all expired entries.
///
/// # Safety
/// `cache` must be a valid pointer.
#[no_mangle]
pub unsafe extern "C" fn rivex_cache_evict_expired(cache: *mut RivexCache) {
    if cache.is_null() {
        return;
    }
    let cache = &*cache;
    let expired: Vec<String> = cache
        .store
        .iter()
        .filter(|e| e.value().is_expired())
        .map(|e| e.key().clone())
        .collect();
    for key in expired {
        cache.store.remove_if(&key, |_, v| v.is_expired());
    }
}

// ===================================================================
// AES-256-GCM encrypt / decrypt
// ===================================================================

use aes_gcm::{aead::Aead, Aes256Gcm, Nonce as AesNonce};

/// Encrypt plaintext with AES-256-GCM. Key must be 32 bytes.
/// Returns `nonce(12) || ciphertext || tag(16)` as byte buffer.
/// Caller must free with rivex_bytes_free(ptr, *out_len).
#[no_mangle]
pub unsafe extern "C" fn rivex_aes_gcm_encrypt(
    key: *const u8,
    key_len: usize,
    plaintext: *const u8,
    plaintext_len: usize,
    out_len: *mut usize,
) -> *mut u8 {
    if key.is_null() || plaintext.is_null() || out_len.is_null() || key_len != 32 {
        return ptr::null_mut();
    }
    let key_slice = std::slice::from_raw_parts(key, key_len);
    let pt_slice = std::slice::from_raw_parts(plaintext, plaintext_len);

    use aes_gcm::KeyInit;
    let cipher = match Aes256Gcm::new_from_slice(key_slice) {
        Ok(c) => c,
        Err(_) => return ptr::null_mut(),
    };

    let mut nonce_bytes = [0u8; 12];
    if getrandom::getrandom(&mut nonce_bytes).is_err() {
        return ptr::null_mut();
    }
    let nonce = AesNonce::from_slice(&nonce_bytes);

    let ciphertext = match cipher.encrypt(nonce, pt_slice) {
        Ok(ct) => ct,
        Err(_) => return ptr::null_mut(),
    };

    let mut result = Vec::with_capacity(12 + ciphertext.len());
    result.extend_from_slice(&nonce_bytes);
    result.extend_from_slice(&ciphertext);

    *out_len = result.len();
    let boxed = result.into_boxed_slice();
    Box::into_raw(boxed) as *mut u8
}

/// Decrypt AES-256-GCM ciphertext. Input: nonce(12) || ciphertext || tag(16).
/// Key must be 32 bytes. Returns plaintext bytes.
/// Caller must free with rivex_bytes_free(ptr, *out_len).
#[no_mangle]
pub unsafe extern "C" fn rivex_aes_gcm_decrypt(
    key: *const u8,
    key_len: usize,
    data: *const u8,
    data_len: usize,
    out_len: *mut usize,
) -> *mut u8 {
    if key.is_null() || data.is_null() || out_len.is_null() || key_len != 32 || data_len < 28 {
        return ptr::null_mut();
    }
    let key_slice = std::slice::from_raw_parts(key, key_len);
    let data_slice = std::slice::from_raw_parts(data, data_len);

    use aes_gcm::KeyInit;
    let cipher = match Aes256Gcm::new_from_slice(key_slice) {
        Ok(c) => c,
        Err(_) => return ptr::null_mut(),
    };

    let nonce = AesNonce::from_slice(&data_slice[..12]);
    let plaintext = match cipher.decrypt(nonce, &data_slice[12..]) {
        Ok(pt) => pt,
        Err(_) => return ptr::null_mut(),
    };

    *out_len = plaintext.len();
    let boxed = plaintext.into_boxed_slice();
    Box::into_raw(boxed) as *mut u8
}

// ===================================================================
// PBKDF2 key derivation
// ===================================================================

/// Derive a key using PBKDF2-HMAC-SHA256.
/// Returns derived key bytes. Caller must free with rivex_bytes_free.
#[no_mangle]
pub unsafe extern "C" fn rivex_pbkdf2_derive(
    password: *const u8,
    password_len: usize,
    salt: *const u8,
    salt_len: usize,
    iterations: u32,
    key_length: usize,
    out_len: *mut usize,
) -> *mut u8 {
    if password.is_null() || salt.is_null() || out_len.is_null() {
        return ptr::null_mut();
    }
    let pw = std::slice::from_raw_parts(password, password_len);
    let s = std::slice::from_raw_parts(salt, salt_len);
    let mut output = vec![0u8; key_length];
    pbkdf2::pbkdf2_hmac::<Sha256>(pw, s, iterations, &mut output);
    *out_len = output.len();
    let boxed = output.into_boxed_slice();
    Box::into_raw(boxed) as *mut u8
}

/// Verify a password against a PBKDF2-derived key. Returns 1 if match, 0 otherwise.
#[no_mangle]
pub unsafe extern "C" fn rivex_pbkdf2_verify(
    password: *const u8,
    password_len: usize,
    salt: *const u8,
    salt_len: usize,
    iterations: u32,
    expected_key: *const u8,
    expected_key_len: usize,
) -> c_int {
    if password.is_null() || salt.is_null() || expected_key.is_null() {
        return 0;
    }
    let pw = std::slice::from_raw_parts(password, password_len);
    let s = std::slice::from_raw_parts(salt, salt_len);
    let expected = std::slice::from_raw_parts(expected_key, expected_key_len);
    let mut output = vec![0u8; expected_key_len];
    pbkdf2::pbkdf2_hmac::<Sha256>(pw, s, iterations, &mut output);
    // Constant-time comparison
    let ok = output.len() == expected.len()
        && output.iter().zip(expected.iter()).fold(0u8, |acc, (a, b)| acc | (a ^ b)) == 0;
    if ok { 1 } else { 0 }
}

// ===================================================================
// Secure random
// ===================================================================

/// Generate n cryptographically secure random bytes.
/// Caller must free with rivex_bytes_free.
#[no_mangle]
pub unsafe extern "C" fn rivex_random_bytes(n: usize, out_len: *mut usize) -> *mut u8 {
    if out_len.is_null() {
        return ptr::null_mut();
    }
    let mut buf = vec![0u8; n];
    if getrandom::getrandom(&mut buf).is_err() {
        return ptr::null_mut();
    }
    *out_len = n;
    let boxed = buf.into_boxed_slice();
    Box::into_raw(boxed) as *mut u8
}

/// Generate a URL-safe random token (base64url-encoded, no padding).
/// Caller must free with rivex_free_string.
#[no_mangle]
pub unsafe extern "C" fn rivex_random_token(n_bytes: usize) -> *mut c_char {
    let mut buf = vec![0u8; n_bytes];
    if getrandom::getrandom(&mut buf).is_err() {
        return ptr::null_mut();
    }
    use base64ct::{Base64UrlUnpadded, Encoding};
    let token = Base64UrlUnpadded::encode_string(&buf);
    CString::new(token).unwrap_or_default().into_raw()
}

/// Generate a random hex token (2 * n_bytes characters).
/// Caller must free with rivex_free_string.
#[no_mangle]
pub unsafe extern "C" fn rivex_random_hex(n_bytes: usize) -> *mut c_char {
    let mut buf = vec![0u8; n_bytes];
    if getrandom::getrandom(&mut buf).is_err() {
        return ptr::null_mut();
    }
    let hex = hex_encode_bytes(&buf);
    CString::new(hex).unwrap_or_default().into_raw()
}

// ===================================================================
// Ed25519 signing
// ===================================================================

use ed25519_dalek::{Signer as Ed25519Signer, SigningKey, Verifier as Ed25519Verifier, VerifyingKey};

/// Generate an Ed25519 keypair. Returns 64 bytes: first 32 = private, next 32 = public.
/// Caller must free with rivex_bytes_free(ptr, 64).
#[no_mangle]
pub unsafe extern "C" fn rivex_ed25519_keygen(out_len: *mut usize) -> *mut u8 {
    if out_len.is_null() {
        return ptr::null_mut();
    }
    let mut rng = rand::thread_rng();
    let signing_key = SigningKey::generate(&mut rng);
    let verifying_key = signing_key.verifying_key();
    let mut result = Vec::with_capacity(64);
    result.extend_from_slice(&signing_key.to_bytes());
    result.extend_from_slice(&verifying_key.to_bytes());
    *out_len = 64;
    let boxed = result.into_boxed_slice();
    Box::into_raw(boxed) as *mut u8
}

/// Sign a message with an Ed25519 private key (32 bytes).
/// Returns a 64-byte signature. Caller must free with rivex_bytes_free.
#[no_mangle]
pub unsafe extern "C" fn rivex_ed25519_sign(
    private_key: *const u8,
    message: *const u8,
    message_len: usize,
    out_len: *mut usize,
) -> *mut u8 {
    if private_key.is_null() || message.is_null() || out_len.is_null() {
        return ptr::null_mut();
    }
    let pk_slice = std::slice::from_raw_parts(private_key, 32);
    let msg_slice = std::slice::from_raw_parts(message, message_len);
    let key_bytes: [u8; 32] = match pk_slice.try_into() {
        Ok(b) => b,
        Err(_) => return ptr::null_mut(),
    };
    let signing_key = SigningKey::from_bytes(&key_bytes);
    let signature = signing_key.sign(msg_slice);
    let sig_bytes = signature.to_bytes().to_vec();
    *out_len = 64;
    let boxed = sig_bytes.into_boxed_slice();
    Box::into_raw(boxed) as *mut u8
}

/// Verify an Ed25519 signature. Returns 1 if valid, 0 otherwise.
#[no_mangle]
pub unsafe extern "C" fn rivex_ed25519_verify(
    public_key: *const u8,
    message: *const u8,
    message_len: usize,
    signature: *const u8,
    signature_len: usize,
) -> c_int {
    if public_key.is_null() || message.is_null() || signature.is_null() || signature_len != 64 {
        return 0;
    }
    let pk_slice = std::slice::from_raw_parts(public_key, 32);
    let msg_slice = std::slice::from_raw_parts(message, message_len);
    let sig_slice = std::slice::from_raw_parts(signature, signature_len);
    let key_bytes: [u8; 32] = match pk_slice.try_into() {
        Ok(b) => b,
        Err(_) => return 0,
    };
    let sig_bytes: [u8; 64] = match sig_slice.try_into() {
        Ok(b) => b,
        Err(_) => return 0,
    };
    let verifying_key = match VerifyingKey::from_bytes(&key_bytes) {
        Ok(vk) => vk,
        Err(_) => return 0,
    };
    let sig = ed25519_dalek::Signature::from_bytes(&sig_bytes);
    if verifying_key.verify(msg_slice, &sig).is_ok() { 1 } else { 0 }
}

// ===================================================================
// ID generation
// ===================================================================

// ── Snowflake statics ──────────────────────────────────────────────
static SNOWFLAKE_SEQ: AtomicU16 = AtomicU16::new(0);
static SNOWFLAKE_LAST_MS: AtomicU64 = AtomicU64::new(0);
const SNOWFLAKE_EPOCH_MS: u64 = 1_704_067_200_000;
const SF_MACHINE_BITS: u64 = 10;
const SF_SEQUENCE_BITS: u64 = 12;
const SF_MAX_SEQUENCE: u16 = (1 << SF_SEQUENCE_BITS) - 1;

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).expect("clock").as_millis() as u64
}

fn next_snowflake(machine_id: u16) -> i64 {
    let machine_id = (machine_id as u64) & ((1 << SF_MACHINE_BITS) - 1);
    loop {
        let ts = now_ms();
        let last = SNOWFLAKE_LAST_MS.load(Ordering::Relaxed);
        if ts > last {
            SNOWFLAKE_LAST_MS.store(ts, Ordering::Relaxed);
            SNOWFLAKE_SEQ.store(0, Ordering::Relaxed);
            let elapsed = ts.saturating_sub(SNOWFLAKE_EPOCH_MS);
            return ((elapsed << (SF_MACHINE_BITS + SF_SEQUENCE_BITS)) | (machine_id << SF_SEQUENCE_BITS)) as i64;
        }
        let seq = SNOWFLAKE_SEQ.fetch_add(1, Ordering::Relaxed);
        if seq <= SF_MAX_SEQUENCE {
            let elapsed = ts.saturating_sub(SNOWFLAKE_EPOCH_MS);
            return ((elapsed << (SF_MACHINE_BITS + SF_SEQUENCE_BITS)) | (machine_id << SF_SEQUENCE_BITS) | seq as u64) as i64;
        }
        std::hint::spin_loop();
    }
}

/// Generate a random UUID v4 string.
///
/// Returns a heap-allocated C string. The caller must free it with
/// [`rivex_free_string`].
#[no_mangle]
pub extern "C" fn rivex_uuid_v4() -> *mut c_char {
    let s = uuid::Uuid::new_v4().to_string();
    match CString::new(s) {
        Ok(cs) => cs.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Generate a time-ordered UUID v7 string.
///
/// Returns a heap-allocated C string. The caller must free it with
/// [`rivex_free_string`].
#[no_mangle]
pub extern "C" fn rivex_uuid_v7() -> *mut c_char {
    let s = uuid::Uuid::now_v7().to_string();
    match CString::new(s) {
        Ok(cs) => cs.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Generate a ULID string (Crockford base32, lexicographically sortable).
///
/// Returns a heap-allocated C string. The caller must free it with
/// [`rivex_free_string`].
#[no_mangle]
pub extern "C" fn rivex_gen_ulid() -> *mut c_char {
    let s = ulid_crate::Ulid::new().to_string();
    match CString::new(s) {
        Ok(cs) => cs.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Extract the Unix timestamp in milliseconds from a ULID string.
///
/// Returns milliseconds since epoch, or 0 on error.
///
/// # Safety
/// `ulid_str` must be a valid null-terminated UTF-8 string.
#[no_mangle]
pub extern "C" fn rivex_ulid_timestamp(ulid_str: *const c_char) -> u64 {
    let s = unsafe { CStr::from_ptr(ulid_str) }.to_str().unwrap_or("");
    ulid_crate::Ulid::from_string(s).map(|u| u.timestamp_ms()).unwrap_or(0)
}

/// Generate a Twitter-style Snowflake ID.
///
/// Layout: 41-bit timestamp | 10-bit machine | 12-bit sequence.
/// Epoch: 2024-01-01 UTC (1704067200000 ms).
///
/// `machine_id` identifies this worker (0-1023).
#[no_mangle]
pub extern "C" fn rivex_snowflake_id(machine_id: u16) -> i64 {
    next_snowflake(machine_id)
}

/// Extract the Unix timestamp (ms) from a Snowflake ID.
#[no_mangle]
pub extern "C" fn rivex_snowflake_timestamp(id: i64) -> u64 {
    let elapsed = (id as u64) >> (SF_MACHINE_BITS + SF_SEQUENCE_BITS);
    elapsed + SNOWFLAKE_EPOCH_MS
}

/// Extract the machine ID from a Snowflake ID.
#[no_mangle]
pub extern "C" fn rivex_snowflake_machine_id(id: i64) -> u16 {
    let mask = (1u64 << SF_MACHINE_BITS) - 1;
    ((id as u64 >> SF_SEQUENCE_BITS) & mask) as u16
}

/// Generate a URL-safe unique NanoID string with the default alphabet.
///
/// Returns a heap-allocated C string. The caller must free it with
/// [`rivex_free_string`].
#[no_mangle]
pub extern "C" fn rivex_nano_id(size: usize) -> *mut c_char {
    let s = nanoid::nanoid!(size);
    match CString::new(s) {
        Ok(cs) => cs.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Generate a NanoID with a custom alphabet.
///
/// Returns a heap-allocated C string. The caller must free it with
/// [`rivex_free_string`].
///
/// # Safety
/// `alphabet` must be a valid null-terminated UTF-8 string.
#[no_mangle]
pub extern "C" fn rivex_nano_id_custom(size: usize, alphabet: *const c_char) -> *mut c_char {
    let alpha = unsafe { CStr::from_ptr(alphabet) }.to_str().unwrap_or("");
    let chars: Vec<char> = alpha.chars().collect();
    let s = nanoid::nanoid!(size, &chars);
    match CString::new(s) {
        Ok(cs) => cs.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

// ── Bulk ID generation (returns JSON arrays) ─────────────────────────

#[no_mangle]
pub extern "C" fn rivex_uuid_v4_bulk(n: usize) -> *mut c_char {
    let ids: Vec<String> = (0..n).map(|_| uuid::Uuid::new_v4().to_string()).collect();
    json_to_cstring(&serde_json::to_string(&ids).unwrap_or_default())
}

#[no_mangle]
pub extern "C" fn rivex_uuid_v7_bulk(n: usize) -> *mut c_char {
    let ids: Vec<String> = (0..n).map(|_| uuid::Uuid::now_v7().to_string()).collect();
    json_to_cstring(&serde_json::to_string(&ids).unwrap_or_default())
}

#[no_mangle]
pub extern "C" fn rivex_ulid_bulk(n: usize) -> *mut c_char {
    let ids: Vec<String> = (0..n).map(|_| ulid_crate::Ulid::new().to_string()).collect();
    json_to_cstring(&serde_json::to_string(&ids).unwrap_or_default())
}

#[no_mangle]
pub extern "C" fn rivex_snowflake_id_bulk(n: usize, machine_id: u16) -> *mut c_char {
    let ids: Vec<i64> = (0..n).map(|_| next_snowflake(machine_id)).collect();
    json_to_cstring(&serde_json::to_string(&ids).unwrap_or_default())
}

#[no_mangle]
pub extern "C" fn rivex_nano_id_bulk(n: usize, size: usize) -> *mut c_char {
    let ids: Vec<String> = (0..n).map(|_| nanoid::nanoid!(size)).collect();
    json_to_cstring(&serde_json::to_string(&ids).unwrap_or_default())
}

fn json_to_cstring(s: &str) -> *mut c_char {
    match CString::new(s) {
        Ok(cs) => cs.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

// ===================================================================
// Rate Limiter — concurrent token-bucket rate limiter
// ===================================================================

/// Rate limiter state.
struct FfiRateLimiter {
    rate: f64,
    burst: f64,
    buckets: dashmap::DashMap<String, FfiBucket>,
}

struct FfiBucket {
    tokens: f64,
    last: std::time::Instant,
}

/// Create a new rate limiter.
///
/// * `rate` — tokens refilled per second.
/// * `burst` — maximum bucket size.
///
/// Returns an opaque pointer.  Must be freed with [`rivex_rate_limiter_free`].
#[no_mangle]
pub extern "C" fn rivex_rate_limiter_new(rate: f64, burst: u32) -> *mut FfiRateLimiter {
    Box::into_raw(Box::new(FfiRateLimiter {
        rate,
        burst: burst as f64,
        buckets: dashmap::DashMap::new(),
    }))
}

/// Free a rate limiter instance.
///
/// # Safety
/// `ptr` must have been returned by [`rivex_rate_limiter_new`].
#[no_mangle]
pub unsafe extern "C" fn rivex_rate_limiter_free(ptr: *mut FfiRateLimiter) {
    if !ptr.is_null() {
        drop(Box::from_raw(ptr));
    }
}

/// Check if 1 token is available for `key`. Returns 1 (allowed) or 0 (denied).
///
/// # Safety
/// `ptr` and `key` must be valid pointers.
#[no_mangle]
pub unsafe extern "C" fn rivex_rate_limiter_check(
    ptr: *mut FfiRateLimiter,
    key: *const c_char,
) -> i32 {
    rivex_rate_limiter_check_n(ptr, key, 1)
}

/// Check if `n` tokens are available for `key`. Returns 1 (allowed) or 0 (denied).
///
/// # Safety
/// `ptr` and `key` must be valid pointers.
#[no_mangle]
pub unsafe extern "C" fn rivex_rate_limiter_check_n(
    ptr: *mut FfiRateLimiter,
    key: *const c_char,
    n: u32,
) -> i32 {
    if ptr.is_null() { return 0; }
    let rl = &*ptr;
    let key = match CStr::from_ptr(key).to_str() {
        Ok(s) => s.to_string(),
        Err(_) => return 0,
    };
    let now = std::time::Instant::now();
    let cost = n as f64;

    let mut entry = rl.buckets.entry(key).or_insert_with(|| FfiBucket {
        tokens: rl.burst,
        last: now,
    });
    let bucket = entry.value_mut();
    let elapsed = now.duration_since(bucket.last).as_secs_f64();
    bucket.tokens = (bucket.tokens + elapsed * rl.rate).min(rl.burst);
    bucket.last = now;

    if bucket.tokens >= cost {
        bucket.tokens -= cost;
        1
    } else {
        0
    }
}

/// Remove the bucket for `key`, resetting its rate-limit state.
///
/// # Safety
/// `ptr` and `key` must be valid pointers.
#[no_mangle]
pub unsafe extern "C" fn rivex_rate_limiter_reset(
    ptr: *mut FfiRateLimiter,
    key: *const c_char,
) {
    if ptr.is_null() { return; }
    let rl = &*ptr;
    if let Ok(s) = CStr::from_ptr(key).to_str() {
        rl.buckets.remove(s);
    }
}

/// Clear all buckets in the rate limiter.
///
/// # Safety
/// `ptr` must be a valid pointer.
#[no_mangle]
pub unsafe extern "C" fn rivex_rate_limiter_clear(ptr: *mut FfiRateLimiter) {
    if ptr.is_null() { return; }
    let rl = &*ptr;
    rl.buckets.clear();
}

/// Return the current remaining token count for `key`.
///
/// # Safety
/// `ptr` and `key` must be valid pointers.
#[no_mangle]
pub unsafe extern "C" fn rivex_rate_limiter_remaining(
    ptr: *mut FfiRateLimiter,
    key: *const c_char,
) -> f64 {
    if ptr.is_null() { return 0.0; }
    let rl = &*ptr;
    let key = match CStr::from_ptr(key).to_str() {
        Ok(s) => s,
        Err(_) => return 0.0,
    };
    let now = std::time::Instant::now();
    match rl.buckets.get(key) {
        Some(entry) => {
            let elapsed = now.duration_since(entry.last).as_secs_f64();
            (entry.tokens + elapsed * rl.rate).min(rl.burst)
        }
        None => rl.burst,
    }
}

// ===================================================================
// IP / CIDR — stateless helpers
// ===================================================================

/// Check if an IP address is within a CIDR range.
///
/// Returns 1 if the IP is contained, 0 otherwise.
///
/// # Safety
/// `ip` and `cidr` must be valid null-terminated UTF-8 strings.
#[no_mangle]
pub extern "C" fn rivex_ip_in_cidr(ip: *const c_char, cidr: *const c_char) -> i32 {
    let ip_str = unsafe { CStr::from_ptr(ip) }.to_str().unwrap_or("");
    let cidr_str = unsafe { CStr::from_ptr(cidr) }.to_str().unwrap_or("");
    let addr: std::net::IpAddr = match ip_str.parse() {
        Ok(a) => a,
        Err(_) => return 0,
    };
    let network: ipnet::IpNet = match cidr_str.parse() {
        Ok(n) => n,
        Err(_) => return 0,
    };
    if network.contains(&addr) { 1 } else { 0 }
}

/// Check if an IP is a private/reserved address.
///
/// Returns 1 if private, 0 otherwise.
///
/// # Safety
/// `ip` must be a valid null-terminated UTF-8 string.
#[no_mangle]
pub extern "C" fn rivex_is_private_ip(ip: *const c_char) -> i32 {
    let ip_str = unsafe { CStr::from_ptr(ip) }.to_str().unwrap_or("");
    let addr: std::net::IpAddr = match ip_str.parse() {
        Ok(a) => a,
        Err(_) => return 0,
    };
    let is_private = match addr {
        std::net::IpAddr::V4(v4) => {
            v4.is_private() || v4.is_loopback() || v4.is_link_local() || v4.is_unspecified()
        }
        std::net::IpAddr::V6(v6) => v6.is_loopback() || v6.is_unspecified(),
    };
    if is_private { 1 } else { 0 }
}

// ===================================================================
// ETag generation
// ===================================================================

/// Generate a CRC32-based ETag for the given data.
///
/// Returns a quoted hex string (e.g. `"aabbccdd"`).
/// Caller must free the result with [`rivex_free_string`].
///
/// # Safety
/// `data` must point to at least `len` bytes (or be null for empty input).
#[no_mangle]
pub extern "C" fn rivex_etag_crc32(data: *const u8, len: usize) -> *mut c_char {
    let slice = if data.is_null() || len == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(data, len) }
    };
    let checksum = crc32fast::hash(slice);
    let s = format!("\"{}\"", format!("{:08x}", checksum));
    match CString::new(s) {
        Ok(cs) => cs.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Generate an xxHash64-based ETag for the given data.
///
/// Returns a quoted hex string (e.g. `"0011223344556677"`).
/// Caller must free the result with [`rivex_free_string`].
///
/// # Safety
/// `data` must point to at least `len` bytes (or be null for empty input).
#[no_mangle]
pub extern "C" fn rivex_etag_xxhash(data: *const u8, len: usize) -> *mut c_char {
    let slice = if data.is_null() || len == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(data, len) }
    };
    let hash = xxhash_rust::xxh3::xxh3_64(slice);
    let s = format!("\"{}\"", format!("{:016x}", hash));
    match CString::new(s) {
        Ok(cs) => cs.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

// ===================================================================
// ETag weak + match
// ===================================================================

/// Generate a weak CRC32-based ETag: W/"<hex>".
///
/// Caller must free the result with [`rivex_free_string`].
#[no_mangle]
pub extern "C" fn rivex_etag_weak(data: *const u8, len: usize) -> *mut c_char {
    let slice = if data.is_null() || len == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(data, len) }
    };
    let checksum = crc32fast::hash(slice);
    let s = format!("W/\"{:08x}\"", checksum);
    match CString::new(s) {
        Ok(cs) => cs.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Compare two ETags (RFC 7232).
///
/// `strong` — 1 for strong comparison, 0 for weak.
/// Returns 1 if they match, 0 if not.
#[no_mangle]
pub extern "C" fn rivex_etag_match(
    etag1: *const c_char,
    etag2: *const c_char,
    strong: i32,
) -> i32 {
    let e1 = if etag1.is_null() { return 0; } else { unsafe { CStr::from_ptr(etag1) }.to_str().unwrap_or("") };
    let e2 = if etag2.is_null() { return 0; } else { unsafe { CStr::from_ptr(etag2) }.to_str().unwrap_or("") };
    if strong != 0 {
        if e1.starts_with("W/") || e2.starts_with("W/") { return 0; }
        if e1 == e2 { 1 } else { 0 }
    } else {
        let t1 = e1.strip_prefix("W/").unwrap_or(e1);
        let t2 = e2.strip_prefix("W/").unwrap_or(e2);
        if t1 == t2 { 1 } else { 0 }
    }
}

/// Parse a CIDR string and return JSON with network, prefix_len, first, last, is_ipv6.
///
/// Caller must free the result with [`rivex_free_string`].
#[no_mangle]
pub extern "C" fn rivex_parse_cidr(cidr: *const c_char) -> *mut c_char {
    let cidr_str = if cidr.is_null() { return std::ptr::null_mut(); } else { unsafe { CStr::from_ptr(cidr) }.to_str().unwrap_or("") };
    let network: ipnet::IpNet = match cidr_str.parse() {
        Ok(n) => n,
        Err(_) => return std::ptr::null_mut(),
    };
    let json = match network {
        ipnet::IpNet::V4(v4) => serde_json::json!({
            "network": v4.network().to_string(),
            "prefix_len": v4.prefix_len(),
            "first": v4.network().to_string(),
            "last": v4.broadcast().to_string(),
            "is_ipv6": false,
        }),
        ipnet::IpNet::V6(v6) => serde_json::json!({
            "network": v6.network().to_string(),
            "prefix_len": v6.prefix_len(),
            "first": v6.network().to_string(),
            "last": (v6.network().segments().iter().enumerate().map(|(i, _)| {
                let mask_bits = if (i * 16) < v6.prefix_len() as usize {
                    16usize.min(v6.prefix_len() as usize - i * 16)
                } else { 0 };
                let seg = v6.network().segments()[i];
                if mask_bits >= 16 { seg } else { seg | (0xFFFFu16 >> mask_bits) }
            }).map(|s| format!("{:x}", s)).collect::<Vec<_>>().join(":")),
            "is_ipv6": true,
        }),
    };
    match CString::new(serde_json::to_string(&json).unwrap_or_default()) {
        Ok(cs) => cs.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

// ===================================================================
// Body Hash / Webhook signing
// ===================================================================

/// Compute SHA-256 hex digest of body data.
///
/// Caller must free the result with [`rivex_free_string`].
///
/// # Safety
/// `data` must point to at least `len` bytes (or be null for empty input).
#[no_mangle]
pub extern "C" fn rivex_body_sha256(data: *const u8, len: usize) -> *mut c_char {
    use sha2::Digest;
    let slice = if data.is_null() || len == 0 { &[] } else { unsafe { std::slice::from_raw_parts(data, len) } };
    let hash = sha2::Sha256::digest(slice);
    let hex = hash.iter().map(|b| format!("{:02x}", b)).collect::<String>();
    match CString::new(hex) {
        Ok(cs) => cs.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Compute a webhook signature: `sha256=<HMAC-SHA256 hex>`.
///
/// Caller must free the result with [`rivex_free_string`].
///
/// # Safety
/// `secret` and `body` must point to at least their respective `len` bytes.
#[no_mangle]
pub extern "C" fn rivex_webhook_sign(
    secret: *const u8, secret_len: usize,
    body: *const u8, body_len: usize,
) -> *mut c_char {
    use hmac::{Hmac, Mac};
    type HmacSha256 = Hmac<sha2::Sha256>;
    let key = if secret.is_null() || secret_len == 0 { &[] as &[u8] } else { unsafe { std::slice::from_raw_parts(secret, secret_len) } };
    let data = if body.is_null() || body_len == 0 { &[] as &[u8] } else { unsafe { std::slice::from_raw_parts(body, body_len) } };
    let mut mac = <HmacSha256 as Mac>::new_from_slice(key).expect("HMAC key");
    mac.update(data);
    let result = mac.finalize().into_bytes();
    let hex = result.iter().map(|b| format!("{:02x}", b)).collect::<String>();
    let s = format!("sha256={}", hex);
    match CString::new(s) {
        Ok(cs) => cs.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Verify a webhook signature using constant-time comparison.
///
/// `signature` is a null-terminated string, optionally prefixed with `sha256=`.
/// Returns 1 if valid, 0 otherwise.
///
// ===================================================================
// Content Negotiation — JSON-based variant
// ===================================================================

/// Select the best content type from `available_json` (a JSON array of strings)
/// given an HTTP `Accept` header.
///
/// Returns the best match as a heap-allocated C string, or null if no match.
/// Caller must free the result with [`rivex_free_string`].
///
/// # Safety
/// `accept_header` and `available_json` must be valid null-terminated UTF-8 strings.
#[no_mangle]
pub extern "C" fn rivex_negotiate_content_type(
    accept_header: *const c_char,
    available_json: *const c_char,
) -> *mut c_char {
    let header = unsafe { CStr::from_ptr(accept_header) }.to_str().unwrap_or("");
    let avail_str = unsafe { CStr::from_ptr(available_json) }.to_str().unwrap_or("[]");
    let available: Vec<String> = serde_json::from_str(avail_str).unwrap_or_default();

    // Parse accept header
    let mut accepted: Vec<(String, f64)> = header
        .split(',')
        .filter_map(|part| {
            let part = part.trim();
            if part.is_empty() { return None; }
            let (media, params) = part.split_once(';').unwrap_or((part, ""));
            let media = media.trim().to_lowercase();
            let quality = params.split(';')
                .find_map(|p| p.trim().strip_prefix("q=")?.trim().parse::<f64>().ok())
                .unwrap_or(1.0);
            Some((media, quality))
        })
        .collect();
    accepted.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    for (accepted_type, q) in &accepted {
        if *q <= 0.0 { continue; }
        for avail in &available {
            let avail_lower = avail.to_lowercase();
            if accepted_type == &avail_lower || accepted_type == "*/*" {
                return CString::new(avail.as_str()).map(|c| c.into_raw()).unwrap_or(std::ptr::null_mut());
            }
            if accepted_type.ends_with("/*") {
                let prefix = &accepted_type[..accepted_type.len() - 1];
                if avail_lower.starts_with(prefix) {
                    return CString::new(avail.as_str()).map(|c| c.into_raw()).unwrap_or(std::ptr::null_mut());
                }
            }
        }
    }
    std::ptr::null_mut() // no match
}

// ===================================================================
// Serialization (serde_ext)
// ===================================================================

/// Parse a YAML string into a JSON string.
/// Returns a heap-allocated C string. Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_yaml_parse(yaml: *const c_char) -> *mut c_char {
    if yaml.is_null() { return ptr::null_mut(); }
    let s = match CStr::from_ptr(yaml).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let value: serde_json::Value = match serde_yaml::from_str(s) {
        Ok(v) => v,
        Err(_) => return ptr::null_mut(),
    };
    match serde_json::to_string(&value) {
        Ok(j) => CString::new(j).unwrap_or_default().into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

/// Dump a JSON string as YAML.
/// Returns a heap-allocated C string. Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_yaml_dump(json: *const c_char) -> *mut c_char {
    if json.is_null() { return ptr::null_mut(); }
    let s = match CStr::from_ptr(json).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let value: serde_json::Value = match serde_json::from_str(s) {
        Ok(v) => v,
        Err(_) => return ptr::null_mut(),
    };
    match serde_yaml::to_string(&value) {
        Ok(y) => CString::new(y).unwrap_or_default().into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

/// Parse a TOML string into a JSON string.
/// Returns a heap-allocated C string. Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_toml_parse(input: *const c_char) -> *mut c_char {
    if input.is_null() { return ptr::null_mut(); }
    let s = match CStr::from_ptr(input).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let value: toml::Value = match s.parse() {
        Ok(v) => v,
        Err(_) => return ptr::null_mut(),
    };
    // Convert toml::Value -> serde_json::Value via serialization round-trip
    let json_val: serde_json::Value = match serde_json::to_value(&value) {
        Ok(v) => v,
        Err(_) => return ptr::null_mut(),
    };
    match serde_json::to_string(&json_val) {
        Ok(j) => CString::new(j).unwrap_or_default().into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

/// Dump a JSON string as TOML.
/// Returns a heap-allocated C string. Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_toml_dump(json: *const c_char) -> *mut c_char {
    if json.is_null() { return ptr::null_mut(); }
    let s = match CStr::from_ptr(json).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let value: toml::Value = match serde_json::from_str(s) {
        Ok(v) => v,
        Err(_) => return ptr::null_mut(),
    };
    match toml::to_string(&value) {
        Ok(t) => CString::new(t).unwrap_or_default().into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

/// Parse a CSV string into a JSON array-of-arrays string.
/// Returns a heap-allocated C string. Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_csv_parse(input: *const c_char) -> *mut c_char {
    if input.is_null() { return ptr::null_mut(); }
    let s = match CStr::from_ptr(input).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(false)
        .from_reader(s.as_bytes());
    let mut rows: Vec<Vec<String>> = Vec::new();
    for result in rdr.records() {
        match result {
            Ok(record) => rows.push(record.iter().map(|f| f.to_string()).collect()),
            Err(_) => return ptr::null_mut(),
        }
    }
    match serde_json::to_string(&rows) {
        Ok(j) => CString::new(j).unwrap_or_default().into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

/// Dump a JSON array-of-arrays as CSV.
/// Returns a heap-allocated C string. Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_csv_dump(json: *const c_char) -> *mut c_char {
    if json.is_null() { return ptr::null_mut(); }
    let s = match CStr::from_ptr(json).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let rows: Vec<Vec<String>> = match serde_json::from_str(s) {
        Ok(v) => v,
        Err(_) => return ptr::null_mut(),
    };
    let mut wtr = csv::Writer::from_writer(Vec::new());
    for row in &rows {
        if wtr.write_record(row).is_err() {
            return ptr::null_mut();
        }
    }
    if wtr.flush().is_err() {
        return ptr::null_mut();
    }
    match wtr.into_inner() {
        Ok(buf) => {
            let csv_str = String::from_utf8_lossy(&buf).into_owned();
            CString::new(csv_str).unwrap_or_default().into_raw()
        }
        Err(_) => ptr::null_mut(),
    }
}

// ===================================================================
// Compression
// ===================================================================

/// Gzip compress. Returns heap-allocated bytes. Free with rivex_bytes_free.
#[no_mangle]
pub unsafe extern "C" fn rivex_gzip_compress(
    data: *const u8, len: usize, out_len: *mut usize,
) -> *mut u8 {
    if data.is_null() || out_len.is_null() { return ptr::null_mut(); }
    let slice = std::slice::from_raw_parts(data, len);
    use flate2::write::GzEncoder;
    use flate2::Compression;
    use std::io::Write;
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    if encoder.write_all(slice).is_err() { return ptr::null_mut(); }
    match encoder.finish() {
        Ok(buf) => {
            *out_len = buf.len();
            let boxed = buf.into_boxed_slice();
            Box::into_raw(boxed) as *mut u8
        }
        Err(_) => ptr::null_mut(),
    }
}

/// Gzip decompress. Returns heap-allocated bytes. Free with rivex_bytes_free.
#[no_mangle]
pub unsafe extern "C" fn rivex_gzip_decompress(
    data: *const u8, len: usize, out_len: *mut usize,
) -> *mut u8 {
    if data.is_null() || out_len.is_null() { return ptr::null_mut(); }
    let slice = std::slice::from_raw_parts(data, len);
    use flate2::read::GzDecoder;
    use std::io::Read;
    let mut decoder = GzDecoder::new(slice);
    let mut buf = Vec::new();
    if decoder.read_to_end(&mut buf).is_err() { return ptr::null_mut(); }
    *out_len = buf.len();
    let boxed = buf.into_boxed_slice();
    Box::into_raw(boxed) as *mut u8
}

/// Brotli compress. Returns heap-allocated bytes. Free with rivex_bytes_free.
#[no_mangle]
pub unsafe extern "C" fn rivex_brotli_compress(
    data: *const u8, len: usize, out_len: *mut usize,
) -> *mut u8 {
    if data.is_null() || out_len.is_null() { return ptr::null_mut(); }
    let slice = std::slice::from_raw_parts(data, len);
    let mut buf = Vec::new();
    {
        let mut encoder = brotli::CompressorWriter::new(&mut buf, 4096, 6, 22);
        use std::io::Write;
        if encoder.write_all(slice).is_err() { return ptr::null_mut(); }
    }
    *out_len = buf.len();
    let boxed = buf.into_boxed_slice();
    Box::into_raw(boxed) as *mut u8
}

/// Brotli decompress. Returns heap-allocated bytes. Free with rivex_bytes_free.
#[no_mangle]
pub unsafe extern "C" fn rivex_brotli_decompress(
    data: *const u8, len: usize, out_len: *mut usize,
) -> *mut u8 {
    if data.is_null() || out_len.is_null() { return ptr::null_mut(); }
    let slice = std::slice::from_raw_parts(data, len);
    let mut buf = Vec::new();
    let mut decoder = brotli::Decompressor::new(slice, 4096);
    use std::io::Read;
    if decoder.read_to_end(&mut buf).is_err() { return ptr::null_mut(); }
    *out_len = buf.len();
    let boxed = buf.into_boxed_slice();
    Box::into_raw(boxed) as *mut u8
}

/// Zstd compress. Returns heap-allocated bytes. Free with rivex_bytes_free.
#[no_mangle]
pub unsafe extern "C" fn rivex_zstd_compress(
    data: *const u8, len: usize, out_len: *mut usize,
) -> *mut u8 {
    if data.is_null() || out_len.is_null() { return ptr::null_mut(); }
    let slice = std::slice::from_raw_parts(data, len);
    match zstd::encode_all(slice, 3) {
        Ok(buf) => {
            *out_len = buf.len();
            let boxed = buf.into_boxed_slice();
            Box::into_raw(boxed) as *mut u8
        }
        Err(_) => ptr::null_mut(),
    }
}

/// Zstd decompress. Returns heap-allocated bytes. Free with rivex_bytes_free.
#[no_mangle]
pub unsafe extern "C" fn rivex_zstd_decompress(
    data: *const u8, len: usize, out_len: *mut usize,
) -> *mut u8 {
    if data.is_null() || out_len.is_null() { return ptr::null_mut(); }
    let slice = std::slice::from_raw_parts(data, len);
    match zstd::decode_all(slice) {
        Ok(buf) => {
            *out_len = buf.len();
            let boxed = buf.into_boxed_slice();
            Box::into_raw(boxed) as *mut u8
        }
        Err(_) => ptr::null_mut(),
    }
}

/// LZ4 compress. Returns heap-allocated bytes. Free with rivex_bytes_free.
#[no_mangle]
pub unsafe extern "C" fn rivex_lz4_compress(
    data: *const u8, len: usize, out_len: *mut usize,
) -> *mut u8 {
    if data.is_null() || out_len.is_null() { return ptr::null_mut(); }
    let slice = std::slice::from_raw_parts(data, len);
    let buf = lz4_flex::compress_prepend_size(slice);
    *out_len = buf.len();
    let boxed = buf.into_boxed_slice();
    Box::into_raw(boxed) as *mut u8
}

/// LZ4 decompress. Returns heap-allocated bytes. Free with rivex_bytes_free.
#[no_mangle]
pub unsafe extern "C" fn rivex_lz4_decompress(
    data: *const u8, len: usize, out_len: *mut usize,
) -> *mut u8 {
    if data.is_null() || out_len.is_null() { return ptr::null_mut(); }
    let slice = std::slice::from_raw_parts(data, len);
    match lz4_flex::decompress_size_prepended(slice) {
        Ok(buf) => {
            *out_len = buf.len();
            let boxed = buf.into_boxed_slice();
            Box::into_raw(boxed) as *mut u8
        }
        Err(_) => ptr::null_mut(),
    }
}

// ===================================================================
// Text utilities (text_ext)
// ===================================================================

/// Convert markdown to HTML. Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_markdown_to_html(md: *const c_char) -> *mut c_char {
    if md.is_null() { return ptr::null_mut(); }
    let s = match CStr::from_ptr(md).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    use pulldown_cmark::{Parser, html};
    let parser = Parser::new(s);
    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);
    CString::new(html_output).unwrap_or_default().into_raw()
}

/// Compute Levenshtein edit distance between two strings.
#[no_mangle]
pub unsafe extern "C" fn rivex_levenshtein_distance(
    a: *const c_char,
    b: *const c_char,
) -> usize {
    if a.is_null() || b.is_null() { return 0; }
    let a_str = match CStr::from_ptr(a).to_str() {
        Ok(s) => s,
        Err(_) => return 0,
    };
    let b_str = match CStr::from_ptr(b).to_str() {
        Ok(s) => s,
        Err(_) => return 0,
    };
    // Use simple DP approach
    let a_chars: Vec<char> = a_str.chars().collect();
    let b_chars: Vec<char> = b_str.chars().collect();
    let m = a_chars.len();
    let n = b_chars.len();
    let mut dp = vec![vec![0usize; n + 1]; m + 1];
    for i in 0..=m { dp[i][0] = i; }
    for j in 0..=n { dp[0][j] = j; }
    for i in 1..=m {
        for j in 1..=n {
            let cost = if a_chars[i-1] == b_chars[j-1] { 0 } else { 1 };
            dp[i][j] = (dp[i-1][j] + 1)
                .min(dp[i][j-1] + 1)
                .min(dp[i-1][j-1] + cost);
        }
    }
    dp[m][n]
}

/// Strip HTML tags, returning plain text. Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_strip_html_tags(html: *const c_char) -> *mut c_char {
    if html.is_null() { return ptr::null_mut(); }
    let s = match CStr::from_ptr(html).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    // Simple tag stripping
    let mut result = String::with_capacity(s.len());
    let mut in_tag = false;
    for ch in s.chars() {
        if ch == '<' { in_tag = true; continue; }
        if ch == '>' { in_tag = false; continue; }
        if !in_tag { result.push(ch); }
    }
    CString::new(result).unwrap_or_default().into_raw()
}

// ===================================================================
// Validation (validate_ext)
// ===================================================================

/// Luhn check for credit card numbers. Returns 1 if valid, 0 otherwise.
#[no_mangle]
pub unsafe extern "C" fn rivex_luhn_check(number: *const c_char) -> c_int {
    if number.is_null() { return 0; }
    let s = match CStr::from_ptr(number).to_str() {
        Ok(s) => s,
        Err(_) => return 0,
    };
    let digits: Vec<u32> = s.chars()
        .filter(|c| c.is_ascii_digit())
        .filter_map(|c| c.to_digit(10))
        .collect();
    if digits.len() < 2 { return 0; }
    let mut sum = 0u32;
    let parity = digits.len() % 2;
    for (i, &d) in digits.iter().enumerate() {
        if i % 2 == parity {
            let doubled = d * 2;
            sum += if doubled > 9 { doubled - 9 } else { doubled };
        } else {
            sum += d;
        }
    }
    if sum % 10 == 0 { 1 } else { 0 }
}

/// Validate an IBAN. Returns 1 if valid, 0 otherwise.
#[no_mangle]
pub unsafe extern "C" fn rivex_validate_iban(iban: *const c_char) -> c_int {
    if iban.is_null() { return 0; }
    let s = match CStr::from_ptr(iban).to_str() {
        Ok(s) => s,
        Err(_) => return 0,
    };
    let cleaned: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    if cleaned.len() < 4 { return 0; }
    // Move first 4 chars to end
    let rearranged = format!("{}{}", &cleaned[4..], &cleaned[..4]);
    // Convert letters to numbers (A=10, B=11, ...)
    let mut numeric = String::new();
    for ch in rearranged.chars() {
        if ch.is_ascii_digit() {
            numeric.push(ch);
        } else if ch.is_ascii_alphabetic() {
            let val = ch.to_ascii_uppercase() as u32 - 'A' as u32 + 10;
            numeric.push_str(&val.to_string());
        } else {
            return 0;
        }
    }
    // Mod 97 using string-based division
    let mut remainder = 0u64;
    for ch in numeric.chars() {
        let digit = ch.to_digit(10).unwrap_or(0) as u64;
        remainder = (remainder * 10 + digit) % 97;
    }
    if remainder == 1 { 1 } else { 0 }
}

/// Sanitize HTML, removing dangerous tags/attributes. Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_sanitize_html(html: *const c_char) -> *mut c_char {
    if html.is_null() { return ptr::null_mut(); }
    let s = match CStr::from_ptr(html).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let clean = ammonia::clean(s);
    CString::new(clean).unwrap_or_default().into_raw()
}

// ===================================================================
// Encoding (encoding_ext) — JWT is already defined above
// ===================================================================

/// Parse a Cookie header string into a JSON object. Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_parse_cookies(header: *const c_char) -> *mut c_char {
    if header.is_null() { return ptr::null_mut(); }
    let s = match CStr::from_ptr(header).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let mut map = serde_json::Map::new();
    for pair in s.split(';') {
        let pair = pair.trim();
        if let Some((k, v)) = pair.split_once('=') {
            map.insert(k.trim().to_string(), serde_json::Value::String(v.trim().to_string()));
        }
    }
    let json = serde_json::Value::Object(map);
    match serde_json::to_string(&json) {
        Ok(j) => CString::new(j).unwrap_or_default().into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

// rivex_build_set_cookie already defined above — no duplicate needed.
// rivex_jwt_encode and rivex_jwt_decode already defined above.

// ===================================================================
// Datetime (datetime_ext)
// ===================================================================

/// Get next cron execution time as ISO 8601 string.
/// Returns NULL on invalid cron expression. Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_cron_next(expr: *const c_char) -> *mut c_char {
    if expr.is_null() { return ptr::null_mut(); }
    let s = match CStr::from_ptr(expr).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let cron = match croner::Cron::new(s).parse() {
        Ok(c) => c,
        Err(_) => return ptr::null_mut(),
    };
    let now = chrono::Utc::now();
    match cron.find_next_occurrence(&now, false) {
        Ok(next) => {
            let iso = next.to_rfc3339();
            CString::new(iso).unwrap_or_default().into_raw()
        }
        Err(_) => ptr::null_mut(),
    }
}

/// Validate a cron expression. Returns 1 if valid, 0 otherwise.
#[no_mangle]
pub unsafe extern "C" fn rivex_cron_validate(expr: *const c_char) -> c_int {
    if expr.is_null() { return 0; }
    let s = match CStr::from_ptr(expr).to_str() {
        Ok(s) => s,
        Err(_) => return 0,
    };
    if croner::Cron::new(s).parse().is_ok() { 1 } else { 0 }
}

/// Convert a datetime from one timezone to another. Returns ISO 8601 string.
/// `datetime_iso` is an ISO 8601 datetime string (UTC assumed if no offset).
/// `from_tz` and `to_tz` are IANA timezone names (e.g. "America/New_York").
/// Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_convert_timezone(
    datetime_iso: *const c_char,
    from_tz: *const c_char,
    to_tz: *const c_char,
) -> *mut c_char {
    if datetime_iso.is_null() || from_tz.is_null() || to_tz.is_null() {
        return ptr::null_mut();
    }
    let dt_str = match CStr::from_ptr(datetime_iso).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let from_str = match CStr::from_ptr(from_tz).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let to_str = match CStr::from_ptr(to_tz).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let from: chrono_tz::Tz = match from_str.parse() {
        Ok(tz) => tz,
        Err(_) => return ptr::null_mut(),
    };
    let to: chrono_tz::Tz = match to_str.parse() {
        Ok(tz) => tz,
        Err(_) => return ptr::null_mut(),
    };
    // Parse the naive datetime
    let naive = match chrono::NaiveDateTime::parse_from_str(dt_str, "%Y-%m-%dT%H:%M:%S") {
        Ok(n) => n,
        Err(_) => {
            // Try with fractional seconds
            match chrono::NaiveDateTime::parse_from_str(dt_str, "%Y-%m-%dT%H:%M:%S%.f") {
                Ok(n) => n,
                Err(_) => {
                    // Try parsing as full RFC 3339 and just use the naive part
                    match chrono::DateTime::parse_from_rfc3339(dt_str) {
                        Ok(dt) => dt.naive_utc(),
                        Err(_) => return ptr::null_mut(),
                    }
                }
            }
        }
    };
    use chrono::TimeZone;
    let from_dt = match from.from_local_datetime(&naive).single() {
        Some(dt) => dt,
        None => return ptr::null_mut(),
    };
    let to_dt = from_dt.with_timezone(&to);
    let iso = to_dt.to_rfc3339();
    CString::new(iso).unwrap_or_default().into_raw()
}

// ===================================================================
// Data Structures (opaque FFI types)
// ===================================================================

// ── Bloom Filter ──────────────────────────────────────────────────

/// Opaque Bloom filter handle.
struct FfiBloomFilter {
    bits: Vec<bool>,
    num_hashes: usize,
    len: usize,
}

impl FfiBloomFilter {
    fn new(capacity: usize, fpr: f64) -> Self {
        let fpr = if fpr <= 0.0 || fpr >= 1.0 { 0.01 } else { fpr };
        let num_bits = (-(capacity as f64) * fpr.ln() / (2.0_f64.ln().powi(2))).ceil() as usize;
        let num_bits = num_bits.max(64);
        let num_hashes = ((num_bits as f64 / capacity as f64) * 2.0_f64.ln()).ceil() as usize;
        let num_hashes = num_hashes.max(1);
        FfiBloomFilter {
            bits: vec![false; num_bits],
            num_hashes,
            len: 0,
        }
    }

    fn hash_indices(&self, item: &str) -> Vec<usize> {
        use std::hash::{Hash, Hasher};
        use std::collections::hash_map::DefaultHasher;
        let mut h1 = DefaultHasher::new();
        item.hash(&mut h1);
        let hash1 = h1.finish();
        let mut h2 = DefaultHasher::new();
        (item, 0xDEADBEEFu64).hash(&mut h2);
        let hash2 = h2.finish();
        let m = self.bits.len() as u64;
        (0..self.num_hashes)
            .map(|i| (hash1.wrapping_add((i as u64).wrapping_mul(hash2)) % m) as usize)
            .collect()
    }

    fn add(&mut self, item: &str) {
        for idx in self.hash_indices(item) {
            self.bits[idx] = true;
        }
        self.len += 1;
    }

    fn contains(&self, item: &str) -> bool {
        self.hash_indices(item).iter().all(|&idx| self.bits[idx])
    }

    fn clear(&mut self) {
        for b in self.bits.iter_mut() { *b = false; }
        self.len = 0;
    }
}

/// Create a new Bloom filter.
#[no_mangle]
pub extern "C" fn rivex_bloom_filter_new(capacity: usize, fpr: f64) -> *mut FfiBloomFilter {
    Box::into_raw(Box::new(FfiBloomFilter::new(capacity, fpr)))
}

/// Free a Bloom filter.
#[no_mangle]
pub unsafe extern "C" fn rivex_bloom_filter_free(ptr: *mut FfiBloomFilter) {
    if !ptr.is_null() { drop(Box::from_raw(ptr)); }
}

/// Add an item to the Bloom filter.
#[no_mangle]
pub unsafe extern "C" fn rivex_bloom_filter_add(ptr: *mut FfiBloomFilter, item: *const c_char) {
    if ptr.is_null() || item.is_null() { return; }
    let s = match CStr::from_ptr(item).to_str() {
        Ok(s) => s,
        Err(_) => return,
    };
    (*ptr).add(s);
}

/// Check if an item might be in the Bloom filter. Returns 1 (probably yes) or 0 (definitely no).
#[no_mangle]
pub unsafe extern "C" fn rivex_bloom_filter_contains(ptr: *mut FfiBloomFilter, item: *const c_char) -> c_int {
    if ptr.is_null() || item.is_null() { return 0; }
    let s = match CStr::from_ptr(item).to_str() {
        Ok(s) => s,
        Err(_) => return 0,
    };
    if (*ptr).contains(s) { 1 } else { 0 }
}

/// Clear all items from the Bloom filter.
#[no_mangle]
pub unsafe extern "C" fn rivex_bloom_filter_clear(ptr: *mut FfiBloomFilter) {
    if !ptr.is_null() { (*ptr).clear(); }
}

/// Return the number of items added to the Bloom filter.
#[no_mangle]
pub unsafe extern "C" fn rivex_bloom_filter_len(ptr: *mut FfiBloomFilter) -> usize {
    if ptr.is_null() { return 0; }
    (*ptr).len
}

// ── HyperLogLog ──────────────────────────────────────────────────

/// Opaque HyperLogLog handle.
struct FfiHyperLogLog {
    registers: Vec<u8>,
    p: u8, // precision (log2 of register count)
}

impl FfiHyperLogLog {
    fn new(precision: u8) -> Self {
        let p = precision.clamp(4, 16);
        let m = 1usize << p;
        FfiHyperLogLog {
            registers: vec![0u8; m],
            p,
        }
    }

    fn add(&mut self, item: &str) {
        use std::hash::{Hash, Hasher};
        use std::collections::hash_map::DefaultHasher;
        let mut hasher = DefaultHasher::new();
        item.hash(&mut hasher);
        let hash = hasher.finish();
        let m = self.registers.len();
        let idx = (hash as usize) & (m - 1);
        let w = hash >> self.p;
        let rho = if w == 0 { (64 - self.p) as u8 } else { (w.leading_zeros() + 1) as u8 };
        if rho > self.registers[idx] {
            self.registers[idx] = rho;
        }
    }

    fn count(&self) -> u64 {
        let m = self.registers.len() as f64;
        let alpha = match self.registers.len() {
            16 => 0.673,
            32 => 0.697,
            64 => 0.709,
            _ => 0.7213 / (1.0 + 1.079 / m),
        };
        let raw: f64 = self.registers.iter()
            .map(|&r| 2.0_f64.powi(-(r as i32)))
            .sum();
        let estimate = alpha * m * m / raw;
        estimate as u64
    }

    fn clear(&mut self) {
        for r in self.registers.iter_mut() { *r = 0; }
    }
}

/// Create a new HyperLogLog with given precision (4-16, default 14).
#[no_mangle]
pub extern "C" fn rivex_hyperloglog_new(precision: u8) -> *mut FfiHyperLogLog {
    Box::into_raw(Box::new(FfiHyperLogLog::new(precision)))
}

/// Free a HyperLogLog.
#[no_mangle]
pub unsafe extern "C" fn rivex_hyperloglog_free(ptr: *mut FfiHyperLogLog) {
    if !ptr.is_null() { drop(Box::from_raw(ptr)); }
}

/// Add an item to the HyperLogLog.
#[no_mangle]
pub unsafe extern "C" fn rivex_hyperloglog_add(ptr: *mut FfiHyperLogLog, item: *const c_char) {
    if ptr.is_null() || item.is_null() { return; }
    let s = match CStr::from_ptr(item).to_str() {
        Ok(s) => s,
        Err(_) => return,
    };
    (*ptr).add(s);
}

/// Get the estimated cardinality.
#[no_mangle]
pub unsafe extern "C" fn rivex_hyperloglog_count(ptr: *mut FfiHyperLogLog) -> u64 {
    if ptr.is_null() { return 0; }
    (*ptr).count()
}

/// Clear the HyperLogLog.
#[no_mangle]
pub unsafe extern "C" fn rivex_hyperloglog_clear(ptr: *mut FfiHyperLogLog) {
    if !ptr.is_null() { (*ptr).clear(); }
}

// ===================================================================
// File/IO — checksums
// ===================================================================

/// Compute MD5 hex digest. Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_checksum_md5(data: *const u8, len: usize) -> *mut c_char {
    if data.is_null() { return ptr::null_mut(); }
    let slice = std::slice::from_raw_parts(data, len);
    use md5::Digest as Md5Digest;
    let digest = md5::Md5::digest(slice);
    let hex = hex_encode_bytes(&digest);
    CString::new(hex).unwrap_or_default().into_raw()
}

/// Compute SHA-256 hex digest (file/IO variant). Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_checksum_sha256(data: *const u8, len: usize) -> *mut c_char {
    // Reuse the existing SHA-256 implementation
    rivex_sha256(data, len)
}

/// Compute CRC32 hex digest. Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_checksum_crc32(data: *const u8, len: usize) -> *mut c_char {
    if data.is_null() { return ptr::null_mut(); }
    let slice = std::slice::from_raw_parts(data, len);
    let crc = crc32fast::hash(slice);
    let hex = format!("{:08x}", crc);
    CString::new(hex).unwrap_or_default().into_raw()
}

// ===================================================================
// File/IO — zip create / extract
// ===================================================================

/// Create a zip archive from files. Takes a JSON array of {path, data_b64} objects.
/// Returns zip bytes. Free with rivex_bytes_free.
#[no_mangle]
pub unsafe extern "C" fn rivex_zip_create(
    entries_json: *const c_char,
    out_len: *mut usize,
) -> *mut u8 {
    if entries_json.is_null() || out_len.is_null() { return ptr::null_mut(); }
    let s = match CStr::from_ptr(entries_json).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };

    #[derive(serde::Deserialize)]
    struct ZipEntry {
        path: String,
        data_b64: String,
    }

    let entries: Vec<ZipEntry> = match serde_json::from_str(s) {
        Ok(v) => v,
        Err(_) => return ptr::null_mut(),
    };

    use base64ct::Encoding;
    use std::io::Write;

    let buf = Vec::new();
    let cursor = std::io::Cursor::new(buf);
    let mut zip_writer = match zip::ZipWriter::new(cursor) {
        w => w,
    };

    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);

    for entry in &entries {
        if zip_writer.start_file(&entry.path, options).is_err() {
            return ptr::null_mut();
        }
        let data = match base64ct::Base64::decode_vec(&entry.data_b64) {
            Ok(d) => d,
            Err(_) => return ptr::null_mut(),
        };
        if zip_writer.write_all(&data).is_err() {
            return ptr::null_mut();
        }
    }

    match zip_writer.finish() {
        Ok(cursor) => {
            let result = cursor.into_inner();
            *out_len = result.len();
            let boxed = result.into_boxed_slice();
            Box::into_raw(boxed) as *mut u8
        }
        Err(_) => ptr::null_mut(),
    }
}

/// Extract a zip archive. Returns a JSON array of {path, data_b64} objects.
/// Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_zip_extract(
    data: *const u8,
    len: usize,
) -> *mut c_char {
    if data.is_null() { return ptr::null_mut(); }
    let slice = std::slice::from_raw_parts(data, len);

    use std::io::Read;

    let cursor = std::io::Cursor::new(slice);
    let mut archive = match zip::ZipArchive::new(cursor) {
        Ok(a) => a,
        Err(_) => return ptr::null_mut(),
    };

    #[derive(serde::Serialize)]
    struct ZipEntry {
        path: String,
        data_b64: String,
    }

    let mut entries = Vec::new();
    for i in 0..archive.len() {
        let mut file = match archive.by_index(i) {
            Ok(f) => f,
            Err(_) => continue,
        };
        if file.is_dir() { continue; }
        let mut buf = Vec::new();
        if file.read_to_end(&mut buf).is_err() { continue; }
        use base64ct::Encoding;
        entries.push(ZipEntry {
            path: file.name().to_string(),
            data_b64: base64ct::Base64::encode_string(&buf),
        });
    }

    match serde_json::to_string(&entries) {
        Ok(j) => CString::new(j).unwrap_or_default().into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

// ===================================================================
// Serialization — MessagePack
// ===================================================================

/// Encode a JSON string as MessagePack bytes. Free with rivex_bytes_free.
#[no_mangle]
pub unsafe extern "C" fn rivex_msgpack_encode(
    json: *const c_char, out_len: *mut usize,
) -> *mut u8 {
    if json.is_null() || out_len.is_null() { return ptr::null_mut(); }
    let s = match CStr::from_ptr(json).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let value: serde_json::Value = match serde_json::from_str(s) {
        Ok(v) => v,
        Err(_) => return ptr::null_mut(),
    };
    match rmp_serde::to_vec(&value) {
        Ok(buf) => {
            *out_len = buf.len();
            let boxed = buf.into_boxed_slice();
            Box::into_raw(boxed) as *mut u8
        }
        Err(_) => ptr::null_mut(),
    }
}

/// Decode MessagePack bytes to a JSON string. Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_msgpack_decode(
    data: *const u8, len: usize,
) -> *mut c_char {
    if data.is_null() { return ptr::null_mut(); }
    let slice = std::slice::from_raw_parts(data, len);
    let value: serde_json::Value = match rmp_serde::from_slice(slice) {
        Ok(v) => v,
        Err(_) => return ptr::null_mut(),
    };
    match serde_json::to_string(&value) {
        Ok(j) => CString::new(j).unwrap_or_default().into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

// ===================================================================
// Serialization — XML
// ===================================================================

/// Convert XML to JSON string. Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_xml_to_json(xml: *const c_char) -> *mut c_char {
    if xml.is_null() { return ptr::null_mut(); }
    let s = match CStr::from_ptr(xml).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    // Simple XML→JSON: parse events and build a nested structure
    use quick_xml::Reader;
    let mut reader = Reader::from_str(s);
    let result = xml_node_to_json(&mut reader);
    match serde_json::to_string(&result) {
        Ok(j) => CString::new(j).unwrap_or_default().into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

fn xml_node_to_json(reader: &mut quick_xml::Reader<&[u8]>) -> serde_json::Value {
    use quick_xml::events::Event;
    let mut map = serde_json::Map::new();
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_string();
                let child = xml_node_to_json(reader);
                if let Some(existing) = map.remove(&tag) {
                    if let serde_json::Value::Array(mut arr) = existing {
                        arr.push(child);
                        map.insert(tag, serde_json::Value::Array(arr));
                    } else {
                        map.insert(tag, serde_json::Value::Array(vec![existing, child]));
                    }
                } else {
                    map.insert(tag, child);
                }
            }
            Ok(Event::Text(ref e)) => {
                let text = e.unescape().unwrap_or_default().to_string();
                let trimmed = text.trim().to_string();
                if !trimmed.is_empty() {
                    if map.is_empty() {
                        return serde_json::Value::String(trimmed);
                    }
                    map.insert("#text".to_string(), serde_json::Value::String(trimmed));
                }
            }
            Ok(Event::End(_)) | Ok(Event::Eof) => break,
            Ok(Event::Empty(ref e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_string();
                map.insert(tag, serde_json::Value::Null);
            }
            _ => {}
        }
        buf.clear();
    }
    if map.is_empty() {
        serde_json::Value::Null
    } else {
        serde_json::Value::Object(map)
    }
}

/// Convert JSON string to XML. Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_json_to_xml(json: *const c_char) -> *mut c_char {
    if json.is_null() { return ptr::null_mut(); }
    let s = match CStr::from_ptr(json).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let value: serde_json::Value = match serde_json::from_str(s) {
        Ok(v) => v,
        Err(_) => return ptr::null_mut(),
    };
    let mut xml = String::new();
    json_value_to_xml(&value, "root", &mut xml);
    CString::new(xml).unwrap_or_default().into_raw()
}

fn json_value_to_xml(value: &serde_json::Value, tag: &str, out: &mut String) {
    match value {
        serde_json::Value::Object(map) => {
            out.push_str(&format!("<{}>", tag));
            for (k, v) in map {
                if k == "#text" {
                    if let serde_json::Value::String(s) = v {
                        out.push_str(s);
                    }
                } else {
                    json_value_to_xml(v, k, out);
                }
            }
            out.push_str(&format!("</{}>", tag));
        }
        serde_json::Value::Array(arr) => {
            for item in arr {
                json_value_to_xml(item, tag, out);
            }
        }
        serde_json::Value::String(s) => {
            out.push_str(&format!("<{}>{}</{}>", tag, s, tag));
        }
        serde_json::Value::Number(n) => {
            out.push_str(&format!("<{}>{}</{}>", tag, n, tag));
        }
        serde_json::Value::Bool(b) => {
            out.push_str(&format!("<{}>{}</{}>", tag, b, tag));
        }
        serde_json::Value::Null => {
            out.push_str(&format!("<{}/>", tag));
        }
    }
}

// ===================================================================
// Text — template, diff, fuzzy, tokenize
// ===================================================================

/// Render a Mustache-style template with JSON variables. Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_render_template(
    template: *const c_char,
    vars_json: *const c_char,
) -> *mut c_char {
    if template.is_null() || vars_json.is_null() { return ptr::null_mut(); }
    let tmpl = match CStr::from_ptr(template).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let vars_str = match CStr::from_ptr(vars_json).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let vars: serde_json::Map<String, serde_json::Value> = match serde_json::from_str(vars_str) {
        Ok(v) => v,
        Err(_) => return ptr::null_mut(),
    };
    let mut result = tmpl.to_string();
    for (key, val) in &vars {
        let replacement = match val {
            serde_json::Value::String(s) => s.clone(),
            other => other.to_string(),
        };
        result = result.replace(&format!("{{{{{}}}}}", key), &replacement);
    }
    CString::new(result).unwrap_or_default().into_raw()
}

/// Compute unified text diff between two strings. Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_text_diff(
    a: *const c_char, b: *const c_char,
) -> *mut c_char {
    if a.is_null() || b.is_null() { return ptr::null_mut(); }
    let a_str = match CStr::from_ptr(a).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let b_str = match CStr::from_ptr(b).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    use similar::{TextDiff, ChangeTag};
    let diff = TextDiff::from_lines(a_str, b_str);
    let mut output = String::new();
    for change in diff.iter_all_changes() {
        let prefix = match change.tag() {
            ChangeTag::Delete => "-",
            ChangeTag::Insert => "+",
            ChangeTag::Equal => " ",
        };
        output.push_str(prefix);
        output.push_str(change.value());
        if !change.value().ends_with('\n') {
            output.push('\n');
        }
    }
    CString::new(output).unwrap_or_default().into_raw()
}

/// Compute similarity score (0.0 to 1.0) between two strings.
#[no_mangle]
pub unsafe extern "C" fn rivex_similarity_score(
    a: *const c_char, b: *const c_char,
) -> f64 {
    if a.is_null() || b.is_null() { return 0.0; }
    let a_str = match CStr::from_ptr(a).to_str() {
        Ok(s) => s,
        Err(_) => return 0.0,
    };
    let b_str = match CStr::from_ptr(b).to_str() {
        Ok(s) => s,
        Err(_) => return 0.0,
    };
    let max_len = a_str.chars().count().max(b_str.chars().count());
    if max_len == 0 { return 1.0; }
    // Compute Levenshtein via DP
    let a_c: Vec<char> = a_str.chars().collect();
    let b_c: Vec<char> = b_str.chars().collect();
    let m = a_c.len();
    let n = b_c.len();
    let mut dp = vec![vec![0usize; n + 1]; m + 1];
    for i in 0..=m { dp[i][0] = i; }
    for j in 0..=n { dp[0][j] = j; }
    for i in 1..=m {
        for j in 1..=n {
            let cost = if a_c[i-1] == b_c[j-1] { 0 } else { 1 };
            dp[i][j] = (dp[i-1][j] + 1).min(dp[i][j-1] + 1).min(dp[i-1][j-1] + cost);
        }
    }
    1.0 - (dp[m][n] as f64 / max_len as f64)
}

/// Fuzzy match: returns 1 if similarity >= threshold, 0 otherwise.
#[no_mangle]
pub unsafe extern "C" fn rivex_fuzzy_match(
    pattern: *const c_char, text: *const c_char, threshold: f64,
) -> i32 {
    let score = rivex_similarity_score(pattern, text);
    if score >= threshold { 1 } else { 0 }
}

/// Tokenize text into words (JSON array). Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_tokenize_words(text: *const c_char) -> *mut c_char {
    if text.is_null() { return ptr::null_mut(); }
    let s = match CStr::from_ptr(text).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let words: Vec<&str> = s.split(|c: char| !c.is_alphanumeric() && c != '\'')
        .filter(|w| !w.is_empty())
        .collect();
    match serde_json::to_string(&words) {
        Ok(j) => CString::new(j).unwrap_or_default().into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

/// Tokenize text into sentences (JSON array). Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_tokenize_sentences(text: *const c_char) -> *mut c_char {
    if text.is_null() { return ptr::null_mut(); }
    let s = match CStr::from_ptr(text).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let mut sentences = Vec::new();
    let mut current = String::new();
    for ch in s.chars() {
        current.push(ch);
        if ch == '.' || ch == '!' || ch == '?' {
            let trimmed = current.trim().to_string();
            if !trimmed.is_empty() {
                sentences.push(trimmed);
            }
            current.clear();
        }
    }
    let trimmed = current.trim().to_string();
    if !trimmed.is_empty() {
        sentences.push(trimmed);
    }
    match serde_json::to_string(&sentences) {
        Ok(j) => CString::new(j).unwrap_or_default().into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

// ===================================================================
// Encoding — query string, multipart
// ===================================================================

/// Parse a URL query string into a JSON object. Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_parse_query_string(query: *const c_char) -> *mut c_char {
    if query.is_null() { return ptr::null_mut(); }
    let s = match CStr::from_ptr(query).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let s = s.strip_prefix('?').unwrap_or(s);
    let parsed: Vec<(String, String)> = url::form_urlencoded::parse(s.as_bytes())
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    let mut map = serde_json::Map::new();
    for (k, v) in parsed {
        map.insert(k, serde_json::Value::String(v));
    }
    match serde_json::to_string(&serde_json::Value::Object(map)) {
        Ok(j) => CString::new(j).unwrap_or_default().into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

/// Build a URL query string from a JSON object. Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_build_query_string(json: *const c_char) -> *mut c_char {
    if json.is_null() { return ptr::null_mut(); }
    let s = match CStr::from_ptr(json).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let map: serde_json::Map<String, serde_json::Value> = match serde_json::from_str(s) {
        Ok(v) => v,
        Err(_) => return ptr::null_mut(),
    };
    let pairs: Vec<(String, String)> = map.iter().map(|(k, v)| {
        let val = match v {
            serde_json::Value::String(s) => s.clone(),
            other => other.to_string(),
        };
        (k.clone(), val)
    }).collect();
    let qs = url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(pairs)
        .finish();
    CString::new(qs).unwrap_or_default().into_raw()
}

// ===================================================================
// Data Structures — Priority Queue (opaque FFI)
// ===================================================================

struct FfiPQEntry {
    priority: f64,
    item: String,
}

struct FfiPriorityQueue {
    heap: Vec<FfiPQEntry>,
}

impl FfiPriorityQueue {
    fn new() -> Self { FfiPriorityQueue { heap: Vec::new() } }

    fn push(&mut self, priority: f64, item: String) {
        self.heap.push(FfiPQEntry { priority, item });
        self.sift_up(self.heap.len() - 1);
    }

    fn pop(&mut self) -> Option<String> {
        if self.heap.is_empty() { return None; }
        let last = self.heap.len() - 1;
        self.heap.swap(0, last);
        let entry = self.heap.pop().unwrap();
        if !self.heap.is_empty() { self.sift_down(0); }
        Some(entry.item)
    }

    fn peek(&self) -> Option<&str> {
        self.heap.first().map(|e| e.item.as_str())
    }

    fn sift_up(&mut self, mut idx: usize) {
        while idx > 0 {
            let parent = (idx - 1) / 2;
            if self.heap[idx].priority < self.heap[parent].priority {
                self.heap.swap(idx, parent);
                idx = parent;
            } else { break; }
        }
    }

    fn sift_down(&mut self, mut idx: usize) {
        let len = self.heap.len();
        loop {
            let left = 2 * idx + 1;
            let right = 2 * idx + 2;
            let mut smallest = idx;
            if left < len && self.heap[left].priority < self.heap[smallest].priority {
                smallest = left;
            }
            if right < len && self.heap[right].priority < self.heap[smallest].priority {
                smallest = right;
            }
            if smallest != idx {
                self.heap.swap(idx, smallest);
                idx = smallest;
            } else { break; }
        }
    }
}

#[no_mangle]
pub extern "C" fn rivex_priority_queue_new() -> *mut FfiPriorityQueue {
    Box::into_raw(Box::new(FfiPriorityQueue::new()))
}

#[no_mangle]
pub unsafe extern "C" fn rivex_priority_queue_free(ptr: *mut FfiPriorityQueue) {
    if !ptr.is_null() { drop(Box::from_raw(ptr)); }
}

#[no_mangle]
pub unsafe extern "C" fn rivex_priority_queue_push(
    ptr: *mut FfiPriorityQueue, priority: f64, item: *const c_char,
) {
    if ptr.is_null() || item.is_null() { return; }
    let s = match CStr::from_ptr(item).to_str() {
        Ok(s) => s.to_string(),
        Err(_) => return,
    };
    (*ptr).push(priority, s);
}

/// Pop the lowest-priority item. Free with rivex_free_string(). Returns NULL if empty.
#[no_mangle]
pub unsafe extern "C" fn rivex_priority_queue_pop(ptr: *mut FfiPriorityQueue) -> *mut c_char {
    if ptr.is_null() { return ptr::null_mut(); }
    match (*ptr).pop() {
        Some(s) => CString::new(s).unwrap_or_default().into_raw(),
        None => ptr::null_mut(),
    }
}

/// Peek at the lowest-priority item without removing. Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_priority_queue_peek(ptr: *mut FfiPriorityQueue) -> *mut c_char {
    if ptr.is_null() { return ptr::null_mut(); }
    match (*ptr).peek() {
        Some(s) => CString::new(s).unwrap_or_default().into_raw(),
        None => ptr::null_mut(),
    }
}

#[no_mangle]
pub unsafe extern "C" fn rivex_priority_queue_len(ptr: *mut FfiPriorityQueue) -> usize {
    if ptr.is_null() { return 0; }
    (*ptr).heap.len()
}

#[no_mangle]
pub unsafe extern "C" fn rivex_priority_queue_clear(ptr: *mut FfiPriorityQueue) {
    if !ptr.is_null() { (*ptr).heap.clear(); }
}

// ===================================================================
// Data Structures — Sorted Set (opaque FFI)
// ===================================================================

struct FfiSortedSet {
    scores: std::collections::HashMap<String, f64>,
    by_score: std::collections::BTreeMap<ordered_float_key::OrdF64Key, String>,
    counter: u64,
}

mod ordered_float_key {
    #[derive(Clone, PartialEq)]
    pub struct OrdF64Key(pub f64, pub u64);
    impl Eq for OrdF64Key {}
    impl PartialOrd for OrdF64Key {
        fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
            Some(self.cmp(other))
        }
    }
    impl Ord for OrdF64Key {
        fn cmp(&self, other: &Self) -> std::cmp::Ordering {
            self.0.partial_cmp(&other.0)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(self.1.cmp(&other.1))
        }
    }
}

impl FfiSortedSet {
    fn new() -> Self {
        FfiSortedSet {
            scores: std::collections::HashMap::new(),
            by_score: std::collections::BTreeMap::new(),
            counter: 0,
        }
    }

    fn add(&mut self, member: &str, score: f64) {
        // Remove old entry if exists
        if let Some(&_old_score) = self.scores.get(member) {
            self.by_score.retain(|_, v| v != member);
        }
        self.counter += 1;
        self.scores.insert(member.to_string(), score);
        self.by_score.insert(
            ordered_float_key::OrdF64Key(score, self.counter),
            member.to_string(),
        );
    }

    fn remove(&mut self, member: &str) -> bool {
        if self.scores.remove(member).is_some() {
            self.by_score.retain(|_, v| v != member);
            true
        } else {
            false
        }
    }

    fn score(&self, member: &str) -> Option<f64> {
        self.scores.get(member).copied()
    }

    fn rank(&self, member: &str) -> Option<usize> {
        let _target_score = self.scores.get(member)?;
        let mut rank = 0;
        for (_, v) in &self.by_score {
            if v == member { return Some(rank); }
            rank += 1;
        }
        None
    }

    fn top(&self, n: usize) -> Vec<(String, f64)> {
        self.by_score.iter().rev().take(n)
            .map(|(k, v)| (v.clone(), k.0))
            .collect()
    }

    fn bottom(&self, n: usize) -> Vec<(String, f64)> {
        self.by_score.iter().take(n)
            .map(|(k, v)| (v.clone(), k.0))
            .collect()
    }
}

#[no_mangle]
pub extern "C" fn rivex_sorted_set_new() -> *mut FfiSortedSet {
    Box::into_raw(Box::new(FfiSortedSet::new()))
}

#[no_mangle]
pub unsafe extern "C" fn rivex_sorted_set_free(ptr: *mut FfiSortedSet) {
    if !ptr.is_null() { drop(Box::from_raw(ptr)); }
}

#[no_mangle]
pub unsafe extern "C" fn rivex_sorted_set_add(
    ptr: *mut FfiSortedSet, member: *const c_char, score: f64,
) {
    if ptr.is_null() || member.is_null() { return; }
    let s = match CStr::from_ptr(member).to_str() {
        Ok(s) => s,
        Err(_) => return,
    };
    (*ptr).add(s, score);
}

#[no_mangle]
pub unsafe extern "C" fn rivex_sorted_set_remove(
    ptr: *mut FfiSortedSet, member: *const c_char,
) -> i32 {
    if ptr.is_null() || member.is_null() { return 0; }
    let s = match CStr::from_ptr(member).to_str() {
        Ok(s) => s,
        Err(_) => return 0,
    };
    if (*ptr).remove(s) { 1 } else { 0 }
}

/// Get score of a member. Returns NaN if not found.
#[no_mangle]
pub unsafe extern "C" fn rivex_sorted_set_score(
    ptr: *mut FfiSortedSet, member: *const c_char,
) -> f64 {
    if ptr.is_null() || member.is_null() { return f64::NAN; }
    let s = match CStr::from_ptr(member).to_str() {
        Ok(s) => s,
        Err(_) => return f64::NAN,
    };
    (*ptr).score(s).unwrap_or(f64::NAN)
}

/// Get rank (0-based) of a member. Returns -1 if not found.
#[no_mangle]
pub unsafe extern "C" fn rivex_sorted_set_rank(
    ptr: *mut FfiSortedSet, member: *const c_char,
) -> i64 {
    if ptr.is_null() || member.is_null() { return -1; }
    let s = match CStr::from_ptr(member).to_str() {
        Ok(s) => s,
        Err(_) => return -1,
    };
    (*ptr).rank(s).map(|r| r as i64).unwrap_or(-1)
}

/// Get top N entries as JSON array of [member, score]. Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_sorted_set_top(
    ptr: *mut FfiSortedSet, n: usize,
) -> *mut c_char {
    if ptr.is_null() { return ptr::null_mut(); }
    let entries = (*ptr).top(n);
    let json: Vec<serde_json::Value> = entries.iter()
        .map(|(m, s)| serde_json::json!([m, s]))
        .collect();
    match serde_json::to_string(&json) {
        Ok(j) => CString::new(j).unwrap_or_default().into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

/// Get bottom N entries as JSON array of [member, score]. Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_sorted_set_bottom(
    ptr: *mut FfiSortedSet, n: usize,
) -> *mut c_char {
    if ptr.is_null() { return ptr::null_mut(); }
    let entries = (*ptr).bottom(n);
    let json: Vec<serde_json::Value> = entries.iter()
        .map(|(m, s)| serde_json::json!([m, s]))
        .collect();
    match serde_json::to_string(&json) {
        Ok(j) => CString::new(j).unwrap_or_default().into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

#[no_mangle]
pub unsafe extern "C" fn rivex_sorted_set_len(ptr: *mut FfiSortedSet) -> usize {
    if ptr.is_null() { return 0; }
    (*ptr).scores.len()
}

#[no_mangle]
pub unsafe extern "C" fn rivex_sorted_set_clear(ptr: *mut FfiSortedSet) {
    if !ptr.is_null() {
        (*ptr).scores.clear();
        (*ptr).by_score.clear();
    }
}

// ===================================================================
// Data Structures — Ring Buffer (opaque FFI)
// ===================================================================

struct FfiRingBuffer {
    buffer: Vec<Option<String>>,
    capacity: usize,
    head: usize,
    len: usize,
}

impl FfiRingBuffer {
    fn new(capacity: usize) -> Self {
        let capacity = capacity.max(1);
        FfiRingBuffer {
            buffer: vec![None; capacity],
            capacity,
            head: 0,
            len: 0,
        }
    }

    fn push(&mut self, item: String) {
        let idx = (self.head + self.len) % self.capacity;
        self.buffer[idx] = Some(item);
        if self.len < self.capacity {
            self.len += 1;
        } else {
            self.head = (self.head + 1) % self.capacity;
        }
    }

    fn to_vec(&self) -> Vec<String> {
        let mut result = Vec::with_capacity(self.len);
        for i in 0..self.len {
            let idx = (self.head + i) % self.capacity;
            if let Some(ref s) = self.buffer[idx] {
                result.push(s.clone());
            }
        }
        result
    }
}

#[no_mangle]
pub extern "C" fn rivex_ring_buffer_new(capacity: usize) -> *mut FfiRingBuffer {
    Box::into_raw(Box::new(FfiRingBuffer::new(capacity)))
}

#[no_mangle]
pub unsafe extern "C" fn rivex_ring_buffer_free(ptr: *mut FfiRingBuffer) {
    if !ptr.is_null() { drop(Box::from_raw(ptr)); }
}

#[no_mangle]
pub unsafe extern "C" fn rivex_ring_buffer_push(ptr: *mut FfiRingBuffer, item: *const c_char) {
    if ptr.is_null() || item.is_null() { return; }
    let s = match CStr::from_ptr(item).to_str() {
        Ok(s) => s.to_string(),
        Err(_) => return,
    };
    (*ptr).push(s);
}

/// Get all items as a JSON array. Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_ring_buffer_to_json(ptr: *mut FfiRingBuffer) -> *mut c_char {
    if ptr.is_null() { return ptr::null_mut(); }
    let items = (*ptr).to_vec();
    match serde_json::to_string(&items) {
        Ok(j) => CString::new(j).unwrap_or_default().into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

#[no_mangle]
pub unsafe extern "C" fn rivex_ring_buffer_len(ptr: *mut FfiRingBuffer) -> usize {
    if ptr.is_null() { return 0; }
    (*ptr).len
}

#[no_mangle]
pub unsafe extern "C" fn rivex_ring_buffer_capacity(ptr: *mut FfiRingBuffer) -> usize {
    if ptr.is_null() { return 0; }
    (*ptr).capacity
}

#[no_mangle]
pub unsafe extern "C" fn rivex_ring_buffer_clear(ptr: *mut FfiRingBuffer) {
    if !ptr.is_null() {
        for slot in (*ptr).buffer.iter_mut() { *slot = None; }
        (*ptr).head = 0;
        (*ptr).len = 0;
    }
}

// ===================================================================
// Protocol — HTTP header parser
// ===================================================================

/// Parse raw HTTP headers into a JSON array of [name, value] pairs. Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_parse_raw_headers(
    data: *const u8, len: usize,
) -> *mut c_char {
    if data.is_null() { return ptr::null_mut(); }
    let slice = std::slice::from_raw_parts(data, len);
    let mut headers = [httparse::EMPTY_HEADER; 128];
    let mut req = httparse::Request::new(&mut headers);
    // Try parsing as request first
    if let Ok(_) = req.parse(slice) {
        let pairs: Vec<(String, String)> = req.headers.iter()
            .filter(|h| !h.name.is_empty())
            .map(|h| (h.name.to_string(), String::from_utf8_lossy(h.value).to_string()))
            .collect();
        if let Ok(j) = serde_json::to_string(&pairs) {
            return CString::new(j).unwrap_or_default().into_raw();
        }
    }
    // Fallback: parse as raw "Name: Value\r\n" lines
    let text = String::from_utf8_lossy(slice);
    let pairs: Vec<(String, String)> = text.lines()
        .filter_map(|line| {
            let (name, value) = line.split_once(':')?;
            Some((name.trim().to_string(), value.trim().to_string()))
        })
        .collect();
    match serde_json::to_string(&pairs) {
        Ok(j) => CString::new(j).unwrap_or_default().into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

// ===================================================================
// Protocol — URL parser (WHATWG)
// ===================================================================

/// Parse a URL into JSON components. Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_parse_url(url_str: *const c_char) -> *mut c_char {
    if url_str.is_null() { return ptr::null_mut(); }
    let s = match CStr::from_ptr(url_str).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let parsed = match url::Url::parse(s) {
        Ok(u) => u,
        Err(_) => return ptr::null_mut(),
    };
    let json = serde_json::json!({
        "scheme": parsed.scheme(),
        "host": parsed.host_str().unwrap_or(""),
        "port": parsed.port(),
        "path": parsed.path(),
        "query": parsed.query().unwrap_or(""),
        "fragment": parsed.fragment().unwrap_or(""),
        "username": parsed.username(),
    });
    match serde_json::to_string(&json) {
        Ok(j) => CString::new(j).unwrap_or_default().into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

/// Build a URL from JSON components. Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_build_url(json: *const c_char) -> *mut c_char {
    if json.is_null() { return ptr::null_mut(); }
    let s = match CStr::from_ptr(json).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let obj: serde_json::Value = match serde_json::from_str(s) {
        Ok(v) => v,
        Err(_) => return ptr::null_mut(),
    };
    let scheme = obj.get("scheme").and_then(|v| v.as_str()).unwrap_or("https");
    let host = obj.get("host").and_then(|v| v.as_str()).unwrap_or("localhost");
    let port = obj.get("port").and_then(|v| v.as_u64());
    let path = obj.get("path").and_then(|v| v.as_str()).unwrap_or("/");
    let query = obj.get("query").and_then(|v| v.as_str()).unwrap_or("");
    let fragment = obj.get("fragment").and_then(|v| v.as_str()).unwrap_or("");

    let mut url_string = format!("{}://{}", scheme, host);
    if let Some(p) = port {
        url_string.push_str(&format!(":{}", p));
    }
    url_string.push_str(path);
    if !query.is_empty() {
        url_string.push('?');
        url_string.push_str(query);
    }
    if !fragment.is_empty() {
        url_string.push('#');
        url_string.push_str(fragment);
    }
    CString::new(url_string).unwrap_or_default().into_raw()
}

/// Resolve a relative URL against a base URL. Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_resolve_url(
    base: *const c_char, relative: *const c_char,
) -> *mut c_char {
    if base.is_null() || relative.is_null() { return ptr::null_mut(); }
    let base_str = match CStr::from_ptr(base).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let rel_str = match CStr::from_ptr(relative).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let base_url = match url::Url::parse(base_str) {
        Ok(u) => u,
        Err(_) => return ptr::null_mut(),
    };
    match base_url.join(rel_str) {
        Ok(resolved) => CString::new(resolved.as_str()).unwrap_or_default().into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

// ===================================================================
// Protocol — MIME type sniffing (magic bytes)
// ===================================================================

/// Detect MIME type from file magic bytes. Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_sniff_mime_type(
    data: *const u8, len: usize,
) -> *mut c_char {
    if data.is_null() || len == 0 { return ptr::null_mut(); }
    let slice = std::slice::from_raw_parts(data, len);
    let mime = sniff_mime_impl(slice);
    match mime {
        Some(m) => CString::new(m).unwrap_or_default().into_raw(),
        None => ptr::null_mut(),
    }
}

fn sniff_mime_impl(data: &[u8]) -> Option<&'static str> {
    if data.len() < 4 { return None; }
    // Check magic bytes
    match &data[..4] {
        [0x89, b'P', b'N', b'G'] => Some("image/png"),
        [0xFF, 0xD8, 0xFF, _] => Some("image/jpeg"),
        [b'G', b'I', b'F', b'8'] => Some("image/gif"),
        [b'R', b'I', b'F', b'F'] => {
            if data.len() >= 12 && &data[8..12] == b"WEBP" {
                Some("image/webp")
            } else if data.len() >= 12 && &data[8..12] == b"WAVE" {
                Some("audio/wav")
            } else if data.len() >= 12 && &data[8..12] == b"AVI " {
                Some("video/avi")
            } else {
                None
            }
        }
        [0x25, b'P', b'D', b'F'] => Some("application/pdf"),
        [b'P', b'K', 0x03, 0x04] => Some("application/zip"),
        [0x1F, 0x8B, _, _] => Some("application/gzip"),
        [0x42, 0x4D, _, _] => Some("image/bmp"),
        [0x00, 0x00, 0x01, 0x00] => Some("image/x-icon"),
        [0x49, 0x44, 0x33, _] => Some("audio/mpeg"),
        [0x4F, 0x67, 0x67, 0x53] => Some("audio/ogg"),
        [0x66, 0x4C, 0x61, 0x43] => Some("audio/flac"),
        _ => {
            // Check text-based formats
            let start = std::str::from_utf8(&data[..data.len().min(256)]).ok()?;
            let trimmed = start.trim_start();
            if trimmed.starts_with("<!DOCTYPE html") || trimmed.starts_with("<html") {
                Some("text/html")
            } else if trimmed.starts_with("<?xml") || trimmed.starts_with("<") {
                Some("application/xml")
            } else if trimmed.starts_with('{') || trimmed.starts_with('[') {
                Some("application/json")
            } else {
                Some("text/plain")
            }
        }
    }
}

/// Look up MIME type from file extension. Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_mime_from_extension(ext: *const c_char) -> *mut c_char {
    if ext.is_null() { return ptr::null_mut(); }
    let s = match CStr::from_ptr(ext).to_str() {
        Ok(s) => s.trim_start_matches('.'),
        Err(_) => return ptr::null_mut(),
    };
    let mime = match s.to_lowercase().as_str() {
        "html" | "htm" => "text/html",
        "css" => "text/css",
        "js" | "mjs" => "application/javascript",
        "json" => "application/json",
        "xml" => "application/xml",
        "txt" => "text/plain",
        "csv" => "text/csv",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "ico" => "image/x-icon",
        "bmp" => "image/bmp",
        "pdf" => "application/pdf",
        "zip" => "application/zip",
        "gz" | "gzip" => "application/gzip",
        "tar" => "application/x-tar",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "ogg" => "audio/ogg",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "wasm" => "application/wasm",
        "yaml" | "yml" => "application/x-yaml",
        "toml" => "application/toml",
        "md" | "markdown" => "text/markdown",
        _ => return ptr::null_mut(),
    };
    CString::new(mime).unwrap_or_default().into_raw()
}

/// Look up file extension from MIME type. Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_extension_from_mime(mime: *const c_char) -> *mut c_char {
    if mime.is_null() { return ptr::null_mut(); }
    let s = match CStr::from_ptr(mime).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    let ext = match s.to_lowercase().as_str() {
        "text/html" => "html",
        "text/css" => "css",
        "application/javascript" => "js",
        "application/json" => "json",
        "application/xml" | "text/xml" => "xml",
        "text/plain" => "txt",
        "text/csv" => "csv",
        "image/png" => "png",
        "image/jpeg" => "jpg",
        "image/gif" => "gif",
        "image/webp" => "webp",
        "image/svg+xml" => "svg",
        "image/x-icon" => "ico",
        "image/bmp" => "bmp",
        "application/pdf" => "pdf",
        "application/zip" => "zip",
        "application/gzip" => "gz",
        "audio/mpeg" => "mp3",
        "audio/wav" => "wav",
        "video/mp4" => "mp4",
        "video/webm" => "webm",
        "font/woff" => "woff",
        "font/woff2" => "woff2",
        "application/wasm" => "wasm",
        "text/markdown" => "md",
        _ => return ptr::null_mut(),
    };
    CString::new(ext).unwrap_or_default().into_raw()
}

// ===================================================================
// Protocol — GraphQL parser
// ===================================================================

/// Parse a GraphQL query into a JSON AST. Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_parse_graphql(query: *const c_char) -> *mut c_char {
    if query.is_null() { return ptr::null_mut(); }
    let s = match CStr::from_ptr(query).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    use graphql_parser::query as gql;
    let doc = match gql::parse_query::<String>(s) {
        Ok(d) => d,
        Err(_) => return ptr::null_mut(),
    };
    // Build a simplified JSON representation
    let mut ops = Vec::new();
    for def in &doc.definitions {
        match def {
            gql::Definition::Operation(op) => {
                let op_type = match op {
                    gql::OperationDefinition::Query(_) => "query",
                    gql::OperationDefinition::Mutation(_) => "mutation",
                    gql::OperationDefinition::Subscription(_) => "subscription",
                    gql::OperationDefinition::SelectionSet(_) => "query",
                };
                ops.push(serde_json::json!({
                    "type": "operation",
                    "operation": op_type,
                }));
            }
            gql::Definition::Fragment(f) => {
                ops.push(serde_json::json!({
                    "type": "fragment",
                    "name": f.name,
                    "on": f.type_condition.to_string(),
                }));
            }
        }
    }
    let result = serde_json::json!({ "definitions": ops });
    match serde_json::to_string(&result) {
        Ok(j) => CString::new(j).unwrap_or_default().into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

/// Validate a GraphQL query. Returns 1 if valid, 0 otherwise.
#[no_mangle]
pub unsafe extern "C" fn rivex_validate_graphql(query: *const c_char) -> i32 {
    if query.is_null() { return 0; }
    let s = match CStr::from_ptr(query).to_str() {
        Ok(s) => s,
        Err(_) => return 0,
    };
    use graphql_parser::query as gql;
    if gql::parse_query::<String>(s).is_ok() { 1 } else { 0 }
}

// ===================================================================
// File/IO — Image operations
// ===================================================================

/// Resize an image. Input/output are PNG bytes. Free with rivex_bytes_free.
#[no_mangle]
pub unsafe extern "C" fn rivex_image_resize(
    data: *const u8, len: usize,
    width: u32, height: u32,
    out_len: *mut usize,
) -> *mut u8 {
    if data.is_null() || out_len.is_null() { return ptr::null_mut(); }
    let slice = std::slice::from_raw_parts(data, len);
    let img = match image::load_from_memory(slice) {
        Ok(i) => i,
        Err(_) => return ptr::null_mut(),
    };
    let resized = img.resize_exact(width, height, image::imageops::FilterType::Lanczos3);
    let mut buf = Vec::new();
    let mut cursor = std::io::Cursor::new(&mut buf);
    if resized.write_to(&mut cursor, image::ImageFormat::Png).is_err() {
        return ptr::null_mut();
    }
    *out_len = buf.len();
    let boxed = buf.into_boxed_slice();
    Box::into_raw(boxed) as *mut u8
}

/// Create a thumbnail (preserve aspect ratio). Free with rivex_bytes_free.
#[no_mangle]
pub unsafe extern "C" fn rivex_image_thumbnail(
    data: *const u8, len: usize,
    max_dim: u32,
    out_len: *mut usize,
) -> *mut u8 {
    if data.is_null() || out_len.is_null() { return ptr::null_mut(); }
    let slice = std::slice::from_raw_parts(data, len);
    let img = match image::load_from_memory(slice) {
        Ok(i) => i,
        Err(_) => return ptr::null_mut(),
    };
    let thumb = img.thumbnail(max_dim, max_dim);
    let mut buf = Vec::new();
    let mut cursor = std::io::Cursor::new(&mut buf);
    if thumb.write_to(&mut cursor, image::ImageFormat::Png).is_err() {
        return ptr::null_mut();
    }
    *out_len = buf.len();
    let boxed = buf.into_boxed_slice();
    Box::into_raw(boxed) as *mut u8
}

/// Get image dimensions. Returns 1 on success, 0 on error.
#[no_mangle]
pub unsafe extern "C" fn rivex_image_dimensions(
    data: *const u8, len: usize,
    out_width: *mut u32, out_height: *mut u32,
) -> i32 {
    if data.is_null() || out_width.is_null() || out_height.is_null() { return 0; }
    let slice = std::slice::from_raw_parts(data, len);
    match image::load_from_memory(slice) {
        Ok(img) => {
            *out_width = img.width();
            *out_height = img.height();
            1
        }
        Err(_) => 0,
    }
}

// ===================================================================
// File/IO — PDF text extraction
// ===================================================================

/// Extract text from a PDF. This is a simple text extraction.
/// Free with rivex_free_string().
#[no_mangle]
pub unsafe extern "C" fn rivex_pdf_extract_text(
    data: *const u8, len: usize,
) -> *mut c_char {
    if data.is_null() { return ptr::null_mut(); }
    let slice = std::slice::from_raw_parts(data, len);
    // Simple PDF text extraction: scan for text between BT/ET markers
    // and decode parenthesized strings. This handles basic PDFs.
    let content = String::from_utf8_lossy(slice);
    let mut text = String::new();
    let mut i = 0;
    let bytes = content.as_bytes();
    while i < bytes.len() {
        // Look for parenthesized strings (PDF text objects)
        if bytes[i] == b'(' {
            i += 1;
            let mut depth = 1;
            let mut segment = String::new();
            while i < bytes.len() && depth > 0 {
                match bytes[i] {
                    b'(' => { depth += 1; segment.push('('); }
                    b')' => {
                        depth -= 1;
                        if depth > 0 { segment.push(')'); }
                    }
                    b'\\' => {
                        i += 1;
                        if i < bytes.len() {
                            match bytes[i] {
                                b'n' => segment.push('\n'),
                                b'r' => segment.push('\r'),
                                b't' => segment.push('\t'),
                                b'(' => segment.push('('),
                                b')' => segment.push(')'),
                                b'\\' => segment.push('\\'),
                                _ => segment.push(bytes[i] as char),
                            }
                        }
                    }
                    c if c >= 0x20 && c < 0x7F => segment.push(c as char),
                    _ => segment.push(' '),
                }
                i += 1;
            }
            if !segment.trim().is_empty() {
                text.push_str(&segment);
            }
        } else {
            i += 1;
        }
    }
    if text.is_empty() {
        return ptr::null_mut();
    }
    CString::new(text).unwrap_or_default().into_raw()
}

// ===================================================================
// Tests
// ===================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CStr;

    #[test]
    fn test_server_new_and_free() {
        let server = rivex_server_new();
        assert!(!server.is_null());
        unsafe { rivex_server_free(server) };
    }

    #[test]
    fn test_server_free_null_is_noop() {
        unsafe { rivex_server_free(ptr::null_mut()) };
    }

    #[test]
    fn test_add_route_null_server() {
        extern "C" fn dummy(
            _req: *const RivexRequestData,
            _ud: *mut c_void,
        ) -> *mut RivexResponseData {
            ptr::null_mut()
        }
        let method = CString::new("GET").unwrap();
        let path = CString::new("/test").unwrap();
        let result = unsafe {
            rivex_server_add_route(
                ptr::null_mut(),
                method.as_ptr(),
                path.as_ptr(),
                dummy,
                ptr::null_mut(),
                200,
            )
        };
        assert_eq!(result, -1);
    }

    #[test]
    fn test_add_route_success() {
        extern "C" fn dummy(
            _req: *const RivexRequestData,
            _ud: *mut c_void,
        ) -> *mut RivexResponseData {
            ptr::null_mut()
        }
        let server = rivex_server_new();
        let method = CString::new("GET").unwrap();
        let path = CString::new("/hello").unwrap();
        let result = unsafe {
            rivex_server_add_route(
                server,
                method.as_ptr(),
                path.as_ptr(),
                dummy,
                ptr::null_mut(),
                200,
            )
        };
        assert_eq!(result, 0);
        unsafe {
            let srv = &*server;
            assert_eq!(srv.routes.len(), 1);
            assert_eq!(srv.routes[0].method, "GET");
            assert_eq!(srv.routes[0].path, "/hello");
            rivex_server_free(server);
        }
    }

    #[test]
    fn test_add_multiple_routes() {
        extern "C" fn dummy(
            _req: *const RivexRequestData,
            _ud: *mut c_void,
        ) -> *mut RivexResponseData {
            ptr::null_mut()
        }
        let server = rivex_server_new();
        let methods = ["GET", "POST", "PUT", "DELETE"];
        let paths = ["/a", "/b", "/c", "/d"];

        for (m, p) in methods.iter().zip(paths.iter()) {
            let method = CString::new(*m).unwrap();
            let path = CString::new(*p).unwrap();
            let result = unsafe {
                rivex_server_add_route(
                    server,
                    method.as_ptr(),
                    path.as_ptr(),
                    dummy,
                    ptr::null_mut(),
                    200,
                )
            };
            assert_eq!(result, 0);
        }

        unsafe {
            let srv = &*server;
            assert_eq!(srv.routes.len(), 4);
            rivex_server_free(server);
        }
    }

    #[test]
    fn test_run_null_server() {
        let host = CString::new("127.0.0.1").unwrap();
        let result = unsafe { rivex_server_run(ptr::null_mut(), host.as_ptr(), 8080) };
        assert_eq!(result, -1);
    }

    #[test]
    fn test_run_null_host() {
        let server = rivex_server_new();
        let result = unsafe { rivex_server_run(server, ptr::null(), 8080) };
        assert_eq!(result, -1);
        // server was consumed only on success; on null-host failure we
        // returned early before Box::from_raw, so we must free it.
        // Actually, looking at the implementation: null host returns -1
        // before consuming, so the server is still alive.
        unsafe { rivex_server_free(server) };
    }

    #[test]
    fn test_response_json() {
        let body = CString::new(r#"{"key":"value"}"#).unwrap();
        let resp = unsafe { rivex_response_json(200, body.as_ptr()) };
        assert!(!resp.is_null());
        unsafe {
            let r = &*resp;
            assert_eq!(r.status_code, 200);
            assert_eq!(r.body_len, 15);
            assert_eq!(r.headers_len, 1);
            rivex_response_data_free(resp);
        }
    }

    #[test]
    fn test_response_json_null_body() {
        let resp = unsafe { rivex_response_json(200, ptr::null()) };
        assert!(resp.is_null());
    }

    #[test]
    fn test_response_text() {
        let body = CString::new("hello world").unwrap();
        let resp = unsafe { rivex_response_text(200, body.as_ptr()) };
        assert!(!resp.is_null());
        unsafe {
            let r = &*resp;
            assert_eq!(r.status_code, 200);
            assert_eq!(r.body_len, 11);
            assert_eq!(r.headers_len, 1);
            let name = CStr::from_ptr((*r.headers).name).to_str().unwrap();
            assert_eq!(name, "content-type");
            let value = CStr::from_ptr((*r.headers).value).to_str().unwrap();
            assert_eq!(value, "text/plain; charset=utf-8");
            rivex_response_data_free(resp);
        }
    }

    #[test]
    fn test_response_text_null_body() {
        let resp = unsafe { rivex_response_text(200, ptr::null()) };
        assert!(resp.is_null());
    }

    #[test]
    fn test_version() {
        let v = rivex_version();
        assert!(!v.is_null());
        let version = unsafe { CStr::from_ptr(v).to_str().unwrap() };
        assert_eq!(version, "0.1.0");
        // Static pointer -- do NOT free.
    }

    #[test]
    fn test_string_free_null_is_noop() {
        unsafe { rivex_string_free(ptr::null_mut()) };
    }

    #[test]
    fn test_string_free() {
        let s = CString::new("test string").unwrap();
        let raw = s.into_raw();
        unsafe { rivex_string_free(raw) };
    }

    #[test]
    fn test_response_data_free_null_is_noop() {
        unsafe { rivex_response_data_free(ptr::null_mut()) };
    }

    #[test]
    fn test_request_data_free_null_is_noop() {
        unsafe { rivex_request_data_free(ptr::null_mut()) };
    }
}
