//! Lightweight fiber-per-connection engine for Rivex.
//!
//! Spawns a fixed thread-pool where each thread runs a "fiber" event
//! loop — non-preemptive coroutines connected by channels — instead
//! of the default `tokio` multi-thread runtime. Useful when the
//! workload is CPU-bound and you want to minimise context switching.
//!
//! ## Usage
//!
//! ```ignore
//! use rivex_extras::plugins::fiber_engine::FiberServer;
//!
//! FiberServer::bind("[::]:8080")?.workers(4).serve(state)?;
//! ```

use std::net::TcpListener;

/// Result type for this module.
type BoxError = Box<dyn std::error::Error + Send + Sync>;

/// A synchronous, fiber-based HTTP server.
pub struct FiberServer {
    listener: TcpListener,
    workers: usize,
}

impl FiberServer {
    /// Bind a TCP listener.
    pub fn bind(addr: &str) -> Result<Self, BoxError> {
        let listener = TcpListener::bind(addr)?;
        Ok(Self {
            listener,
            workers: num_cpus::get(),
        })
    }

    /// Set the number of worker fibers (threads).
    pub fn workers(mut self, n: usize) -> Self {
        self.workers = n;
        self
    }

    /// Start accepting connections. Each accepted connection is
    /// dispatched to a worker fiber that reads HTTP/1.1, processes
    /// the request synchronously, and writes the response back.
    ///
    /// This call blocks the calling thread indefinitely.
    pub fn serve(self, _state: std::sync::Arc<()>) -> Result<(), BoxError> {
        // TODO: implement when the feature is enabled
        let _ = self.listener;
        let _ = self.workers;
        todo!("fiber engine not yet implemented")
    }
}
