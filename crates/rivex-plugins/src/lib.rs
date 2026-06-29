//! Optional pluggable transports and engines for Rivex.
//!
//! Each feature behind a Cargo gate so the core crate stays lean.
//!
//! - `http3` — QUIC / HTTP/3 transport via `quinn` + `h3`.
//! - `io-uring` — kernel-bypass async I/O via `tokio-uring`.
//! - `fiber-engine` — lightweight fiber-per-connection sync engine.

#![cfg_attr(
    not(any(feature = "http3", feature = "io-uring", feature = "fiber-engine")),
    allow(unused_imports)
)]

#[cfg(feature = "http3")]
pub mod http3;

#[cfg(feature = "io-uring")]
pub mod io_uring;
#[cfg(all(feature = "io-uring", target_os = "linux"))]
pub mod io_uring_loop;

#[cfg(feature = "fiber-engine")]
pub mod fiber_engine;
