use crate::handler::{
    handler_response_to_hyper, hyper_to_rivex_request, HandlerResponse,
};
use crate::websocket::{run_ws_protocol, switching_protocols_response};
use crate::ServerState;
use hyper::body::Incoming;
use hyper::service::service_fn;
use hyper_util::rt::TokioIo;
use hyper_util::server::conn::auto::Builder;
use rivex_http::{Method, Response};
use rivex_ws::WebSocketUpgrade;
#[cfg(unix)]
use std::os::fd::AsRawFd;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpListener;

pub(crate) async fn serve(
    addr: &str,
    state: Arc<ServerState>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // ── Platform auto-detect ───────────────────────────────
    // Rivex inspects the host OS / arch / kernel once at startup
    // and assembles a `Tuning` struct of recommended defaults for
    // the listener. Every default is overridable via env vars
    // (RIVEX_WORKERS, RIVEX_BACKLOG, RIVEX_SO_SNDBUF, RIVEX_ENGINE,
    // ...). The auto-detect picks:
    //
    //  - **Backlog** — ncpu × 1024, clamped to [1024, 65535].
    //    wrk opens 4096 connections × 8 workers worth of
    //    accepted-but-not-yet-served sockets in a burst; the
    //    default Linux 1024-8192 starts dropping under pressure.
    //  - **SO_SNDBUF** — 4 MiB on Linux (kernel doubles), 256 KiB
    //    on macOS / BSD (no doubling). Bump via `RIVEX_SO_SNDBUF`.
    //  - **TCP_QUICKACK** — Linux only, disabled by the kernel's
    //    delayed-ACK to keep p50 sub-millisecond on small responses.
    //  - **SO_REUSEPORT** — shared with multiple workers.
    let plat = rivex_http::platform::Platform::detect();
    let tuning = plat.tuning();

    let socket_addr: std::net::SocketAddr = addr.parse()?;
    let socket = socket2::Socket::new(
        match socket_addr {
            std::net::SocketAddr::V4(_) => socket2::Domain::IPV4,
            std::net::SocketAddr::V6(_) => socket2::Domain::IPV6,
        },
        socket2::Type::STREAM,
        Some(socket2::Protocol::TCP),
    )?;
    socket.set_reuse_address(true)?;
    // NOTE: `SO_REUSEPORT` is intentionally NOT set on the async
    // single-listener path. Setting it would let a second Rivex
    // process bind the same port and have the kernel load-balance
    // between them — silent port collisions during ``rivex dev``
    // restarts. Single-process mode wants exclusive bind so a
    // second instance fails fast with ``EADDRINUSE``.
    //
    // ``SO_REUSEADDR`` is still set above so a freshly-restarted
    // process can reclaim a port that's in ``TIME_WAIT`` from the
    // previous shutdown.
    socket.set_nonblocking(true)?;
    socket.bind(&socket_addr.into())?;
    socket.listen(tuning.backlog as libc::c_int)?;

    let std_listener: std::net::TcpListener = socket.into();
    let listener = TcpListener::from_std(std_listener)?;

    eprintln!(
        "  Rivex async server listening on {} (backlog={}, sndbuf={}, engine={})",
        addr,
        tuning.backlog,
        tuning.so_sndbuf,
        tuning.engine,
    );

    // Build the connection-builder once and share it across every accepted
    // socket. Defaults to Hyper's HTTP/1+HTTP/2 auto-negotiation but with
    // tuned settings: larger HTTP/2 windows (the RFC minimum of 64KB is a
    // throughput cliff on modern links), HTTP/2 ping-keepalive to detect
    // dead peers, and pipeline_flush on the HTTP/1 side to reduce syscalls.
    let mut builder = Builder::new(hyper_util::rt::TokioExecutor::new());
    builder
        .http1()
        .pipeline_flush(true)
        .keep_alive(true)
        .max_buf_size(tuning.max_buf_size);
    builder
        .http2()
        .initial_stream_window_size(2 * 1024 * 1024)
        .initial_connection_window_size(4 * 1024 * 1024)
        .max_frame_size(64 * 1024)
        .max_concurrent_streams(1024)
        .keep_alive_interval(Some(Duration::from_secs(10)))
        .keep_alive_timeout(Duration::from_secs(20));
    let builder = Arc::new(builder);
    let date_header = state.date_header.clone();
    let sndbuf_per_stream = tuning.so_sndbuf;

    let shutdown = tokio::signal::ctrl_c();
    tokio::pin!(shutdown);

    loop {
        tokio::select! {
            result = listener.accept() => {
                let (stream, remote_addr) = match result {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("  accept error: {}", e);
                        continue;
                    }
                };

                stream.set_nodelay(true).ok();
                // Disable delayed-ACK (Linux-only) so the kernel doesn't
                // bundle our response with its own ACK into one 40ms
                // timer tick. Critical for sub-millisecond p50 on small
                // responses. The auto-detect tells us whether the
                // kernel exposes TCP_QUICKACK; on non-Linux it's a
                // no-op so we silently skip.
                if plat.features.tcp_quickack {
                    #[cfg(target_os = "linux")]
                    unsafe {
                        let fd = stream.as_raw_fd();
                        let optval: libc::c_int = 1;
                        libc::setsockopt(
                            fd,
                            libc::IPPROTO_TCP,
                            libc::TCP_QUICKACK,
                            &optval as *const _ as *const libc::c_void,
                            std::mem::size_of_val(&optval) as libc::socklen_t,
                        );
                    }
                }
                // Bump send buffer so the writer doesn't block when
                // a burst of small responses hits the kernel at once.
                // 4 MB lets us queue ~50k wrk pipeline=16 plaintext
                // responses per connection without ever blocking the
                // app on write(). Linux doubles the value internally
                // (SO_SNDBUF is a minimum), so the actual buffer ends
                // up around 8 MB. macOS / BSDs don't double and
                // default to 256 KiB.
                #[cfg(unix)]
                if sndbuf_per_stream > 0 {
                    unsafe {
                        let fd = stream.as_raw_fd();
                        let optval: libc::c_int = sndbuf_per_stream as libc::c_int;
                        libc::setsockopt(
                            fd,
                            libc::SOL_SOCKET,
                            libc::SO_SNDBUF,
                            &optval as *const _ as *const libc::c_void,
                            std::mem::size_of_val(&optval) as libc::socklen_t,
                    );
                    }
                }
                // Detect dead idle keepalive peers within ~30s. Without this,
                // a half-closed socket sits in our accept-queue forever and
                // ties up an fd.
                let _ = configure_keepalive(&stream);

                let io = TokioIo::new(stream);
                let state = Arc::clone(&state);
                let builder = Arc::clone(&builder);

                let date_header = date_header.clone();
                tokio::spawn(async move {
                    let svc = service_fn(move |req: hyper::Request<Incoming>| {
                        let state = Arc::clone(&state);
                        let date_header = date_header.clone();
                        async move {
                            // Intercept WebSocket upgrade requests before
                            // we collect the body — the body is empty on
                            // a WS handshake and we need ownership of
                            // ``req`` to drive ``hyper::upgrade::on``.
                            if let Some(ws) = WebSocketUpgrade::from_headers(req.headers()) {
                                let path = req.uri().path().to_string();
                                if let Some(handler) = state.ws_routes.get(&path).cloned() {
                                    let response_headers =
                                        ws.response_headers(None);
                                    let on_upgrade = hyper::upgrade::on(req);
                                    tokio::spawn(async move {
                                        match on_upgrade.await {
                                            Ok(upgraded) => {
                                                run_ws_protocol(upgraded, handler).await;
                                            }
                                            Err(e) => {
                                                eprintln!("  ws upgrade failed: {}", e);
                                            }
                                        }
                                    });
                                    return Ok::<_, std::convert::Infallible>(
                                        switching_protocols_response(response_headers),
                                    );
                                }
                            }

                            // ── CORS preflight short-circuit ─────────────
                            // The const_router and the user trie both
                            // return 404 for OPTIONS requests with no
                            // user-registered handler. CORS preflight
                            // (OPTIONS + Access-Control-Request-Method)
                            // must always succeed (or 403 on a bad
                            // origin) regardless of whether the path
                            // has a handler. We handle it here so the
                            // const_router fast path doesn't 404 it.
                            if state.security.is_some()
                                && *req.method() == http::Method::OPTIONS
                                && req.headers().get(http::header::ACCESS_CONTROL_REQUEST_METHOD)
                                    .is_some()
                            {
                                if let Some(sec) = &state.security {
                                    if let Some(cors) = &sec.cors {
                                        let origin = req
                                            .headers()
                                            .get(http::header::ORIGIN)
                                            .and_then(|v| v.to_str().ok())
                                            .map(|s| s.to_string());
                                        let has_wildcard =
                                            cors.allow_origins.iter().any(|o| o == "*");
                                        let origin_value = if has_wildcard {
                                            "*".to_string()
                                        } else {
                                            match &origin {
                                                Some(o)
                                                    if cors
                                                        .allow_origins
                                                        .iter()
                                                        .any(|a| a == o) =>
                                                {
                                                    o.clone()
                                                }
                                                _ => cors
                                                    .allow_origins
                                                    .first()
                                                    .cloned()
                                                    .unwrap_or_default(),
                                            }
                                        };
                                        let mut resp = hyper::Response::new(
                                            crate::handler::ResponseBody::Const(
                                                crate::handler::ConstBody(
                                                    bytes::Bytes::new(),
                                                ),
                                            ),
                                        );
                                        *resp.status_mut() =
                                            hyper::StatusCode::NO_CONTENT;
                                        let headers = resp.headers_mut();
                                        if let Ok(v) = hyper::http::HeaderValue::from_str(
                                            &origin_value,
                                        ) {
                                            headers.insert(
                                                hyper::http::header::ACCESS_CONTROL_ALLOW_ORIGIN,
                                                v,
                                            );
                                        }
                                        if !has_wildcard {
                                            headers.insert(
                                                hyper::http::header::VARY,
                                                hyper::http::HeaderValue::from_static("Origin"),
                                            );
                                        }
                                        if cors.allow_credentials {
                                            headers.insert(
                                                hyper::http::header::ACCESS_CONTROL_ALLOW_CREDENTIALS,
                                                hyper::http::HeaderValue::from_static("true"),
                                            );
                                        }
                                        if let Ok(v) = hyper::http::HeaderValue::from_str(
                                            &cors.allow_methods.join(", "),
                                        ) {
                                            headers.insert(
                                                hyper::http::header::ACCESS_CONTROL_ALLOW_METHODS,
                                                v,
                                            );
                                        }
                                        if let Ok(v) = hyper::http::HeaderValue::from_str(
                                            &cors.allow_headers.join(", "),
                                        ) {
                                            headers.insert(
                                                hyper::http::header::ACCESS_CONTROL_ALLOW_HEADERS,
                                                v,
                                            );
                                        }
                                        if let Ok(v) = hyper::http::HeaderValue::from_str(
                                            &cors.max_age.to_string(),
                                        ) {
                                            headers.insert(
                                                hyper::http::header::ACCESS_CONTROL_MAX_AGE,
                                                v,
                                            );
                                        }
                                        return Ok::<_, std::convert::Infallible>(resp);
                                    }
                                }
                            }

                            // ── Const-route fast path ───────────────────
                            // We compare the request method against a
                            // static list of common verbs, then probe the
                            // const-router with the URI path. On a hit
                            // we return a `ConstBody` that emits the
                            // pre-built body bytes — no Response
                            // allocation, no header copy. The
                            // Content-Length is taken from the body's
                            // `size_hint`, which hyper trusts.
                            let method_str: Option<Method> = match *req.method() {
                                http::Method::GET => Some(Method::GET),
                                http::Method::POST => Some(Method::POST),
                                http::Method::PUT => Some(Method::PUT),
                                http::Method::DELETE => Some(Method::DELETE),
                                http::Method::PATCH => Some(Method::PATCH),
                                http::Method::HEAD => Some(Method::HEAD),
                                http::Method::OPTIONS => Some(Method::OPTIONS),
                                _ => None,
                            };
                            if let Some(m) = method_str {
                                // ── CONST-ROUTE ULTRA-FAST PATH ──
                                // Nested-HashMap lookup keyed by `Method` (Copy) and `&str`
                                // (borrowed via `String: Borrow<str>`). Zero per-request
                                // allocations; just two HashMap probes + Response::clone().
                                // Pre-built hyper::Response with all headers, status, and
                                // DATE already set at startup.
                                if let Some(by_path) = state.const_hyper_responses.get(&m) {
                                    if let Some(prebuilt) = by_path.get(req.uri().path()) {
                                        return Ok::<_, std::convert::Infallible>(
                                            prebuilt.clone(),
                                        );
                                    }
                                }
                                // Fall back to the const_router for paths we
                                // didn't pre-build (shouldn't happen, but safe).
                                if let Some(cached) =
                                    state.const_router.get(&m, req.uri().path())
                                {
                                    let body_bytes = cached.body.clone();
                                    let status_code = cached.status.as_u16();
                                    let mut resp = hyper::Response::new(
                                        crate::handler::ResponseBody::Const(
                                            crate::handler::ConstBody(body_bytes),
                                        ),
                                    );
                                    *resp.status_mut() = hyper::StatusCode::from_u16(status_code)
                                        .unwrap_or(hyper::StatusCode::OK);
                                    let headers = resp.headers_mut();
                                    for (name, value) in cached.headers.iter() {
                                        if let (Ok(n), Ok(v)) = (
                                            hyper::http::HeaderName::from_bytes(name.as_str().as_bytes()),
                                            hyper::http::HeaderValue::from_bytes(value.as_bytes()),
                                        ) {
                                            headers.append(n, v);
                                        }
                                    }
                                    headers.insert(
                                        hyper::http::header::DATE,
                                        hyper::http::HeaderValue::from_bytes(
                                            &date_header.as_bytes(),
                                        )
                                        .unwrap_or_else(|_| {
                                            hyper::http::HeaderValue::from_static(
                                                "Mon, 01 Jan 2024 00:00:00 GMT",
                                            )
                                        }),
                                    );
                                    return Ok::<_, std::convert::Infallible>(resp);
                                }
                            }

                            let ox_request = hyper_to_rivex_request(req, remote_addr).await;

                            let path = ox_request.path().to_string();

                            let response = match state.router.resolve(ox_request.method.as_str(), ox_request.path()) {
                                Some(matched) => {
                                    let handler = matched.handler.clone();
                                    let params = matched.params.into_map();
                                    let ox_request = if params.is_empty() {
                                        ox_request
                                    } else {
                                        ox_request.with_path_params(params)
                                    };

                                    if state.pipeline.is_empty() {
                                        handler(ox_request).await
                                    } else {
                                        let h = handler.clone();
                                        let wrapper = move |req: rivex_http::Request| -> rivex_http::BoxFuture<'static, Response> {
                                            let h = h.clone();
                                            Box::pin(async move { h(req).await.into_full() })
                                        };
                                        HandlerResponse::Full(
                                            state.pipeline.execute(ox_request, &wrapper).await,
                                        )
                                    }
                                }
                                None => {
                                    // Run the pipeline even when the router
                                    // doesn't match. This lets observability
                                    // middleware (Prometheus / health check /
                                    // metrics) intercept requests that have
                                    // no user-registered route.
                                    if !state.pipeline.is_empty() {
                                        let noop = move |_req: rivex_http::Request| -> rivex_http::BoxFuture<'static, rivex_http::Response> {
                                            Box::pin(async {
                                                Response::error(
                                                    rivex_http::StatusCode::NOT_FOUND,
                                                    "Not Found",
                                                )
                                            })
                                        };
                                        let resp = state.pipeline.execute(ox_request, &noop).await;
                                        // If the pipeline returned 200 the
                                        // middleware intercepted it (e.g.
                                        // /metrics, /healthz). Otherwise
                                        // check methods_for_path.
                                        if resp.status == rivex_http::StatusCode::NOT_FOUND {
                                            let methods = state.router.methods_for_path(&path);
                                            if !methods.is_empty() {
                                                HandlerResponse::Full(Response::error(
                                                    rivex_http::StatusCode::METHOD_NOT_ALLOWED,
                                                    "Method Not Allowed",
                                                ))
                                            } else {
                                                HandlerResponse::Full(resp)
                                            }
                                        } else {
                                            HandlerResponse::Full(resp)
                                        }
                                    } else {
                                        let methods = state.router.methods_for_path(&path);
                                        if !methods.is_empty() {
                                            HandlerResponse::Full(Response::error(
                                                rivex_http::StatusCode::METHOD_NOT_ALLOWED,
                                                "Method Not Allowed",
                                            ))
                                        } else {
                                            HandlerResponse::Full(Response::error(
                                                rivex_http::StatusCode::NOT_FOUND,
                                                "Not Found",
                                            ))
                                        }
                                    }
                                }
                            };

                            let mut hyper_resp = handler_response_to_hyper(response);
                            hyper_resp.headers_mut().insert(
                                hyper::http::header::DATE,
                                hyper::http::HeaderValue::from_bytes(&date_header.as_bytes())
                                    .unwrap_or_else(|_| {
                                        hyper::http::HeaderValue::from_static(
                                            "Mon, 01 Jan 2024 00:00:00 GMT",
                                        )
                                    }),
                            );
                            Ok::<_, std::convert::Infallible>(hyper_resp)
                        }
                    });

                    // ``serve_connection_with_upgrades`` is what lets us
                    // hand the underlying socket off to a WebSocket task
                    // via ``hyper::upgrade::on``. Plain ``serve_connection``
                    // owns the socket exclusively and won't release it.
                    if let Err(e) = builder.serve_connection_with_upgrades(io, svc).await {
                        eprintln!("  connection error: {}", e);
                    }
                });
            }
            _ = &mut shutdown => {
                eprintln!("  shutdown signal received, stopping...");
                break;
            }
        }
    }

    Ok(())
}

/// Enable TCP keepalive on the stream so half-closed peers get reaped
/// instead of sitting in our connection table indefinitely.
fn configure_keepalive(stream: &tokio::net::TcpStream) -> std::io::Result<()> {
    let sock_ref = socket2::SockRef::from(stream);
    let ka = socket2::TcpKeepalive::new()
        .with_time(Duration::from_secs(30))
        .with_interval(Duration::from_secs(10));
    sock_ref.set_tcp_keepalive(&ka)
}
