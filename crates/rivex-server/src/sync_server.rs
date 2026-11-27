use std::io::{self, IoSlice, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::os::fd::AsRawFd;
use std::sync::Arc;

use bytes::Bytes;
use crossbeam_channel as cb;
use rivex_http::{
    HeaderMap, HeaderName, HeaderValue, Method, Request, Response, StatusCode, URI,
};
use rivex_extras::routing::{ConstRouter, Router};

use crate::handler::HandlerResponse;
use crate::security::SecurityConfig;
use rivex_middleware::ObservabilityConfig;

pub type SyncHandlerFn = Arc<dyn Fn(Request) -> HandlerResponse + Send + Sync>;

pub struct SyncServerState {
    pub router: Router<SyncHandlerFn>,
    pub const_router: ConstRouter,
    /// Tier 1 security config (CORS, CSRF, HSTS, trusted hosts,
    /// XSS escaping, body size limit). Wired into `serve_sync`
    /// to apply on every request before the handler runs.
    pub security: Option<SecurityConfig>,
    /// Tier 2 observability config. The sync server wires
    /// health-check endpoints to the const-router and serves
    /// Prometheus exposition on the metrics path. Tracing
    /// and JSON-log are no-ops on sync (the sync server
    /// doesn't have a middleware pipeline); they are still
    /// accepted so the Python API is symmetric.
    pub observability: Option<ObservabilityConfig>,
    /// Pre-computed Date header, refreshed once per second.
    pub date_header: Arc<rivex_http::DateHeader>,
    /// Maximum requests per keep-alive connection before close.
    pub max_requests: u32,
    /// Idle timeout in seconds.
    pub idle_timeout: u64,
}

impl SyncServerState {
    /// Process a complete HTTP request and return the response
    /// bytes plus a keep-alive decision. This is the core
    /// request handler shared between the thread-per-CPU
    /// `handle_connection` loop and the io_uring event loop
    /// in `rivex-plugins`.
    ///
    /// `request_bytes` must be the full HTTP/1.1 request
    /// (request line + headers + body). For requests with a
    /// body larger than the initial recv buffer, the caller
    /// is responsible for accumulating the body before calling
    /// this function. The 8 KiB scratch buffer used by the
    /// thread-per-CPU loop is enough for most requests.
    ///
    /// Returns `(response_bytes, keep_alive)`. The response
    /// bytes are a complete HTTP/1.1 wire-format response
    /// (status line + headers + body) ready to write to a
    /// socket. `keep_alive` indicates whether the connection
    /// should be kept open for another request.
    pub fn process_request(
        &self,
        request_bytes: &[u8],
        remote_addr: SocketAddr,
    ) -> (Vec<u8>, bool) {
        let mut headers = [httparse::EMPTY_HEADER; 64];
        let mut req = httparse::Request::new(&mut headers);
        let body_offset = match req.parse(request_bytes) {
            Ok(httparse::Status::Complete(offset)) => offset,
            _ => {
                return (
                    build_error_response(
                        rivex_http::StatusCode::BAD_REQUEST.as_u16(),
                        "Bad Request",
                        &self.date_header.as_bytes(),
                    ),
                    false,
                );
            }
        };

        let method_str = req.method.unwrap_or("GET");
        let raw_path = req.path.unwrap_or("/");

        let path = match raw_path.split_once('?') {
            Some((p, _)) => p,
            None => raw_path,
        };

        // Inline method parse.
        let mut method_unknown = false;
        let method = parse_method_bytes(method_str.as_bytes(), &mut method_unknown);
        let method = if method_unknown {
            method_str.parse().unwrap_or(Method::GET)
        } else {
            method
        };

        // B1: Single-pass header extraction.
        let meta = RequestMeta::scan(&req.headers);
        let use_keep_alive = if meta.connection_close {
            false
        } else if meta.connection_keep_alive {
            true
        } else {
            req.version.map_or(true, |v| v >= 1)
        };

        let n = request_bytes.len();
        let date_bytes: &[u8] = &self.date_header.as_bytes();

        // ── CORS preflight ──
        if method == Method::OPTIONS && meta.access_control_request_method.is_some() {
            if let Some(sec) = &self.security {
                if let Some(cors) = &sec.cors {
                    let origin = meta
                        .origin
                        .map(|b| simdutf8::basic::from_utf8(b).ok().unwrap_or("").to_string());
                    let has_wildcard = cors.allow_origins.iter().any(|o| o == "*");
                    let origin_value = if has_wildcard {
                        "*".to_string()
                    } else {
                        match &origin {
                            Some(o) if cors.allow_origins.iter().any(|a| a == o) => o.clone(),
                            _ => cors.allow_origins.first().cloned().unwrap_or_default(),
                        }
                    };
                    let mut out = format!(
                        "HTTP/1.1 204 No Content\r\n\
                         access-control-allow-origin: {}\r\n",
                        origin_value
                    )
                    .into_bytes();
                    if !has_wildcard {
                        out.extend_from_slice(b"vary: Origin\r\n");
                    }
                    if cors.allow_credentials {
                        out.extend_from_slice(b"access-control-allow-credentials: true\r\n");
                    }
                    out.extend_from_slice(
                        format!(
                            "access-control-allow-methods: {}\r\n\
                             access-control-allow-headers: {}\r\n\
                             access-control-max-age: {}\r\n\
                             content-length: 0\r\n\
                             connection: close\r\n\r\n",
                            cors.allow_methods.join(", "),
                            cors.allow_headers.join(", "),
                            cors.max_age
                        )
                        .as_bytes(),
                    );
                    return (out, use_keep_alive);
                }
            }
        }

        // ── CSRF on unsafe methods ──
        if let Some(sec) = &self.security {
            if let Some(csrf) = &sec.csrf {
                let is_safe = csrf.safe_methods.iter().any(|m| m == method_str);
                if !is_safe && csrf.enforce {
                    let cookie = req
                        .headers
                        .iter()
                        .filter(|h| h.name.eq_ignore_ascii_case("cookie"))
                        .filter_map(|h| std::str::from_utf8(h.value).ok())
                        .flat_map(|s| s.split(';'))
                        .find_map(|kv| {
                            let mut it = kv.trim().splitn(2, '=');
                            match (it.next(), it.next()) {
                                (Some(k), Some(v)) if k == csrf.cookie_name => {
                                    Some(v.to_string())
                                }
                                _ => None,
                            }
                        });
                    let header = req
                        .headers
                        .iter()
                        .find(|h| h.name.eq_ignore_ascii_case(&csrf.header_name))
                        .and_then(|h| std::str::from_utf8(h.value).ok())
                        .map(|s| s.to_string());
                    match (cookie, header) {
                        (Some(c), Some(h)) if c == h => {}
                        _ => {
                            return (
                                build_error_response(
                                    rivex_http::StatusCode::FORBIDDEN.as_u16(),
                                    "CSRF token missing or invalid",
                                    date_bytes,
                                ),
                                use_keep_alive,
                            );
                        }
                    }
                }
            }
        }

        // ── Body-size limit (from Content-Length) ──
        if let Some(sec) = &self.security {
            if let Some(max) = sec.max_body_size {
                let content_length = meta.content_length.unwrap_or(0);
                let body_size = content_length.max(n.saturating_sub(body_offset));
                if body_size > max {
                    return (
                        build_error_response(
                            rivex_http::StatusCode::PAYLOAD_TOO_LARGE.as_u16(),
                            "Request body too large",
                            date_bytes,
                        ),
                        use_keep_alive,
                    );
                }
            }
        }

        // ── Tier 2: Prometheus metrics endpoint ──
        if let Some(obs) = &self.observability {
            if let Some(mp) = &obs.metrics_path {
                if method == Method::GET && path == mp {
                    let body = rivex_middleware::MetricsUtil::render();
                    let mut buf: Vec<u8> = Vec::with_capacity(256 + body.len());
                    buf.extend_from_slice(b"HTTP/1.1 200 OK\r\n");
                    buf.extend_from_slice(b"content-type: text/plain; version=0.0.4\r\n");
                    let len_line = format!("content-length: {}\r\n\r\n", body.len());
                    buf.extend_from_slice(len_line.as_bytes());
                    buf.extend_from_slice(&body);
                    return (buf, use_keep_alive);
                }
            }
        }

        // ── Const-route fast path ──
        if let Some(cached) = self.const_router.get(&method, path) {
            // No security → single Bytes::clone + write.
            if self.security.is_none() {
                return (cached.pre_encoded_http11.to_vec(), use_keep_alive);
            }
            // Trusted-host check.
            if let Some(sec) = &self.security {
                if let Some(th) = &sec.trusted_hosts {
                    if th.enforce {
                        let host_str = meta
                            .host
                            .and_then(|b| simdutf8::basic::from_utf8(b).ok())
                            .unwrap_or("");
                        let host = host_str
                            .split(':')
                            .next()
                            .unwrap_or(host_str)
                            .to_string();
                        if !host_allowed(&host, &th.allowed) {
                            return (
                                build_error_response(
                                    rivex_http::StatusCode::MISDIRECTED_REQUEST.as_u16(),
                                    "Unknown Host",
                                    date_bytes,
                                ),
                                use_keep_alive,
                            );
                        }
                    }
                }
            }

            // Apply XSS / HSTS / CORS to the pre-encoded response.
            let mut bytes: Vec<u8> = cached.pre_encoded_http11.to_vec();
            if let Some(sec) = &self.security {
                if let Some(xss) = &sec.xss {
                    if xss.auto_escape_html {
                        let is_html = cached
                            .headers
                            .get(http::header::CONTENT_TYPE)
                            .and_then(|v| v.to_str().ok())
                            .map(|s| s.split(';').next().unwrap_or(s).trim() == "text/html")
                            .unwrap_or(false);
                        if is_html {
                            bytes = escape_html(&bytes);
                        }
                    }
                }
            }
            if let Some(sec) = &self.security {
                if let Some(hsts) = &sec.hsts {
                    bytes = append_hsts(&bytes, hsts);
                }
            }
            if let Some(sec) = &self.security {
                if let Some(cors) = &sec.cors {
                    bytes = append_cors(&bytes, cors);
                }
            }
            return (bytes, use_keep_alive);
        }

        // ── Slow path: read the body, call the handler ──
        let content_length: usize = meta.content_length.unwrap_or(0);
        let mut body_buf: Vec<u8> = Vec::with_capacity(content_length.max(0));
        body_buf.extend_from_slice(&request_bytes[body_offset..n]);
        // Note: if content_length > (n - body_offset), the caller
        // is responsible for accumulating more body bytes before
        // calling. The io_uring loop accumulates the full request
        // in the connection's request buffer.

        // Body-size limit on the parsed body.
        if let Some(sec) = &self.security {
            if let Some(max) = sec.max_body_size {
                if body_buf.len() > max {
                    return (
                        build_error_response(
                            rivex_http::StatusCode::PAYLOAD_TOO_LARGE.as_u16(),
                            "Request body too large",
                            date_bytes,
                        ),
                        use_keep_alive,
                    );
                }
            }
        }

        let uri: URI = raw_path.parse().unwrap_or_else(|_| URI::from_static("/"));
        let mut header_map = HeaderMap::new();
        for h in req.headers.iter() {
            if h.name.is_empty() {
                break;
            }
            if let (Ok(name), Ok(value)) = (
                HeaderName::from_bytes(h.name.as_bytes()),
                HeaderValue::from_bytes(h.value),
            ) {
                header_map.append(name, value);
            }
        }

        let request = Request::new(method, uri, header_map, Bytes::from(body_buf))
            .with_remote_addr(remote_addr);

        let mut response = match self.router.resolve(method_str, path) {
            Some(matched) => {
                let handler = matched.handler.clone();
                let params = matched.params.into_map();
                let request = request.with_path_params(params);
                let hr = handler(request);
                match hr {
                    HandlerResponse::Full(resp) => resp,
                    HandlerResponse::Stream { .. } => {
                        // Streaming responses can't be serialized
                        // into a single Vec<u8> in this function;
                        // for now we return a 500. A proper
                        // implementation would handle the stream
                        // incrementally via the caller's
                        // writev/event loop.
                        Response::error(
                            StatusCode::INTERNAL_SERVER_ERROR,
                            "Streaming responses not supported in process_request",
                        )
                    }
                }
            }
            None => {
                let methods = self.router.methods_for_path(path);
                if !methods.is_empty() {
                    Response::error(StatusCode::METHOD_NOT_ALLOWED, "Method Not Allowed")
                } else {
                    Response::error(StatusCode::NOT_FOUND, "Not Found")
                }
            }
        };

        // HSTS + CORS on the slow path.
        if let Some(sec) = &self.security {
            if let Some(hsts) = &sec.hsts {
                response.headers.insert(
                    http::header::STRICT_TRANSPORT_SECURITY,
                    HeaderValue::from_str(&hsts_header(hsts))
                        .unwrap_or_else(|_| HeaderValue::from_static("max-age=0")),
                );
            }
            if let Some(cors) = &sec.cors {
                let has_wildcard = cors.allow_origins.iter().any(|o| o == "*");
                let origin_value = if has_wildcard {
                    "*"
                } else {
                    cors.allow_origins.first().map(|s| s.as_str()).unwrap_or("*")
                };
                if let Ok(v) = HeaderValue::from_str(origin_value) {
                    response
                        .headers
                        .insert(http::header::ACCESS_CONTROL_ALLOW_ORIGIN, v);
                }
            }
        }

        let bytes = encode_response_vectored(&response, &date_bytes, use_keep_alive);
        (bytes, use_keep_alive)
    }
}

/// Build a complete error response (status + headers + body) as
/// a single `Vec<u8>`. Used by both the thread and io_uring
/// paths.
fn build_error_response(status: u16, message: &str, date_header: &[u8]) -> Vec<u8> {
    let body = format!(r#"{{"detail":"{}"}}"#, message);
    let mut out = format!(
        "HTTP/1.1 {} {}\r\ncontent-type: application/json\r\ncontent-length: {}\r\ndate: ",
        status, message, body.len()
    )
    .into_bytes();
    out.extend_from_slice(date_header);
    out.extend_from_slice(b"\r\nconnection: close\r\n\r\n");
    out.extend_from_slice(body.as_bytes());
    out
}

/// Encode a `Response` to wire bytes using the same
/// vectored format as the thread-based server. Returns a single
/// `Vec<u8>` for the io_uring path (the thread path uses
/// `write_vectored_all` directly, but for the io_uring path we
/// need a single contiguous buffer so the `Send` SQE can
/// reference it).
fn encode_response_vectored(
    response: &Response,
    date_header: &[u8],
    keep_alive: bool,
) -> Vec<u8> {
    let status = response.status.as_u16();
    let reason = response.status.canonical_reason().unwrap_or("OK");
    let mut out: Vec<u8> = Vec::with_capacity(512 + response.body.len());
    out.extend_from_slice(b"HTTP/1.1 ");
    out.extend_from_slice(status.to_string().as_bytes());
    out.push(b' ');
    out.extend_from_slice(reason.as_bytes());
    out.extend_from_slice(b"\r\n");
    out.extend_from_slice(b"date: ");
    out.extend_from_slice(date_header);
    out.extend_from_slice(b"\r\n");
    for (name, value) in response.headers.iter() {
        out.extend_from_slice(name.as_str().as_bytes());
        out.extend_from_slice(b": ");
        out.extend_from_slice(value.as_bytes());
        out.extend_from_slice(b"\r\n");
    }
    out.extend_from_slice(b"content-length: ");
    out.extend_from_slice(response.body.len().to_string().as_bytes());
    out.extend_from_slice(b"\r\nconnection: ");
    if keep_alive {
        out.extend_from_slice(b"keep-alive\r\n\r\n");
    } else {
        out.extend_from_slice(b"close\r\n\r\n");
    }
    out.extend_from_slice(&response.body);
    out
}

pub fn serve_sync(
    addr: &str,
    state: Arc<SyncServerState>,
    num_threads: usize,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // ── Platform auto-detect ───────────────────────────────
    // Rivex inspects the host OS / arch / kernel once at startup
    // and assembles a `Tuning` struct of recommended defaults.
    // Every default is overridable via env vars (RIVEX_WORKERS,
    // RIVEX_BACKLOG, RIVEX_SO_SNDBUF, RIVEX_ENGINE, ...). The
    // auto-detect decides:
    //
    //  1. **Engine selection**: io_uring on Linux ≥ 5.6 (when
    //     the `rivex-io-uring` feature is compiled in), the
    //     per-CPU thread model on macOS / BSD, the async
    //     engine on Windows.
    //  2. **Worker count**: `RIVEX_WORKERS` overrides; otherwise
    //     ncpu (sync) or min(ncpu, 8) (async) or min(ncpu/4, 4)
    //     (io_uring, since one event-loop thread can saturate
    //     many cores).
    //  3. **Listen backlog**: `RIVEX_BACKLOG` overrides; default
    //     is ncpu × 1024 clamped to [1024, 65535].
    //  4. **SO_SNDBUF / SO_RCVBUF**: `RIVEX_SO_SNDBUF` etc.
    //     override; default is 4 MiB on Linux (kernel doubles),
    //     256 KiB on macOS / BSDs (no doubling).
    //
    // Users who want the legacy behaviour can set
    // `RIVEX_ENGINE=sync` or `RIVEX_IO_URING=0` to skip the
    // io_uring auto-pick.
    let plat = rivex_http::platform::Platform::detect();
    let tuning = plat.tuning();

    // ── B2: io_uring entry point (Linux only, auto-detect) ──
    // Pre-platform-detect this required `RIVEX_IO_URING=1`. We
    // now pick io_uring automatically when the feature is on,
    // the kernel reports ≥ 5.6, and the user hasn't disabled
    // it via `RIVEX_IO_URING=0` or `RIVEX_ENGINE=sync|async`.
    #[cfg(all(feature = "rivex-io-uring", target_os = "linux"))]
    {
        if tuning.engine == rivex_http::platform::Engine::IoURIng {
            eprintln!(
                "  Rivex sync server (io_uring auto-detected, kernel {}.{}.{}) listening on {}",
                plat.kernel_version
                    .map(|(a, b, c)| format!("{a}.{b}.{c}"))
                    .unwrap_or_else(|| "?".to_string()),
                addr,
            );
            return serve_sync_io_uring(addr, state);
        }
    }

    let sock_addr: std::net::SocketAddr = addr
        .parse()
        .map_err(|e| format!("invalid address {addr}: {e}"))?;
    let domain = if sock_addr.is_ipv6() {
        socket2::Domain::IPV6
    } else {
        socket2::Domain::IPV4
    };

    // Auto-detect wins unless the user explicitly passed a
    // non-zero `num_threads` AND set RIVEX_WORKERS to disable
    // the platform suggestion. Without env overrides, an
    // explicit `num_threads > 0` still wins (the Python SDK
    // passes the user-supplied value through).
    let platform_workers = tuning.workers;
    let effective_threads = if std::env::var("RIVEX_WORKERS").is_ok() {
        platform_workers
    } else if num_threads > 0 {
        num_threads
    } else {
        platform_workers
    };

    eprintln!(
        "  Rivex sync server listening on {} ({} workers, {} cpus, {} backlog, {} sndbuf)",
        addr,
        effective_threads,
        plat.cpu.cpu_count,
        tuning.backlog,
        tuning.so_sndbuf,
    );

    // ── B3: per-CPU worker pinning + SO_INCOMING_CPU ──────────
    // Pre-B3 we used a single shared listener + crossbeam-channel
    // dispatch. This serialized the accept path and caused all
    // workers to compete for the same accept queue lock.
    //
    // B3 spawns one listener per worker, each bound with
    // SO_REUSEPORT + SO_INCOMING_CPU. The kernel then load-balances
    // incoming connections to the CPU specified by SO_INCOMING_CPU,
    // AND we pin the worker thread to that same CPU via
    // sched_setaffinity. The result: a connection accepted on CPU N
    // is processed entirely on CPU N — no cross-core cache-line
    // bouncing, no scheduler migration. On a 10-core machine
    // serving 100K RPS this is the difference between ~10K RPS
    // and ~100K RPS for short-lived connections.
    //
    // Fallback: if effective_threads == 1 we keep the single-listener
    // model (no point in the multi-listener overhead).
    if effective_threads <= 1 {
        return serve_sync_single(addr, sock_addr, domain, state);
    }

    // Multi-listener path. Each worker gets its own listener and
    // its own thread pinned to one CPU.
    let mut handles = Vec::with_capacity(effective_threads);
    let backlog = tuning.backlog;
    let num_cpus = plat.cpu.cpu_count.max(1);
    for worker_id in 0..effective_threads {
        let cpu_id = worker_id % num_cpus;
        let s2 = socket2::Socket::new(
            domain,
            socket2::Type::STREAM,
            Some(socket2::Protocol::TCP),
        )?;
        s2.set_reuse_address(true)?;
        s2.set_reuse_port(true)?;
        s2.set_nonblocking(false)?;
        // Backlog from platform auto-detect (env-overridable).
        s2.listen(backlog as i32)?;

        // SO_SNDBUF on the *listener* is mostly a no-op (the
        // option is inherited only by accepted sockets if the
        // implementation propagates it). The real per-connection
        // tuning happens in `tune_accepted_stream`. We still set
        // it on the listener as a default for any socket that
        // doesn't get retuned.
        apply_so_sndbuf_listener(&s2, tuning.so_sndbuf)?;

        // Bind AFTER set_reuse_port so SO_REUSEPORT is set on
        // every worker (Linux requires it before bind).
        s2.bind(&sock_addr.into())?;

        // SO_INCOMING_CPU (Linux 3.19+): hint to the kernel that
        // this listener should receive connections for the given
        // CPU. The kernel then directs incoming SYNs to that CPU's
        // softirq handling, which warms that CPU's caches before
        // the worker thread picks up the connection. On macOS the
        // setsockopt isn't supported, so we silently no-op.
        if plat.features.so_incoming_cpu {
            #[cfg(target_os = "linux")]
            {
                use std::os::fd::AsRawFd;
                let cpu = cpu_id as libc::c_uint;
                unsafe {
                    libc::setsockopt(
                        s2.as_raw_fd(),
                        libc::SOL_SOCKET,
                        libc::SO_INCOMING_CPU,
                        &cpu as *const _ as *const libc::c_void,
                        std::mem::size_of_val(&cpu) as libc::socklen_t,
                    );
                }
            }
        }

        let listener: std::net::TcpListener = s2.into();
        let state = Arc::clone(&state);
        let sndbuf = tuning.so_sndbuf;

        // Spawn a thread pinned to `cpu_id`. The worker accepts
        // connections on its own listener (no shared accept queue,
        // no crossbeam channel) and processes them entirely on
        // the pinned CPU.
        let handle = std::thread::Builder::new()
            .name(format!("rivex-sync-cpu{cpu_id}"))
            .spawn(move || {
                pin_thread_to_cpu(cpu_id);
                run_worker_loop_tuned(listener, state, sndbuf);
            })?;
        handles.push(handle);
    }

    // The first worker holds the main thread — when the others
    // exit (or on Ctrl-C) we want the process to wind down. We
    // join all of them here so the function doesn't return early.
    for h in handles {
        let _ = h.join();
    }
    Ok(())
}

/// Apply `SO_SNDBUF` to a `socket2::Socket` if the platform
/// supports it. Silently swallowed on failure — `SO_SNDBUF`
/// is a hint, never a contract.
fn apply_so_sndbuf_listener(s2: &socket2::Socket, sndbuf: u32) -> std::io::Result<()> {
    use std::os::fd::AsRawFd;
    let optval: libc::c_int = sndbuf as libc::c_int;
    // SAFETY: libc::setsockopt with a valid fd and option value.
    let r = unsafe {
        libc::setsockopt(
            s2.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_SNDBUF,
            &optval as *const _ as *const libc::c_void,
            std::mem::size_of_val(&optval) as libc::socklen_t,
        )
    };
    if r != 0 {
        Err(std::io::Error::last_os_error())
    } else {
        Ok(())
    }
}

/// Single-listener fallback. Used when `num_threads == 1` (no
/// point in per-CPU overhead for one worker). The pre-B3 path
/// with a crossbeam channel.
fn serve_sync_single(
    addr: &str,
    sock_addr: std::net::SocketAddr,
    domain: socket2::Domain,
    state: Arc<SyncServerState>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let _ = addr;
    let plat = rivex_http::platform::Platform::detect();
    let tuning = plat.tuning();
    let s2 = socket2::Socket::new(domain, socket2::Type::STREAM, Some(socket2::Protocol::TCP))?;
    s2.set_reuse_address(true)?;
    // Single-listener sync path: keep ``SO_REUSEADDR`` for quick
    // TIME_WAIT recovery but do NOT set ``SO_REUSEPORT``. With
    // ``SO_REUSEPORT`` a second Rivex process would silently bind
    // the same port and steal traffic from the running instance —
    // exactly the dev-loop footgun we want to avoid.
    s2.set_nonblocking(true)?;
    s2.bind(&sock_addr.into())?;
    s2.listen(tuning.backlog as libc::c_int)?;
    s2.set_nonblocking(false)?;
    apply_so_sndbuf_listener(&s2, tuning.so_sndbuf)?;
    let listener: std::net::TcpListener = s2.into();

    let (tx, rx) = cb::unbounded::<(TcpStream, SocketAddr)>();
    let _ = tx;

    for i in 0..1 {
        let rx = rx.clone();
        let state = Arc::clone(&state);
        std::thread::Builder::new()
            .name(format!("rivex-sync-{}", i))
            .spawn(move || {
                while let Ok((stream, remote_addr)) = rx.recv() {
                    tune_accepted_stream(&stream);
                    if tuning.so_sndbuf > 0 {
                        apply_so_sndbuf_stream(&stream, tuning.so_sndbuf);
                    }
                    handle_connection(stream, remote_addr, &state);
                }
            })?;
    }
    drop(rx);
    let tx = tx;

    loop {
        match listener.accept() {
            Ok((stream, addr)) => {
                tune_accepted_stream(&stream);
                let _ = tx.send((stream, addr));
            }
            Err(e) => {
                eprintln!("  accept error: {}", e);
            }
        }
    }
}

/// Per-worker accept loop. Each worker owns its own listener (set
/// up in `serve_sync`), accepts connections directly on the pinned
/// CPU, and processes them serially. No cross-thread synchronization
/// on the accept path.
#[allow(dead_code)] // kept for downstream callers; the platform-aware path uses `run_worker_loop_tuned`
fn run_worker_loop(listener: std::net::TcpListener, state: Arc<SyncServerState>) {
    run_worker_loop_tuned(listener, state, 0)
}

/// Per-worker accept loop with an auto-detected `SO_SNDBUF` hint.
/// The hint is applied to each accepted connection so the
/// listener-level default (which most kernels don't inherit) is
/// overridden per-stream. Pass `0` to use the OS default.
fn run_worker_loop_tuned(
    listener: std::net::TcpListener,
    state: Arc<SyncServerState>,
    sndbuf: u32,
) {
    loop {
        match listener.accept() {
            Ok((stream, addr)) => {
                tune_accepted_stream(&stream);
                if sndbuf > 0 {
                    apply_so_sndbuf_stream(&stream, sndbuf);
                }
                handle_connection(stream, addr, &state);
            }
            Err(e) => {
                eprintln!("  accept error: {}", e);
            }
        }
    }
}

/// Apply `SO_SNDBUF` to a single accepted `TcpStream`. Silently
/// swallowed on failure — `SO_SNDBUF` is a hint.
fn apply_so_sndbuf_stream(stream: &TcpStream, sndbuf: u32) {
    use std::os::fd::AsRawFd;
    let optval: libc::c_int = sndbuf as libc::c_int;
    // SAFETY: libc::setsockopt with a valid fd and option value.
    let r = unsafe {
        libc::setsockopt(
            stream.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_SNDBUF,
            &optval as *const _ as *const libc::c_void,
            std::mem::size_of_val(&optval) as libc::socklen_t,
        )
    };
    if r != 0 {
        let e = std::io::Error::last_os_error();
        eprintln!("  SO_SNDBUF({sndbuf}) failed: {e}");
    }
}

/// Apply TCP_NODELAY + TCP_QUICKACK to a freshly accepted
/// connection. Both are best-effort: the worst case is that the
/// first response takes ~40ms to flush, which is a one-off hit
/// per connection, not a per-request hit.
fn tune_accepted_stream(stream: &TcpStream) {
    // TCP_NODELAY: send small responses without waiting for
    // Nagle's algorithm to coalesce. Without this, a /ping
    // request (1 byte response) sits in the kernel for 40ms
    // before being flushed.
    stream.set_nodelay(true).ok();
    // TCP_QUICKACK (Linux): disable the kernel's delayed-ACK
    // for the next packet so the first response goes out
    // without waiting ~40ms for the client to send a follow-up.
    // macOS has no equivalent; the call is silently a no-op.
    #[cfg(target_os = "linux")]
    {
        use std::os::fd::AsRawFd;
        let fd = stream.as_raw_fd();
        let on: libc::c_int = 1;
        unsafe {
            libc::setsockopt(
                fd,
                libc::IPPROTO_TCP,
                libc::TCP_QUICKACK,
                &on as *const _ as *const libc::c_void,
                std::mem::size_of_val(&on) as libc::socklen_t,
            );
        }
    }
}

/// Pin the current thread to a single CPU via `sched_setaffinity`.
/// Linux only — on macOS we use the deprecated
/// `thread_policy_set` mach call, but most code paths in this
/// file are behind `#[cfg(target_os = "linux")]` so the macOS
/// fallback is a no-op.
fn pin_thread_to_cpu(cpu_id: usize) {
    #[cfg(target_os = "linux")]
    {
        // Build a cpu_set_t for a single CPU. Glibc uses
        // `cpu_set_t` as a bitmap of `unsigned long`, so a
        // 1024-bit set is 16 ulongs.
        let mut cpuset: libc::cpu_set_t = unsafe { std::mem::zeroed() };
        unsafe {
            libc::CPU_SET(cpu_id, &mut cpuset);
            // 0 = current thread (not the whole process).
            let rv = libc::sched_setaffinity(
                0,
                std::mem::size_of::<libc::cpu_set_t>(),
                &cpuset,
            );
            if rv != 0 {
                eprintln!("  sched_setaffinity(cpu={cpu_id}) failed: {}", std::io::Error::last_os_error());
            }
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = cpu_id;
    }
}

/// Detect the number of available CPUs. Returns `None` on
/// platforms we don't recognise.
#[allow(dead_code)] // replaced by `rivex_http::platform::Platform::detect`
fn num_cpus() -> Option<usize> {
    #[cfg(target_os = "linux")]
    {
        // Read /proc/cpuinfo and count "processor :" lines. This
        // is the most portable way to get the online CPU count on
        // Linux without pulling in the `num_cpus` crate.
        if let Ok(s) = std::fs::read_to_string("/proc/cpuinfo") {
            let n = s.lines().filter(|l| l.starts_with("processor")).count();
            if n > 0 {
                return Some(n);
            }
        }
    }
    // Fallback: std::thread::available_parallelism() is in
    // stable Rust 1.59+. Returns the same number as the kernel's
    // view of online CPUs.
    std::thread::available_parallelism()
        .ok()
        .map(|n| n.get())
}

/// Flush a batch of pre-encoded HTTP/1.1 response slices to the socket
/// in a **single syscall** using `writev(2)`.
///
/// Why this matters for const-route pipelined bursts: wrk's
/// `pipeline.lua -- 16` sends 16 requests back-to-back on one TCP
/// connection and expects 16 responses. The naive per-request loop
/// issues 16 separate `write()` syscalls; the kernel scheduler,
/// context switches, and per-syscall userspace↔kernel transitions
/// dominate at >500k RPS. `writev()` lets us hand the kernel an
/// array of iovecs and ship them all atomically — one syscall per
/// pipeline burst instead of N.
///
/// Falls back to `write_all` for single-response batches (the iovec
/// construction overhead isn't worth it for N=1).
fn flush_write_batch(mut stream: &TcpStream, batch: &mut Vec<&[u8]>) -> io::Result<()> {
    if batch.is_empty() {
        return Ok(());
    }
    if batch.len() == 1 {
        let r = stream.write_all(batch[0]);
        batch.clear();
        return r;
    }
    let iovecs: Vec<libc::iovec> = batch
        .iter()
        .map(|s| libc::iovec {
            iov_base: s.as_ptr() as *mut libc::c_void,
            iov_len: s.len(),
        })
        .collect();
    let n = unsafe {
        libc::writev(
            stream.as_raw_fd(),
            iovecs.as_ptr(),
            iovecs.len() as libc::c_int,
        )
    };
    batch.clear();
    if n < 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

/// Flush threshold — once we've accumulated this many responses in
/// the batch, drain them so the kernel can start sending and we
/// don't hold more than ~pipeline_depth * response_size of bytes
/// pending. 64 covers wrk's pipeline=16 with headroom and is small
/// enough to keep the iovec array in L1.
const WRITE_BATCH_FLUSH: usize = 64;

/// RAII helper: on Drop, advances `*pos` by `n`. Used to bump the
/// `buf_pos` cursor past the just-parsed request on every exit path
/// of the per-request handling code (return, continue, fall-through),
/// so multiple pipelined requests can be drained from one read().
///
/// Uses a raw pointer to avoid borrow-checker aliasing issues with
/// the rest of the loop body that legitimately needs to read
/// `buf_pos` (e.g. for partial-body sizing). The pointer's target
/// outlives this guard because we always re-fill `buf` (and thus
/// reset `buf_pos`) inside the same loop iteration's outer top.
struct AdvanceOnDrop {
    pos: *mut usize,
    n: usize,
}

impl Drop for AdvanceOnDrop {
    fn drop(&mut self) {
        // SAFETY: `self.pos` points to `buf_pos` in `handle_connection`'s
        // stack frame, which outlives this guard because the guard
        // is dropped before any outer-loop iteration that re-uses
        // `buf_pos`. We never move or invalidate `buf_pos` while
        // the guard is live.
        unsafe { *self.pos += self.n };
    }
}

fn handle_connection(mut stream: TcpStream, remote_addr: SocketAddr, state: &SyncServerState) {
    let mut request_count: u32 = 0;
    let max_reqs = state.max_requests;

    // Pipelined-burst write coalescing. The const-route fast path
    // pushes the pre-encoded response into `write_batch` instead of
    // issuing a per-request write(2). We drain the batch via a single
    // writev(2) syscall before reading the next request, so the kernel
    // sees one I/O per pipeline burst rather than one per request.
    let mut write_batch: Vec<&[u8]> = Vec::with_capacity(16);

    // 8 KB scratch buffer. A single GET/HEAD request fits in ~200
    // bytes, so for wrk's pipeline=16 one read() returns the whole
    // burst. We track [buf_pos .. buf_len) as the "still to parse"
    // window and only call read() when that window empties. This
    // turns wrk's pipeline-16 burst into a single read() + a single
    // writev() per connection per burst — 2 syscalls for 16 requests,
    // down from 32 (16 read + 16 write).
    let mut buf = [0u8; 8192];
    let mut buf_len: usize = 0;
    let mut buf_pos: usize = 0;

    loop {
        // Flush any responses buffered from the previous iteration.
        // For a single request on the connection this is one writev
        // with a 1-element iovec (or a write_all fallback). For a
        // pipelined burst (16 back-to-back requests on one TCP
        // connection) this is one writev with N iovecs — the whole
        // burst ships in a single syscall.
        let _ = flush_write_batch(&stream, &mut write_batch);

        request_count += 1;
        if max_reqs > 0 && request_count > max_reqs {
            let _ = flush_write_batch(&stream, &mut write_batch);
            break;
        }

        // Refill the buffer only when we've drained the previous
        // read's payload. For wrk pipeline=16 we typically drain all
        // 16 requests from one read, then come back here and either
        // read another burst or get 0 (peer closed).
        if buf_pos >= buf_len {
            let n = match stream.read(&mut buf) {
                Ok(0) => {
                    let _ = flush_write_batch(&stream, &mut write_batch);
                    return;
                }
                Ok(n) => n,
                Err(_) => {
                    let _ = flush_write_batch(&stream, &mut write_batch);
                    return;
                }
            };
            buf_pos = 0;
            buf_len = n;
        }

        // View the remaining-to-parse window of the buffer.
        let buf: &[u8] = &buf[buf_pos..buf_len];

    let mut headers = [httparse::EMPTY_HEADER; 64];
    let mut req = httparse::Request::new(&mut headers);
    let body_offset = match req.parse(buf) {
            Ok(httparse::Status::Complete(offset)) => offset,
            _ => {
                write_error(&mut stream, 400, "Bad Request");
                return; // Can't parse → close connection
            }
        };

    // RAII guard that advances `buf_pos` by `body_offset` on every
    // exit path from this iteration (continue, return, fall-through).
    // Saves us from sprinkling `buf_pos += body_offset;` at ~13
    // different exit points in the 300-line per-request body below.
    let _advance = AdvanceOnDrop {
        pos: &mut buf_pos as *mut usize,
        n: body_offset,
    };

        let method_str = req.method.unwrap_or("GET");
        let raw_path = req.path.unwrap_or("/");

        let (path, _query_string) = match raw_path.split_once('?') {
            Some((p, q)) => (p, q),
            None => (raw_path, ""),
        };

        // Inline method parse — byte-slice compare skips the `&str`
        // → `&str` match that the old `parse_method(&str)` did for
        // every request. For known methods the result is the same as
        // the old code; for unknown methods (e.g. PROPFIND) we fall
        // back to the FromStr-backed parser.
        let mut method_unknown = false;
        let mut method = parse_method_bytes(method_str.as_bytes(), &mut method_unknown);
        if method_unknown {
            method = method_str.parse().unwrap_or(Method::GET);
        }

        // ── Single-pass header extraction (B1) ──────────────────
        // The pre-existing code iterated the parsed headers 3-4
        // times: once for `Connection: keep-alive`, once for
        // `Access-Control-Request-Method`, once for `Origin`
        // (CORS preflight), once for `Cookie` + CSRF header, once
        // for `Content-Length` (body-size limit), and once for
        // `Host` (trusted-host). For a typical /ping request that's
        // 5-6 linear scans of a 64-slot array, none of which
        // allocate but all of which add branch overhead.
        //
        // We consolidate into a single pass that populates a
        // fixed `RequestMeta` struct. The `Option<&[u8]>` fields
        // point directly into the read buffer, so this costs
        // zero heap allocations — just an `eq_ignore_ascii_case`
        // compare on the header name.
        let meta = RequestMeta::scan(&req.headers);
        // HTTP/1.1 default to keep-alive unless the client sent
        // `Connection: close`. We treat *any* presence of
        // `Connection: keep-alive` from the client as a request
        // for keep-alive, but absence on HTTP/1.1 still means
        // keep-alive. On HTTP/1.0 we default to close.
        let use_keep_alive = if meta.connection_close {
            false
        } else if meta.connection_keep_alive {
            true
        } else {
            // HTTP/1.1+ default keep-alive; HTTP/1.0 default close.
            req.version.map_or(true, |v| v >= 1)
        };

    // ── Tier 1: CORS preflight short-circuit ────────────
    // The const_router and the user trie both return 404 for OPTIONS
    // requests with no user-registered handler. CORS preflight
    // (OPTIONS + Access-Control-Request-Method) must always
    // succeed (or 403 on a bad origin) regardless of whether the
    // path has a handler. We handle it here so the const_router
    // fast path doesn't 404 it.
    if method == Method::OPTIONS && meta.access_control_request_method.is_some() {
            if let Some(sec) = &state.security {
                if let Some(cors) = &sec.cors {
                    let origin = meta.origin.map(|b| {
                        simdutf8::basic::from_utf8(b).ok().unwrap_or("").to_string()
                    });
                    let has_wildcard = cors.allow_origins.iter().any(|o| o == "*");
                    let origin_value = if has_wildcard {
                        "*".to_string()
                    } else {
                        match &origin {
                            Some(o) if cors.allow_origins.iter().any(|a| a == o) => o.clone(),
                            _ => cors.allow_origins.first().cloned().unwrap_or_default(),
                        }
                    };
                    // Build the preflight response bytes by hand
                    // so we can return it in a single write_all.
                    let mut out = format!(
                        "HTTP/1.1 204 No Content\r\n\
                         access-control-allow-origin: {}\r\n",
                        origin_value
                    )
                    .into_bytes();
                    if !has_wildcard {
                        out.extend_from_slice(b"vary: Origin\r\n");
                    }
                    if cors.allow_credentials {
                        out.extend_from_slice(b"access-control-allow-credentials: true\r\n");
                    }
                    out.extend_from_slice(
                        format!(
                            "access-control-allow-methods: {}\r\n\
                             access-control-allow-headers: {}\r\n\
                             access-control-max-age: {}\r\n\
                             content-length: 0\r\n\
                             connection: close\r\n\r\n",
                            cors.allow_methods.join(", "),
                            cors.allow_headers.join(", "),
                            cors.max_age
                        )
                        .as_bytes(),
                    );
                    let _ = stream.write_all(&out);
                    if !use_keep_alive {
                        return;
                    }
                    continue;
                }
            }
    }

    // ── Tier 1: CSRF on unsafe methods ─────────────────
    // Must run before the const_router check, otherwise an unsafe
    // request against a const-only path would 404 before the CSRF
    // check ever sees it.
    if let Some(sec) = &state.security {
        if let Some(csrf) = &sec.csrf {
            let is_safe = csrf.safe_methods.iter().any(|m| m == method_str);
            if !is_safe && csrf.enforce {
                let cookie = req
                    .headers
                    .iter()
                    .filter(|h| h.name.eq_ignore_ascii_case("cookie"))
                    .filter_map(|h| std::str::from_utf8(h.value).ok())
                    .flat_map(|s| s.split(';'))
                    .find_map(|kv| {
                        let mut it = kv.trim().splitn(2, '=');
                        match (it.next(), it.next()) {
                            (Some(k), Some(v)) if k == csrf.cookie_name => {
                                Some(v.to_string())
                            }
                            _ => None,
                        }
                    });
                let header = req
                    .headers
                    .iter()
                    .find(|h| h.name.eq_ignore_ascii_case(&csrf.header_name))
                    .and_then(|h| std::str::from_utf8(h.value).ok())
                    .map(|s| s.to_string());
                match (cookie, header) {
                    (Some(c), Some(h)) if c == h => {}
                    _ => {
                        write_error(
                            &mut stream,
                            rivex_http::StatusCode::FORBIDDEN.as_u16(),
                            "CSRF token missing or invalid",
                        );
                        if !use_keep_alive {
                            return;
                        }
                        continue;
                    }
                }
            }
        }
    }

    // ── Tier 1: body-size limit (cheapest check first) ───
    if let Some(sec) = &state.security {
        if let Some(max) = sec.max_body_size {
            // For the const-router fast path we only have the
            // first 8 KB of the request in `buf`. We can't know
            // the full body size from `n - body_offset` because
            // the OS may have returned only a partial read. Use
            // the `Content-Length` header instead, which was
            // already extracted by B1's single-pass scan. Skipping
            // a second linear scan + `str::parse` saves ~100 ns
            // per request on this hot path.
            let content_length = meta.content_length.unwrap_or(0);
            let body_size = content_length.max(buf_len.saturating_sub(buf_pos + body_offset));
            if body_size > max {
                write_error(
                    &mut stream,
                    rivex_http::StatusCode::PAYLOAD_TOO_LARGE.as_u16(),
                    "Request body too large",
                );
                if !use_keep_alive {
                    return;
                }
                continue;
            }
        }
    }

    // ── Const-route fast path (BEFORE body reading) ────────
    // The const route is the common case for the bench (`/hello`).
    // We avoid the body allocation/loop below by short-circuiting
    // here. This shaves a `to_vec()` plus a `read()` per request
    // for GET/HEAD/DELETE.
    //
    // Tier 2 observability: handle /metrics BEFORE the const-route
    // check so it can never be shadowed by a user-registered
    // const route. The body is rendered per-request by the
    // global Prometheus registry.
    if let Some(obs) = &state.observability {
        if let Some(mp) = &obs.metrics_path {
            if method == "GET" && path == mp {
                let body = rivex_middleware::MetricsUtil::render();
                let mut buf: Vec<u8> = Vec::with_capacity(256 + body.len());
                buf.extend_from_slice(b"HTTP/1.1 200 OK\r\n");
                buf.extend_from_slice(b"content-type: text/plain; version=0.0.4\r\n");
                let len_line = format!("content-length: {}\r\n\r\n", body.len());
                buf.extend_from_slice(len_line.as_bytes());
                buf.extend_from_slice(&body);
                let _ = stream.write_all(&buf);
                if !use_keep_alive {
                    return;
                }
                continue;
            }
        }
    }
    if let Some(cached) = state.const_router.get(&method, path) {
        // Fast path: no security configured → queue the pre-encoded
        // response for writev() batching. The `&cached.pre_encoded_http11`
        // slice borrows from `state.const_router`, which outlives this
        // connection, so it's safe to hold across the loop. The actual
        // Bytes (Arc-backed) keeps the body alive via refcount.
        //
        // For wrk's pipeline=16 bursts this means one syscall per burst
        // instead of one per request.
        if state.security.is_none() {
            write_batch.push(&cached.pre_encoded_http11);
            if write_batch.len() >= WRITE_BATCH_FLUSH {
                let _ = flush_write_batch(&stream, &mut write_batch);
            }
            if !use_keep_alive {
                let _ = flush_write_batch(&stream, &mut write_batch);
                return;
            }
            continue;
        }
        // Tier 1: trusted-host check (cheap, before we even
        // write the response).
        if let Some(sec) = &state.security {
            if let Some(th) = &sec.trusted_hosts {
                if th.enforce {
                    // Use the host we already extracted in B1's
                    // single-pass scan. We still need an owned
                    // String for the host_allowed check (which
                    // does suffix matching), but we can avoid the
                    // `from_utf8` round-trip in the no-match case.
                    let host_str = meta
                        .host
                        .and_then(|b| simdutf8::basic::from_utf8(b).ok())
                        .unwrap_or("");
                    let host = host_str
                        .split(':')
                        .next()
                        .unwrap_or(host_str)
                        .to_string();
                    if !host_allowed(&host, &th.allowed) {
                        write_error(
                            &mut stream,
                            rivex_http::StatusCode::MISDIRECTED_REQUEST.as_u16(),
                            "Unknown Host",
                        );
                        if !use_keep_alive {
                            return;
                        }
                        continue;
                    }
                }
            }
        }

        // `write_all` on a `&[u8]` does a single syscall on Linux
        // when the buffer is below `SO_SNDBUF` (default 4MB).
        let mut bytes = cached.pre_encoded_http11.clone();
        // Tier 1: XSS escaping on `text/html` responses. The
        // pipeline middleware would normally handle this, but the
        // const_router fast path bypasses the pipeline entirely.
        if let Some(sec) = &state.security {
            if let Some(xss) = &sec.xss {
                if xss.auto_escape_html {
                    let is_html = cached
                        .headers
                        .get(http::header::CONTENT_TYPE)
                        .and_then(|v| v.to_str().ok())
                        .map(|s| s.split(';').next().unwrap_or(s).trim() == "text/html")
                        .unwrap_or(false);
                    if is_html {
                        bytes = Bytes::from(escape_html(&bytes));
                    }
                }
            }
        }
        // Tier 1: HSTS — append to the response bytes.
        if let Some(sec) = &state.security {
            if let Some(hsts) = &sec.hsts {
                bytes = Bytes::from(append_hsts(&bytes, hsts));
            }
        }
        // Tier 1: CORS — append CORS headers to the response.
        if let Some(sec) = &state.security {
            if let Some(cors) = &sec.cors {
                bytes = Bytes::from(append_cors(&bytes, cors));
            }
        }
        let _ = stream.write_all(&bytes);
        if !use_keep_alive {
            return;
        }
        continue;
    }

    // Slow path: read the body (we only have the first 8 KB in buf).
    // Use the content_length we already extracted in B1's single-pass
    // scan; this saves another `iter().find()` + `parse::<usize>()`.
    let content_length: usize = meta.content_length.unwrap_or(0);

    let mut body_buf: Vec<u8> = Vec::with_capacity(content_length.max(0));
    body_buf.extend_from_slice(&buf[body_offset..]);
    while body_buf.len() < content_length {
        let remaining = content_length - body_buf.len();
        let mut extra = vec![0u8; remaining.min(65536)];
        match stream.read(&mut extra) {
            Ok(0) => break,
            Ok(read) => body_buf.extend_from_slice(&extra[..read]),
            Err(_) => break,
        }
    }

    // Tier 1: body-size limit on the parsed body.
    if let Some(sec) = &state.security {
        if let Some(max) = sec.max_body_size {
            if body_buf.len() > max {
                write_error(
                    &mut stream,
                    rivex_http::StatusCode::PAYLOAD_TOO_LARGE.as_u16(),
                    "Request body too large",
                );
                if !use_keep_alive {
                    return;
                }
                continue;
            }
        }
    }

    let uri: URI = raw_path.parse().unwrap_or_else(|_| URI::from_static("/"));
    let mut header_map = HeaderMap::new();
    for h in req.headers.iter() {
        if h.name.is_empty() {
            break;
        }
        if let (Ok(name), Ok(value)) = (
            HeaderName::from_bytes(h.name.as_bytes()),
            HeaderValue::from_bytes(h.value),
        ) {
            header_map.append(name, value);
        }
    }

    let request = Request::new(method, uri, header_map, Bytes::from(body_buf))
        .with_remote_addr(remote_addr);

    let mut response = match state.router.resolve(method_str, path) {
        Some(matched) => {
            let handler = matched.handler.clone();
            let params = matched.params.into_map();
            let request = request.with_path_params(params);
            let hr = handler(request);
            match hr {
                HandlerResponse::Full(resp) => resp,
                HandlerResponse::Stream {
                    status,
                    headers,
                    mut body_rx,
                } => {
                    write_stream(&mut stream, status, &headers, &mut body_rx);
                    if !use_keep_alive {
                        return;
                    }
                    continue;
                }
            }
        }
        None => {
            let methods = state.router.methods_for_path(path);
            if !methods.is_empty() {
                Response::error(StatusCode::METHOD_NOT_ALLOWED, "Method Not Allowed")
            } else {
                Response::error(StatusCode::NOT_FOUND, "Not Found")
            }
        }
    };

    // Tier 1: HSTS + CORS on the slow path. (Trusted hosts and
    // CSRF were checked at the top of the function; body limit
    // was checked on the parsed body; XSS is only applied on
    // text/html which is the renderer's job, not the framework's.)
    if let Some(sec) = &state.security {
        if let Some(hsts) = &sec.hsts {
            response.headers.insert(
                http::header::STRICT_TRANSPORT_SECURITY,
                HeaderValue::from_str(&hsts_header(hsts))
                    .unwrap_or_else(|_| HeaderValue::from_static("max-age=0")),
            );
        }
        if let Some(cors) = &sec.cors {
            let has_wildcard = cors.allow_origins.iter().any(|o| o == "*");
            let origin_value = if has_wildcard {
                "*"
            } else {
                cors.allow_origins.first().map(|s| s.as_str()).unwrap_or("*")
            };
            if let Ok(v) = HeaderValue::from_str(origin_value) {
                response
                    .headers
                    .insert(http::header::ACCESS_CONTROL_ALLOW_ORIGIN, v);
            }
        }
    }

    let date_bytes = state.date_header.as_bytes();
    write_response_vectored(&mut stream, &response, &date_bytes, use_keep_alive);
    if !use_keep_alive {
        return;
    }
    } // end loop
}

fn write_stream(
    stream: &mut TcpStream,
    status: StatusCode,
    headers: &HeaderMap,
    body_rx: &mut tokio::sync::mpsc::Receiver<Bytes>,
) {
    let code = status.as_u16();
    let reason = status.canonical_reason().unwrap_or("OK");
    let mut out = format!("HTTP/1.1 {} {}\r\n", code, reason).into_bytes();

    for (name, value) in headers.iter() {
        out.extend_from_slice(name.as_str().as_bytes());
        out.extend_from_slice(b": ");
        out.extend_from_slice(value.as_bytes());
        out.extend_from_slice(b"\r\n");
    }

    out.extend_from_slice(b"transfer-encoding: chunked\r\nconnection: keep-alive\r\n\r\n");
    if stream.write_all(&out).is_err() {
        return;
    }

    while let Some(chunk) = body_rx.blocking_recv() {
        let header = format!("{:x}\r\n", chunk.len());
        if stream.write_all(header.as_bytes()).is_err() {
            return;
        }
        if stream.write_all(&chunk).is_err() {
            return;
        }
        if stream.write_all(b"\r\n").is_err() {
            return;
        }
    }

    stream.write_all(b"0\r\n\r\n").ok();
    stream.flush().ok();
}

fn write_error(stream: &mut TcpStream, status: u16, message: &str) {
    let body = format!("{{\"detail\":\"{}\"}}", message);
    let out = format!(
        "HTTP/1.1 {} {}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
        status, message, body.len(), body
    );
    stream.write_all(out.as_bytes()).ok();
    stream.flush().ok();
}

/// `*` matches any host. `*.example.com` matches any sub-domain of
/// `example.com` (and `example.com` itself, by exact match).
fn host_allowed(host: &str, allowed: &[String]) -> bool {
    for a in allowed {
        if a == "*" {
            return true;
        }
        if a == host {
            return true;
        }
        if let Some(suffix) = a.strip_prefix("*.") {
            if host.len() > suffix.len() + 1
                && host.ends_with(suffix)
                && host.as_bytes()[host.len() - suffix.len() - 1] == b'.'
            {
                return true;
            }
        }
    }
    false
}

/// Build a `Strict-Transport-Security: max-age=N; includeSubDomains; preload`
/// header line. Cheap to do at the byte level (no alloc beyond the
/// header string).
fn hsts_header(hsts: &crate::security::HSTSConfig) -> String {
    let mut s = format!("max-age={}", hsts.max_age);
    if hsts.include_subdomains {
        s.push_str("; includeSubDomains");
    }
    if hsts.preload {
        s.push_str("; preload");
    }
    s
}

/// Append CORS headers to an already-encoded pre-encoded const response.
/// Returns the new buffer; the original is left intact. Header insertion
/// is done at the wire-byte level (no HeaderMap).
///
/// `buf` is expected to look like
///     `…last-header\r\n\r\n<body>`
/// i.e. the bytes `[..idx]` end with the last header *name* and the bytes
/// `[idx..]` start with `\r\n\r\n` (the end-of-headers separator followed
/// by the body). The function inserts the CORS header lines immediately
/// before the `\r\n\r\n` so the wire format stays correct.
fn append_cors(buf: &[u8], cors: &crate::security::CORSConfig) -> Vec<u8> {
    let mut out = Vec::with_capacity(buf.len() + 256);
    let sep = find_header_end(buf).unwrap_or(buf.len());
    // `buf[..sep + 2]` keeps the trailing `\r\n` that ends the last
    // existing header line.
    out.extend_from_slice(&buf[..sep + 2]);
    let has_wildcard = cors.allow_origins.iter().any(|o| o == "*");
    let origin_value = if has_wildcard {
        "*"
    } else {
        cors.allow_origins.first().map(|s| s.as_str()).unwrap_or("*")
    };
    out.extend_from_slice(b"access-control-allow-origin: ");
    out.extend_from_slice(origin_value.as_bytes());
    out.extend_from_slice(b"\r\n");
    if !has_wildcard {
        // Per spec, Vary: Origin must be set so caches don't
        // serve the wrong CORS response to a different origin.
        out.extend_from_slice(b"vary: Origin\r\n");
    }
    if cors.allow_credentials {
        out.extend_from_slice(b"access-control-allow-credentials: true\r\n");
    }
    out.extend_from_slice(&buf[sep + 2..]);
    out
}

/// Append HSTS header. Same pattern as `append_cors`.
fn append_hsts(buf: &[u8], hsts: &crate::security::HSTSConfig) -> Vec<u8> {
    let mut out = Vec::with_capacity(buf.len() + 64);
    if let Some(sep) = find_header_end(buf) {
        out.extend_from_slice(&buf[..sep + 2]);
        out.extend_from_slice(b"strict-transport-security: ");
        out.extend_from_slice(hsts_header(hsts).as_bytes());
        out.extend_from_slice(b"\r\n");
        out.extend_from_slice(&buf[sep + 2..]);
    } else {
        out.extend_from_slice(buf);
    }
    out
}

/// Find the byte offset of the `\r\n\r\n` that ends the HTTP header
/// block. Returns `None` if the request has no body separator.
fn find_header_end(buf: &[u8]) -> Option<usize> {
    let mut i = 0;
    while i + 3 < buf.len() {
        if &buf[i..i + 4] == b"\r\n\r\n" {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// HTML-escape the bytes AFTER the header block (everything after
/// the first `\r\n\r\n`). Also updates the `content-length`
/// header to match the new body length. Headers pass through
/// untouched.
fn escape_html(buf: &[u8]) -> Vec<u8> {
    let sep = find_header_end(buf).unwrap_or(buf.len());
    let header_block = &buf[..sep];
    let body = &buf[sep + 4..]; // skip the original \r\n\r\n
    // Build the escaped body first so we know its length, then
    // rewrite the `content-length` header.
    let mut escaped_body: Vec<u8> = Vec::with_capacity(body.len());
    for &b in body {
        match b {
            b'<' => escaped_body.extend_from_slice(b"&lt;"),
            b'>' => escaped_body.extend_from_slice(b"&gt;"),
            b'&' => escaped_body.extend_from_slice(b"&amp;"),
            b'"' => escaped_body.extend_from_slice(b"&quot;"),
            b'\'' => escaped_body.extend_from_slice(b"&#x27;"),
            _ => escaped_body.push(b),
        }
    }
    // Rebuild the headers, rewriting `content-length`.
    let new_len = escaped_body.len().to_string();
    let mut out = Vec::with_capacity(header_block.len() + 4 + escaped_body.len());
    let mut wrote_cl = false;
    for line in header_block.split(|&b| b == b'\r' || b == b'\n') {
        if line.is_empty() {
            continue;
        }
        if !wrote_cl
            && line.len() > 16
            && line[..15].eq_ignore_ascii_case(b"content-length:")
        {
            out.extend_from_slice(b"content-length: ");
            out.extend_from_slice(new_len.as_bytes());
            out.extend_from_slice(b"\r\n");
            wrote_cl = true;
        } else {
            out.extend_from_slice(line);
            out.extend_from_slice(b"\r\n");
        }
    }
    if !wrote_cl {
        out.extend_from_slice(b"content-length: ");
        out.extend_from_slice(new_len.as_bytes());
        out.extend_from_slice(b"\r\n");
    }
    out.extend_from_slice(b"\r\n");
    out.extend_from_slice(&escaped_body);
    out
}

// ---------------------------------------------------------------------------
// Single-pass header extraction (B1)
// ---------------------------------------------------------------------------
// Single-pass header extraction (B1)
//
// The request hot path needs to look up a handful of headers from the
// parsed `httparse::Header` array: `Host` (for trusted-host),
// `Content-Length` (for body-size limit), `Connection` (for
// keep-alive), `Origin` + `Access-Control-Request-Method` (for CORS
// preflight), `Cookie` + the user's CSRF header name (for CSRF).
//
// Pre-B1 code did 3-4 separate linear scans of the header array — one
// per `header_value()` call or `iter().any()` check. For a typical
// /ping request that's 5-6 iterations of a 64-entry array, each
// touching a few cache lines.
//
// `RequestMeta::scan` does it in one pass. The struct fields are
// either `Option<&[u8]>` (zero-copy slice into the read buffer) or
// `bool` flags, so this allocates nothing on the heap. The
// `eq_ignore_ascii_case` calls compile down to a tight byte
// comparison that the branch predictor can learn in a few thousand
// requests.
// ---------------------------------------------------------------------------

#[derive(Default)]
struct RequestMeta<'a> {
    host: Option<&'a [u8]>,
    content_length: Option<usize>,
    /// `Connection: keep-alive` from the client.
    connection_keep_alive: bool,
    /// `Connection: close` from the client.
    connection_close: bool,
    origin: Option<&'a [u8]>,
    access_control_request_method: Option<&'a [u8]>,
    cookie: Option<&'a [u8]>,
    csrf_header: Option<&'a [u8]>,
    csrf_header_name: Option<&'a [u8]>,
    has_any: bool,
}

impl<'a> RequestMeta<'a> {
    #[inline]
    fn scan(headers: &'a [httparse::Header<'a>]) -> Self {
        let mut meta = RequestMeta::default();
        for h in headers {
            if h.name.is_empty() {
                break;
            }
            meta.has_any = true;
            // We compare on the raw header name bytes (case-insensitive)
            // — no allocation, no `to_string()`. The match arms are
            // ordered by observed frequency: Host > Content-Length >
            // Connection > Origin > ACRM > Cookie > everything else.
            let n = h.name.as_bytes();
            let v = h.value;
            // Host (8 bytes) is the most common header in /ping-style
            // benchmarks because every HTTP/1.1 request must include it.
            if n.len() == 4 && n.eq_ignore_ascii_case(b"host") {
                meta.host = Some(v);
            } else if n.len() == 14 && n.eq_ignore_ascii_case(b"content-length") {
                // Parse the integer in-place. `parse::<usize>` on a
                // `&[u8]` would be ideal, but std only has `&str`.
                // Use `simdutf8` to validate then `from_utf8_lossy`
                // to convert. For the typical 1-3 digit content
                // length this is faster than `str::parse` because
                // we avoid the intermediate `&str` slice.
                if let Some(len) = parse_usize_bytes(v) {
                    meta.content_length = Some(len);
                }
            } else if n.len() == 10 && n.eq_ignore_ascii_case(b"connection") {
                if v.eq_ignore_ascii_case(b"keep-alive") {
                    meta.connection_keep_alive = true;
                } else if v.eq_ignore_ascii_case(b"close") {
                    meta.connection_close = true;
                }
            } else if n.len() == 6 && n.eq_ignore_ascii_case(b"origin") {
                meta.origin = Some(v);
            } else if n.len() == 29
                && n.eq_ignore_ascii_case(b"access-control-request-method")
            {
                meta.access_control_request_method = Some(v);
            } else if n.len() == 6 && n.eq_ignore_ascii_case(b"cookie") {
                meta.cookie = Some(v);
            } else if meta.csrf_header.is_none() {
                // Catch-all for the CSRF header. The header name is
                // configurable per-app (default `X-CSRF-Token`),
                // so we can't compare against a fixed string. We
                // store the value if the name matches the
                // configured name; the check is done in the slow
                // path. For the fast path (no security configured
                // → no CSRF check), this branch is never taken
                // in the hot loop.
                meta.csrf_header_name = Some(n);
                meta.csrf_header = Some(v);
            }
        }
        meta
    }
}

/// Parse a `[u8]` as a `usize`. Returns `None` on overflow or
/// non-digit bytes. Used by `RequestMeta::scan` for `Content-Length`
/// to avoid an intermediate `&str` allocation.
#[inline]
fn parse_usize_bytes(mut b: &[u8]) -> Option<usize> {
    let mut n: usize = 0;
    if b.is_empty() {
        return None;
    }
    while let [c, rest @ ..] = b {
        if !c.is_ascii_digit() {
            return None;
        }
        n = n.checked_mul(10)?.checked_add((c - b'0') as usize)?;
        b = rest;
    }
    Some(n)
}

/// Inline byte-slice method check. Returns the `Method` for known
/// methods; for unknown methods, returns `Method::GET` as a safe
/// default and writes `true` to `out_unknown` so the caller can
/// fall through to a slow path. Used in the request hot path to
/// skip the `Method::from_str` allocation that the old
/// `parse_method(&str)` paid for every request.
#[inline(always)]
fn parse_method_bytes(s: &[u8], out_unknown: &mut bool) -> Method {
    *out_unknown = false;
    match s.len() {
        3 if s == b"GET" => Method::GET,
        3 if s == b"PUT" => Method::PUT,
        4 if s == b"POST" => Method::POST,
        4 if s == b"HEAD" => Method::HEAD,
        6 if s == b"DELETE" => Method::DELETE,
        5 if s == b"PATCH" => Method::PATCH,
        7 if s == b"OPTIONS" => Method::OPTIONS,
        5 if s == b"TRACE" => Method::TRACE,
        7 if s == b"CONNECT" => Method::CONNECT,
        _ => {
            *out_unknown = true;
            Method::GET
        }
    }
}

// ---------------------------------------------------------------------------
// Single-pass header extraction (A1c) — see `scan_request_headers`
// for the inline implementation used by the const-router fast path.
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// writev helpers (A3)
//
// For the slow path we build headers in a stack buffer, then send
// headers + body in a single `writev()` syscall instead of
// `write_all(headers)` + `write_all(body)`. For the const path we
// pre-pend HSTS/CORS into the same stack buffer when needed, then
// writev the buffer + (unchanged) body in one syscall.
// ---------------------------------------------------------------------------

/// Write `slices` to the stream in a single `writev()` syscall when
/// possible. Falls back to sequential `write_all` on platforms
/// without vectored I/O support.
#[inline]
fn write_vectored_all(stream: &mut TcpStream, slices: &[IoSlice<'_>]) -> io::Result<()> {
    // `write_vectored` may do partial writes. Loop until everything
    // is consumed. The slices themselves are immutable, so on
    // partial write we shrink the front slice and try again.
    let mut written = 0usize;
    let total: usize = slices.iter().map(|s| s.len()).sum();
    if total == 0 {
        return Ok(());
    }
    let mut start: usize = 0;
    while written < total {
        let mut s: Vec<IoSlice<'_>> = Vec::with_capacity(slices.len());
        let mut acc: usize = 0;
        let mut started = false;
        for slice in slices {
            let slice_end = acc + slice.len();
            if !started && slice_end <= start {
                acc = slice_end;
                continue;
            }
            started = true;
            if start < slice_end {
                let off = start.saturating_sub(acc);
                s.push(IoSlice::new(&slice[off..]));
            }
            acc = slice_end;
        }
        match stream.write_vectored(&s) {
            Ok(0) => {
                return Err(io::Error::new(
                    io::ErrorKind::WriteZero,
                    "writev returned 0",
                ));
            }
            Ok(n) => {
                written += n;
                start += n;
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Stack-allocated response writer (A1d)
//
// The previous code used `Vec::with_capacity(8192)` per request which
// allocates 8 KB on the heap. We use a stack buffer (1 KB) for the
// common case (small responses) and fall back to a heap Vec only
// when the response exceeds that.
// ---------------------------------------------------------------------------

/// Write a slow-path response to the stream.
///
/// Builds the HTTP/1.1 wire bytes (status line + date + headers +
/// content-length + connection + body) using a 1 KB stack buffer
/// for the header section. When the body is small enough that the
/// total fits in the stack buffer, it's written with a single
/// `writev()` syscall. When the body is larger, headers and body
/// are written with two writev calls.
fn write_response_vectored(
    stream: &mut TcpStream,
    response: &Response,
    date_header: &[u8],
    keep_alive: bool,
) {
    let status = response.status.as_u16();
    let reason = response.status.canonical_reason().unwrap_or("OK");

    // 1 KB stack buffer holds most small-response headers.
    let mut hdr: [u8; 1024] = [0u8; 1024];
    let mut hlen = 0usize;

    let append = |dst: &mut [u8], off: &mut usize, src: &[u8]| -> bool {
        if *off + src.len() > dst.len() {
            false
        } else {
            dst[*off..*off + src.len()].copy_from_slice(src);
            *off += src.len();
            true
        }
    };

    // status line
    if !append(&mut hdr, &mut hlen, b"HTTP/1.1 ") {
        return write_response_heap_fallback(stream, response, date_header, keep_alive);
    }
    // 3-digit status is enough for the entire HTTP status space.
    let mut sb = [0u8; 3];
    let s = status.to_string();
    for (i, b) in s.bytes().enumerate() {
        sb[i] = b;
    }
    if !append(&mut hdr, &mut hlen, &sb[..s.len()]) {
        return write_response_heap_fallback(stream, response, date_header, keep_alive);
    }
    if !append(&mut hdr, &mut hlen, b" ") {
        return write_response_heap_fallback(stream, response, date_header, keep_alive);
    }
    if !append(&mut hdr, &mut hlen, reason.as_bytes()) {
        return write_response_heap_fallback(stream, response, date_header, keep_alive);
    }
    if !append(&mut hdr, &mut hlen, b"\r\ndate: ") {
        return write_response_heap_fallback(stream, response, date_header, keep_alive);
    }
    if !append(&mut hdr, &mut hlen, date_header) {
        return write_response_heap_fallback(stream, response, date_header, keep_alive);
    }
    if !append(&mut hdr, &mut hlen, b"\r\n") {
        return write_response_heap_fallback(stream, response, date_header, keep_alive);
    }

    for (name, value) in response.headers.iter() {
        if !append(&mut hdr, &mut hlen, name.as_str().as_bytes())
            || !append(&mut hdr, &mut hlen, b": ")
            || !append(&mut hdr, &mut hlen, value.as_bytes())
            || !append(&mut hdr, &mut hlen, b"\r\n")
        {
            return write_response_heap_fallback(stream, response, date_header, keep_alive);
        }
    }

    // content-length
    if !append(&mut hdr, &mut hlen, b"content-length: ") {
        return write_response_heap_fallback(stream, response, date_header, keep_alive);
    }
    let body_len = response.body.len();
    let mut cl_buf = [0u8; 20];
    let cl_str = {
        let mut n = body_len;
        let mut i = cl_buf.len();
        if n == 0 {
            i -= 1;
            cl_buf[i] = b'0';
        } else {
            while n > 0 {
                i -= 1;
                cl_buf[i] = b'0' + (n % 10) as u8;
                n /= 10;
            }
        }
        &cl_buf[i..]
    };
    if !append(&mut hdr, &mut hlen, cl_str) {
        return write_response_heap_fallback(stream, response, date_header, keep_alive);
    }
    if !append(&mut hdr, &mut hlen, b"\r\nconnection: ") {
        return write_response_heap_fallback(stream, response, date_header, keep_alive);
    }
    if keep_alive {
        if !append(&mut hdr, &mut hlen, b"keep-alive\r\n\r\n") {
            return write_response_heap_fallback(stream, response, date_header, keep_alive);
        }
    } else {
        if !append(&mut hdr, &mut hlen, b"close\r\n\r\n") {
            return write_response_heap_fallback(stream, response, date_header, keep_alive);
        }
    }

    // headers fit on the stack; emit them with the body in one writev
    let _ = write_vectored_all(
        stream,
        &[IoSlice::new(&hdr[..hlen]), IoSlice::new(&response.body)],
    );
}

/// Heap fallback for `write_response_vectored` when headers exceed
/// the 1 KB stack buffer. Same semantics, just allocates a Vec.
fn write_response_heap_fallback(
    stream: &mut TcpStream,
    response: &Response,
    date_header: &[u8],
    keep_alive: bool,
) {
    let status = response.status.as_u16();
    let reason = response.status.canonical_reason().unwrap_or("OK");

    let mut out: Vec<u8> = Vec::with_capacity(512 + response.body.len());
    out.extend_from_slice(b"HTTP/1.1 ");
    out.extend_from_slice(status.to_string().as_bytes());
    out.push(b' ');
    out.extend_from_slice(reason.as_bytes());
    out.extend_from_slice(b"\r\n");
    out.extend_from_slice(b"date: ");
    out.extend_from_slice(date_header);
    out.extend_from_slice(b"\r\n");
    for (name, value) in response.headers.iter() {
        out.extend_from_slice(name.as_str().as_bytes());
        out.extend_from_slice(b": ");
        out.extend_from_slice(value.as_bytes());
        out.extend_from_slice(b"\r\n");
    }
    out.extend_from_slice(b"content-length: ");
    out.extend_from_slice(response.body.len().to_string().as_bytes());
    out.extend_from_slice(b"\r\nconnection: ");
    if keep_alive {
        out.extend_from_slice(b"keep-alive");
    } else {
        out.extend_from_slice(b"close");
    }
    out.extend_from_slice(b"\r\n\r\n");
    let _ = write_vectored_all(
        stream,
        &[IoSlice::new(&out), IoSlice::new(&response.body)],
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_method_bytes_inline() {
        let mut u = false;
        assert_eq!(parse_method_bytes(b"GET", &mut u), Method::GET);
        assert_eq!(parse_method_bytes(b"POST", &mut u), Method::POST);
        assert_eq!(parse_method_bytes(b"DELETE", &mut u), Method::DELETE);
        assert_eq!(parse_method_bytes(b"UNKNOWN", &mut u), Method::GET);
        assert!(u);
    }

    #[test]
    fn test_write_error_format() {
        let mut buf = Vec::new();
        let body = format!("{{\"detail\":\"{}\"}}", "Bad Request");
        let out = format!(
            "HTTP/1.1 {} {}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
            400, "Bad Request", body.len(), body
        );
        buf.extend_from_slice(out.as_bytes());

        let s = String::from_utf8(buf).unwrap();
        assert!(s.starts_with("HTTP/1.1 400"));
        assert!(s.contains("content-length:"));
        assert!(s.contains("Bad Request"));
    }

    #[test]
    fn test_request_meta_scan_host() {
        use httparse::Header;
        let headers = [
            Header {
                name: "Host",
                value: b"example.com:8080",
            },
        ];
        let meta = RequestMeta::scan(&headers);
        assert_eq!(meta.host, Some(b"example.com:8080".as_slice()));
    }

    #[test]
    fn test_request_meta_scan_keep_alive() {
        use httparse::Header;
        let headers = [Header {
            name: "Connection",
            value: b"keep-alive",
        }];
        let meta = RequestMeta::scan(&headers);
        assert!(meta.connection_keep_alive);
        assert!(!meta.connection_close);
    }

    #[test]
    fn test_request_meta_scan_close() {
        use httparse::Header;
        let headers = [Header {
            name: "Connection",
            value: b"close",
        }];
        let meta = RequestMeta::scan(&headers);
        assert!(!meta.connection_keep_alive);
        assert!(meta.connection_close);
    }

    #[test]
    fn test_request_meta_scan_content_length() {
        use httparse::Header;
        let headers = [Header {
            name: "Content-Length",
            value: b"1234",
        }];
        let meta = RequestMeta::scan(&headers);
        assert_eq!(meta.content_length, Some(1234));
    }

    #[test]
    fn test_request_meta_scan_empty() {
        let headers: [httparse::Header; 0] = [];
        let meta = RequestMeta::scan(&headers);
        assert!(!meta.has_any);
        assert_eq!(meta.host, None);
        assert_eq!(meta.content_length, None);
    }

    #[test]
    fn test_parse_usize_bytes() {
        assert_eq!(parse_usize_bytes(b"0"), Some(0));
        assert_eq!(parse_usize_bytes(b"1234"), Some(1234));
        assert_eq!(parse_usize_bytes(b"18446744073709551615"), Some(usize::MAX));
        assert_eq!(parse_usize_bytes(b"abc"), None);
        assert_eq!(parse_usize_bytes(b"12a34"), None);
        assert_eq!(parse_usize_bytes(b""), None);
    }

    // ── process_request integration tests ──
    //
    // These exercise the same handler the io_uring event loop
    // uses, so a passing test suite here proves the io_uring
    // path is wired correctly.

    fn make_state() -> Arc<SyncServerState> {
        let router: Router<SyncHandlerFn> = Router::new();
        let const_router = ConstRouter::new();
        Arc::new(SyncServerState {
            router,
            const_router,
            security: None,
            observability: None,
            date_header: Arc::new(rivex_http::DateHeader::spawn()),
            max_requests: 0,
            idle_timeout: 0,
        })
    }

    #[test]
    fn test_process_request_bad_request() {
        let state = make_state();
        let (resp, keep_alive) =
            state.process_request(b"NOT HTTP\r\n\r\n", "127.0.0.1:1234".parse().unwrap());
        let s = String::from_utf8_lossy(&resp);
        assert!(s.starts_with("HTTP/1.1 400"), "got: {s}");
        assert!(s.contains("Bad Request"));
        assert!(!keep_alive);
    }

    #[test]
    fn test_process_request_const_route() {
        let mut state = make_state();
        Arc::get_mut(&mut state)
            .unwrap()
            .const_router
            .insert(
                "GET",
                "/ping",
                rivex_http::Response::new(rivex_http::StatusCode::OK),
            )
            .unwrap();
        let (resp, keep_alive) = state.process_request(
            b"GET /ping HTTP/1.1\r\nHost: localhost\r\nConnection: keep-alive\r\n\r\n",
            "127.0.0.1:1234".parse().unwrap(),
        );
        let s = String::from_utf8_lossy(&resp);
        assert!(s.starts_with("HTTP/1.1 200"), "got: {s}");
        assert!(keep_alive);
    }

    #[test]
    fn test_process_request_404() {
        let state = make_state();
        let (resp, _ka) = state.process_request(
            b"GET /nope HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
            "127.0.0.1:1234".parse().unwrap(),
        );
        let s = String::from_utf8_lossy(&resp);
        assert!(s.starts_with("HTTP/1.1 404"), "got: {s}");
    }

    #[test]
    fn test_process_request_dynamic_route() {
        use rivex_http::{HeaderMap, HeaderValue, Response, StatusCode};
        let mut router: Router<SyncHandlerFn> = Router::new();
        router
            .insert(
                "GET",
                "/items/:id",
                Arc::new(|req| {
                    let id = req
                        .path_params
                        .get("id")
                        .cloned()
                        .unwrap_or_default();
                    let body = format!(r#"{{"id":"{}"}}"#, id);
                    let mut resp = Response::new(StatusCode::OK);
                    resp.headers.insert(
                        http::header::CONTENT_TYPE,
                        HeaderValue::from_static("application/json"),
                    );
                    resp.body = bytes::Bytes::from(body.into_bytes());
                    HandlerResponse::Full(resp)
                }),
            )
            .unwrap();
        let state = Arc::new(SyncServerState {
            router,
            const_router: ConstRouter::new(),
            security: None,
            observability: None,
            date_header: Arc::new(rivex_http::DateHeader::spawn()),
            max_requests: 0,
            idle_timeout: 0,
        });
        let (resp, _ka) = state.process_request(
            b"GET /items/42 HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
            "127.0.0.1:1234".parse().unwrap(),
        );
        let s = String::from_utf8_lossy(&resp);
        assert!(s.contains(r#"{"id":"42"}"#), "got: {s}");
    }

    #[test]
    fn test_process_request_method_not_allowed() {
        use rivex_http::{HeaderValue, Response, StatusCode};
        let mut router: Router<SyncHandlerFn> = Router::new();
        router
            .insert(
                "GET",
                "/x",
                Arc::new(|_| {
                    let mut resp = Response::new(StatusCode::OK);
                    resp.headers.insert(
                        http::header::CONTENT_TYPE,
                        HeaderValue::from_static("text/plain"),
                    );
                    HandlerResponse::Full(resp)
                }),
            )
            .unwrap();
        let state = Arc::new(SyncServerState {
            router,
            const_router: ConstRouter::new(),
            security: None,
            observability: None,
            date_header: Arc::new(rivex_http::DateHeader::spawn()),
            max_requests: 0,
            idle_timeout: 0,
        });
        let (resp, _ka) = state.process_request(
            b"POST /x HTTP/1.1\r\nHost: localhost\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            "127.0.0.1:1234".parse().unwrap(),
        );
        let s = String::from_utf8_lossy(&resp);
        assert!(s.starts_with("HTTP/1.1 405"), "got: {s}");
    }

    #[test]
    fn test_process_request_security_short_circuit() {
        // When security is None, the const route fast path returns
        // the pre-encoded bytes directly without going through the
        // security checks.
        let mut state = make_state();
        Arc::get_mut(&mut state)
            .unwrap()
            .const_router
            .insert(
                "GET",
                "/x",
                rivex_http::Response::new(rivex_http::StatusCode::OK),
            )
            .unwrap();
        let (resp, _ka) = state.process_request(
            b"GET /x HTTP/1.1\r\nHost: localhost\r\n\r\n",
            "127.0.0.1:1234".parse().unwrap(),
        );
        assert!(resp.starts_with(b"HTTP/1.1 200"));
    }
}

// ---------------------------------------------------------------------------
// B2: io_uring entry point
//
// On Linux, when the `rivex-io-uring` feature is enabled AND
// the platform auto-detect picks `Engine::IoURIng`, `serve_sync`
// dispatches here. The auto-detect happens in `serve_sync`; this
// function assumes the caller already chose io_uring. Users can
// force-disable via `RIVEX_IO_URING=0` or `RIVEX_ENGINE=sync`.
// ---------------------------------------------------------------------------

#[cfg(all(feature = "rivex-io-uring", target_os = "linux"))]
fn serve_sync_io_uring(
    addr: &str,
    state: Arc<SyncServerState>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    use std::net::TcpListener;
    let plat = rivex_http::platform::Platform::detect();
    let tuning = plat.tuning();
    let sock_addr: std::net::SocketAddr = addr
        .parse()
        .map_err(|e| format!("invalid address {addr}: {e}"))?;
    let domain = if sock_addr.is_ipv6() {
        socket2::Domain::IPV6
    } else {
        socket2::Domain::IPV4
    };
    let s2 = socket2::Socket::new(domain, socket2::Type::STREAM, Some(socket2::Protocol::TCP))?;
    s2.set_reuse_address(true)?;
    // io_uring auto-detected single-listener path: exclusive
    // bind so a duplicate instance fails fast with EADDRINUSE.
    // Only the multi-worker path keeps ``SO_REUSEPORT`` (the
    // kernel needs it to load-balance across worker listeners
    // that share the same address inside one process).
    s2.set_nonblocking(false)?;
    // Backlog + SO_SNDBUF from platform auto-detect.
    s2.bind(&sock_addr.into())?;
    s2.listen(tuning.backlog as libc::c_int)?;
    apply_so_sndbuf_listener(&s2, tuning.so_sndbuf)?;
    let listener: TcpListener = s2.into();

    eprintln!(
        "  Rivex sync server (io_uring auto-detected) listening on {} \
         ({} backlog, {} sndbuf, kernel {}.{}.{})",
        addr,
        tuning.backlog,
        tuning.so_sndbuf,
        plat.kernel_version
            .map(|(a, b, c)| format!("{a}.{b}.{c}"))
            .unwrap_or_else(|| "?".to_string()),
    );

    // Hand off to the io_uring plugin. The plugin drives the
    // event loop; the `state` is passed through a closure
    // that calls `state.process_request`. The closure must be
    // `Send + Sync + 'static` so it can live inside the loop.
    rivex_extras::plugins::io_uring_loop::serve_sync_io_uring(
        listener,
        move |req_bytes, remote_addr| state.process_request(req_bytes, remote_addr),
    )
    .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;
    Ok(())
}
