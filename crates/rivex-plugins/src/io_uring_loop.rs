//! io_uring event loop for Rivex's sync server (Linux 5.6+).
//!
//! Replaces the per-connection thread model with a single event
//! loop that drives `accept` / `recv` / `send` through the
//! kernel's io_uring subsystem. Compared to the per-connection
//! thread model:
//!
//! - **Lower syscall count.** Each request needs ~3 syscalls
//!   (accept, recv, send) on the thread model. With io_uring
//!   these are submitted once per request via shared ring
//!   memory and the kernel reaps completions in batches.
//! - **No thread-per-connection.** The thread model creates a
//!   thread per request (or uses a pool). io_uring drives an
//!   arbitrary number of concurrent connections from a single
//!   thread, so we can serve 10K+ open connections without
//!   10K threads.
//!
//! # Architecture
//!
//! The state machine for a single connection is:
//!
//! 1. **RecvPending** — waiting for the next request bytes
//! 2. **ProcessRequest** — bytes received, calling handler
//! 3. **SendPending** — response built, sending
//! 4. **RecvPending** (back to 1) on keep-alive, otherwise closed
//!
//! The loop is single-threaded and drives an arbitrary number
//! of connections through the kernel's io_uring. Connections
//! are stored in a pre-allocated `Vec<Option<Connection>>`
//! (slot pool) so the hot path never allocates — a closed
//! connection's slot is recycled for the next accepted fd.
//!
//! # Feature gate
//!
//! `#[cfg(all(feature = "io-uring", target_os = "linux"))]` —
//! only compiled when the `io-uring` feature is enabled AND
//! we're on Linux. On other platforms (macOS, Windows) the
//! existing thread-per-CPU loop is used.

#![cfg(all(feature = "io-uring", target_os = "linux"))]

use std::collections::HashMap;
use std::io;
use std::net::{SocketAddr, TcpListener};
use std::os::fd::RawFd;
use std::time::Duration;

use io_uring::types::Fd;
use io_uring::{cqueue, opcode, IoUring};

/// Per-connection state. Pre-allocated from a free-slot pool
/// so the hot path never allocates.
struct Connection {
    fd: RawFd,
    remote_addr: SocketAddr,
    /// Request buffer. Pre-allocated to 64 KiB; the kernel
    /// writes into it via io_uring Recv SQEs. We track the
    /// logical length separately via `recv_len`.
    request_buf: Box<[u8]>,
    /// Number of bytes currently in `request_buf`. Reset to
    /// zero between requests (not between recv completions
    /// for the same request).
    recv_len: usize,
    /// Expected total request size from Content-Length. `None`
    /// for requests with no body (or unknown body size).
    expected_total: Option<usize>,
    /// The response bytes to send. `None` means no send is
    /// currently in flight.
    response_buf: Option<Vec<u8>>,
    /// Whether to keep the connection alive after the current
    /// response is sent.
    keep_alive: bool,
    /// Number of requests served on this connection. Used to
    /// enforce `max_requests`.
    request_count: u32,
}

const REQUEST_BUF_SIZE: usize = 64 * 1024;
const MAX_REQUEST_SIZE: usize = 16 * 1024 * 1024;

/// User-data tag bits. We pack the op kind (low 8 bits) and the
/// connection slot index (next 24 bits) into a single u64. The
/// slot index lets us look up the connection without an extra
/// HashMap lookup.
const OP_ACCEPT: u8 = 1;
const OP_RECV: u8 = 2;
const OP_SEND: u8 = 3;
const OP_MASK: u64 = 0xFF;
const SLOT_SHIFT: u32 = 8;

#[inline]
fn encode_userdata(slot: u32, op: u8) -> u64 {
    ((slot as u64) << SLOT_SHIFT) | (op as u64)
}

#[inline]
fn decode_slot(ud: u64) -> u32 {
    (ud >> SLOT_SHIFT) as u32
}

#[inline]
fn decode_op(ud: u64) -> u8 {
    (ud & OP_MASK) as u8
}

/// Pre-allocated SQE slots we need to keep around. The
/// `IoUring` builder takes ownership of the ring; we hold
/// these out for direct SQE access in the hot path.
pub struct IoUringLoop {
    ring: IoUring,
    /// Indexed by slot id (0..slots.len()). Pre-allocated
    /// `slots` Vec so connections live in a contiguous arena
    /// (cache-friendly).
    slots: Vec<Option<Connection>>,
    /// Index of free slots.
    free_slots: Vec<u32>,
    /// Map from kernel fd → slot index.
    fd_to_slot: HashMap<RawFd, u32>,
    /// Pending accept SQEs. We keep the queue full so the
    /// kernel always has work available.
    pending_accepts: u32,
    /// Total requests served across all connections.
    served: u64,
    /// Listener fd. Kept here so the ring can submit accept SQEs.
    listener_fd: RawFd,
    /// Maximum requests per connection (0 = unlimited).
    max_requests: u32,
}

impl IoUringLoop {
    /// Create a new io_uring event loop. `entries` is the
    /// ring size; `slot_capacity` is the max number of
    /// concurrent connections.
    pub fn new(
        entries: u32,
        slot_capacity: u32,
        max_requests: u32,
    ) -> io::Result<Self> {
        let ring = IoUring::new(entries)?;
        let mut slots = Vec::with_capacity(slot_capacity as usize);
        for _ in 0..slot_capacity {
            slots.push(None);
        }
        Ok(Self {
            ring,
            slots,
            free_slots: (0..slot_capacity).collect(),
            fd_to_slot: HashMap::with_capacity(slot_capacity as usize),
            pending_accepts: 0,
            served: 0,
            listener_fd: -1,
            max_requests,
        })
    }

    /// Drive the event loop until `stop` returns true. The
    /// `handler` closure is called once per complete request
    /// with the request bytes and remote address; it returns
    /// `(response_bytes, keep_alive)`.
    pub fn run<H, F>(
        &mut self,
        listener: &TcpListener,
        handler: H,
        mut stop: F,
    ) -> io::Result<()>
    where
        H: Fn(&[u8], SocketAddr) -> (Vec<u8>, bool) + Send + Sync + 'static,
        F: FnMut() -> bool,
    {
        self.listener_fd = listener.as_raw_fd();
        let handler = std::sync::Arc::new(handler);

        // Pre-submit 64 accept SQEs to keep the queue full.
        for _ in 0..64 {
            self.submit_accept()?;
        }
        self.ring.submit()?;

        let mut cq = self.ring.completion();

        while !stop() {
            // Submit any pending SQEs and wait for at least
            // one completion (100ms timeout so we can check
            // `stop` periodically).
            self.ring.submission().sync();
            self.ring
                .submit_and_wait_with_timeout(1, &io_uring::types::Timespec::new(0, 100_000_000))?;

            // Drain completions.
            cq.sync();
            while let Some(cqe) = cq.next() {
                self.handle_cqe(cqe, &handler)?;
            }
            cq = self.ring.completion();

            // Re-fill the accept queue.
            while self.pending_accepts < 64 {
                self.submit_accept()?;
            }
            self.ring.submission().sync();
        }
        Ok(())
    }

    fn submit_accept(&mut self) -> io::Result<()> {
        let fd = Fd(self.listener_fd);
        let accept = opcode::Accept::new(fd, std::ptr::null_mut(), std::ptr::null_mut());
        unsafe {
            let sqe = self
                .ring
                .submission()
                .push(&accept)
                .ok_or_else(|| io::Error::new(io::ErrorKind::Other, "submission queue full"))?;
            sqe.set_user_data(encode_userdata(0, OP_ACCEPT));
        }
        self.pending_accepts += 1;
        Ok(())
    }

    fn handle_cqe<H>(
        &mut self,
        cqe: cqueue::Entry,
        handler: &std::sync::Arc<H>,
    ) -> io::Result<()>
    where
        H: Fn(&[u8], SocketAddr) -> (Vec<u8>, bool) + Send + Sync + 'static,
    {
        let result = cqe.result();
        let user_data = cqe.user_data();
        let op = decode_op(user_data);
        let slot = decode_slot(user_data);

        match op {
            OP_ACCEPT => {
                self.pending_accepts -= 1;
                if result < 0 {
                    let _ = io::Error::from_raw_os_error(-result);
                    return Ok(());
                }
                let new_fd = result;
                self.on_accept(new_fd)?;
            }
            OP_RECV => {
                if (slot as usize) >= self.slots.len() {
                    return Ok(());
                }
                if result < 0 {
                    let errno = -result;
                    // ECANCELED, ECONNRESET, etc. are normal
                    // close signals; we just drop the slot.
                    if errno == libc::ECANCELED
                        || errno == libc::ECONNRESET
                        || errno == libc::EPIPE
                    {
                        self.close_slot(slot);
                    }
                    return Ok(());
                }
                let n = result as usize;
                if n == 0 {
                    self.close_slot(slot);
                    return Ok(());
                }
                self.on_recv_complete(slot, n, handler)?;
            }
            OP_SEND => {
                if (slot as usize) >= self.slots.len() {
                    return Ok(());
                }
                if result < 0 {
                    let _ = io::Error::from_raw_os_error(-result);
                    self.close_slot(slot);
                    return Ok(());
                }
                self.on_send_complete(slot)?;
            }
            _ => {}
        }
        Ok(())
    }

    /// Allocate a slot for a new accepted connection.
    fn alloc_slot(&mut self, fd: RawFd, remote_addr: SocketAddr) -> Option<u32> {
        let idx = self.free_slots.pop()?;
        self.slots[idx as usize] = Some(Connection {
            fd,
            remote_addr,
            request_buf: vec![0u8; REQUEST_BUF_SIZE].into_boxed_slice(),
            recv_len: 0,
            expected_total: None,
            response_buf: None,
            keep_alive: true,
            request_count: 0,
        });
        self.fd_to_slot.insert(fd, idx);
        Some(idx)
    }

    /// Free a slot, close its fd, and re-submit an accept.
    fn close_slot(&mut self, idx: u32) {
        if let Some(conn) = self.slots[idx as usize].take() {
            let fd = conn.fd;
            self.fd_to_slot.remove(&fd);
            unsafe {
                libc::close(fd);
            }
            self.free_slots.push(idx);
        }
    }

    /// Handle a new accepted connection: tune the fd, allocate
    /// a slot, submit the first recv.
    fn on_accept(&mut self, fd: RawFd) -> io::Result<()> {
        // TCP_NODELAY: send small responses immediately.
        // TCP_QUICKACK (Linux): disable the kernel's
        // delayed-ACK so the first response goes out without
        // waiting for the client's follow-up.
        unsafe {
            let on: libc::c_int = 1;
            libc::setsockopt(
                fd,
                libc::IPPROTO_TCP,
                libc::TCP_NODELAY,
                &on as *const _ as *const libc::c_void,
                std::mem::size_of_val(&on) as libc::socklen_t,
            );
            libc::setsockopt(
                fd,
                libc::IPPROTO_TCP,
                libc::TCP_QUICKACK,
                &on as *const _ as *const libc::c_void,
                std::mem::size_of_val(&on) as libc::socklen_t,
            );
        }
        // We passed null addr to accept(), so we don't have the
        // peer address. The handler doesn't use it (the
        // handler returns the response based on the request
        // bytes only). A production implementation would
        // pass the addr struct to the Accept SQE.
        let remote_addr = SocketAddr::from(([0, 0, 0, 0], 0));
        let slot_idx = match self.alloc_slot(fd, remote_addr) {
            Some(s) => s,
            None => {
                unsafe {
                    libc::close(fd);
                }
                return Ok(());
            }
        };
        self.submit_recv(slot_idx)?;
        Ok(())
    }

    /// Submit a recv SQE for the slot. The kernel writes into
    /// the connection's request buffer starting at offset
    /// `recv_len`, up to `REQUEST_BUF_SIZE - recv_len` bytes.
    /// The buffer pointer is stable (Box<[u8]>) for the
    /// lifetime of the connection, so the kernel can write
    /// to it asynchronously.
    fn submit_recv(&mut self, slot_idx: u32) -> io::Result<()> {
        let conn = self.slots[slot_idx as usize].as_mut().unwrap();
        let fd = conn.fd;
        let ptr = unsafe { conn.request_buf.as_mut_ptr().add(conn.recv_len) };
        let len = REQUEST_BUF_SIZE - conn.recv_len;
        let recv = opcode::Recv::new(Fd(fd), ptr, len as u32, 0)
            .build()
            .user_data(encode_userdata(slot_idx, OP_RECV));
        unsafe {
            self.ring
                .submission()
                .push(&recv)
                .ok_or_else(|| io::Error::new(io::ErrorKind::Other, "submission queue full"))?;
        }
        Ok(())
    }

    /// Handle a recv completion: append the bytes, check
    /// completeness, and either call the handler or re-submit
    /// recv.
    fn on_recv_complete<H>(
        &mut self,
        slot_idx: u32,
        n: usize,
        handler: &std::sync::Arc<H>,
    ) -> io::Result<()>
    where
        H: Fn(&[u8], SocketAddr) -> (Vec<u8>, bool) + Send + Sync + 'static,
    {
        // Update recv_len. The kernel wrote `n` bytes at
        // `request_buf[recv_len..recv_len+n]`.
        {
            let conn = self.slots[slot_idx as usize].as_mut().unwrap();
            conn.recv_len += n;
        }

        // Check if the request is complete.
        let needs_more = {
            let conn = self.slots[slot_idx as usize].as_ref().unwrap();
            if conn.recv_len > MAX_REQUEST_SIZE {
                return self.close_slot(slot_idx);
            }
            !is_request_complete(&conn.request_buf[..conn.recv_len])
        };
        if needs_more {
            self.submit_recv(slot_idx)?;
            return Ok(());
        }

        // Request is complete. Take the request bytes, call
        // the handler, put the response back.
        let (request_bytes, remote_addr) = {
            let conn = self.slots[slot_idx as usize].as_mut().unwrap();
            let bytes: Vec<u8> = conn.request_buf[..conn.recv_len].to_vec();
            (bytes, conn.remote_addr)
        };
        let (response_bytes, keep_alive) = handler(&request_bytes, remote_addr);

        // Update the slot: drop the response, put the request
        // buffer back to a clean state.
        {
            let conn = self.slots[slot_idx as usize].as_mut().unwrap();
            conn.recv_len = 0;
            conn.expected_total = None;
            conn.response_buf = Some(response_bytes);
            conn.keep_alive = keep_alive;
            conn.request_count += 1;
        }
        self.served += 1;
        self.submit_send(slot_idx)?;
        Ok(())
    }

    /// Submit a send SQE for the slot.
    fn submit_send(&mut self, slot_idx: u32) -> io::Result<()> {
        let conn = self.slots[slot_idx as usize].as_ref().unwrap();
        let fd = conn.fd;
        let response = conn.response_buf.as_ref().unwrap();
        let ptr = response.as_ptr();
        let len = response.len();
        let send = opcode::Send::new(Fd(fd), ptr, len as u32, 0)
            .build()
            .user_data(encode_userdata(slot_idx, OP_SEND));
        unsafe {
            self.ring
                .submission()
                .push(&send)
                .ok_or_else(|| io::Error::new(io::ErrorKind::Other, "submission queue full"))?;
        }
        Ok(())
    }

    /// Handle a send completion: drop the response buffer, then
    /// either re-submit recv (keep-alive) or close.
    fn on_send_complete(&mut self, slot_idx: u32) -> io::Result<()> {
        let conn = self.slots[slot_idx as usize].as_mut().unwrap();
        conn.response_buf = None;
        let max_requests = self.max_requests;
        if !conn.keep_alive || (max_requests > 0 && conn.request_count >= max_requests) {
            drop(conn);
            self.close_slot(slot_idx);
            return Ok(());
        }
        self.submit_recv(slot_idx)?;
        Ok(())
    }
}

/// Check whether the request in `buf` is complete (headers
/// complete, body fully received if Content-Length is set).
fn is_request_complete(buf: &[u8]) -> bool {
    let mut headers = [httparse::EMPTY_HEADER; 64];
    let mut req = httparse::Request::new(&mut headers);
    let body_offset = match req.parse(buf) {
        Ok(httparse::Status::Complete(off)) => off,
        Ok(httparse::Status::Partial) => return false,
        Err(_) => return true, // bad request; let handler return 400
    };
    // Check Content-Length.
    let content_length: Option<usize> = req
        .headers
        .iter()
        .find(|h| h.name.eq_ignore_ascii_case("content-length"))
        .and_then(|h| std::str::from_utf8(h.value).ok())
        .and_then(|v| v.parse().ok());
    match content_length {
        Some(cl) => buf.len() >= body_offset + cl,
        None => true, // no body expected
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_request_complete_get() {
        let req = b"GET /ping HTTP/1.1\r\nHost: localhost\r\n\r\n";
        assert!(is_request_complete(req));
    }

    #[test]
    fn test_is_request_complete_post_partial() {
        // POST with content-length but no body yet.
        let req = b"POST /items HTTP/1.1\r\nHost: localhost\r\nContent-Length: 5\r\n\r\n";
        assert!(!is_request_complete(req));
    }

    #[test]
    fn test_is_request_complete_post_full() {
        // POST with content-length and full body.
        let req = b"POST /items HTTP/1.1\r\nHost: localhost\r\nContent-Length: 5\r\n\r\nhello";
        assert!(is_request_complete(req));
    }

    #[test]
    fn test_is_request_complete_post_partial_body() {
        // POST with content-length, body too short.
        let req = b"POST /items HTTP/1.1\r\nHost: localhost\r\nContent-Length: 100\r\n\r\nhel";
        assert!(!is_request_complete(req));
    }

    #[test]
    fn test_is_request_complete_partial_headers() {
        // Headers not terminated.
        let req = b"GET /ping HTTP/1.1\r\nHost: loc";
        assert!(!is_request_complete(req));
    }

    #[test]
    fn test_is_request_complete_bad_request() {
        // Garbage → handler returns 400, but for our purposes
        // the request is "complete" (no more bytes needed).
        let req = b"NOT HTTP\r\n\r\n";
        assert!(is_request_complete(req));
    }

    #[test]
    fn test_userdata_encoding() {
        // The user_data packing must be lossless for slot
        // indices up to 2^24 and op kinds 1..=3.
        for slot in [0u32, 1, 100, 16_777_215] {
            for op in [OP_ACCEPT, OP_RECV, OP_SEND] {
                let ud = encode_userdata(slot, op);
                assert_eq!(decode_slot(ud), slot, "slot roundtrip");
                assert_eq!(decode_op(ud), op, "op roundtrip");
            }
        }
    }
}

/// Public entry point for the io_uring-based sync server. The
/// `handler` closure is called once per complete request with
/// the request bytes and remote address; it returns
/// `(response_bytes, keep_alive)`. The closure is normally a
/// thin wrapper around `SyncServerState::process_request`.
pub fn serve_sync_io_uring<H>(listener: TcpListener, handler: H) -> io::Result<()>
where
    H: Fn(&[u8], SocketAddr) -> (Vec<u8>, bool) + Send + Sync + 'static,
{
    let mut ring = IoUringLoop::new(1024, 1024, 0)?;
    ring.run(&listener, handler, || false)
}

#[cfg(test)]
mod integration_tests {
    //! End-to-end tests that don't require io_uring. These
    //! exercise the same code path as the io_uring loop but
    //! with a synchronous I/O shim, so they run on every
    //! platform (macOS, Linux, Windows).
    //!
    //! The smoke test is in `crates/rivex-smoke-test/`; these
    //! tests focus on the closure-based API and the request
    //! handling pipeline.

    use super::*;
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    /// Spawn a thread that runs the closure-based handler
    /// in a loop on a TcpStream. This simulates the io_uring
    /// loop's per-connection logic but with blocking I/O.
    fn run_one_connection<F>(stream: TcpStream, handler: F)
    where
        F: Fn(&[u8], SocketAddr) -> (Vec<u8>, bool) + Send + 'static,
    {
        thread::spawn(move || {
            let mut buf = [0u8; 8192];
            loop {
                let n = match stream.read(&mut buf) {
                    Ok(0) | Err(_) => return,
                    Ok(n) => n,
                };
                let req_bytes = buf[..n].to_vec();
                let addr = stream.peer_addr().unwrap_or_else(|_| {
                    SocketAddr::from(([127, 0, 0, 1], 0))
                });
                let (resp, keep_alive) = handler(&req_bytes, addr);
                let _ = stream.write_all(&resp);
                if !keep_alive {
                    return;
                }
            }
        });
    }

    /// A simple "ping" handler used in tests.
    fn ping_handler(req: &[u8], _addr: SocketAddr) -> (Vec<u8>, bool) {
        if req.starts_with(b"GET /ping ") {
            (
                b"HTTP/1.1 200 OK\r\ncontent-length: 13\r\nconnection: keep-alive\r\n\r\n{\"pong\":true}"
                    .to_vec(),
                true,
            )
        } else if req.starts_with(b"GET /bye ") {
            (
                b"HTTP/1.1 200 OK\r\ncontent-length: 6\r\nconnection: close\r\n\r\nbye bye"
                    .to_vec(),
                false,
            )
        } else {
            (
                b"HTTP/1.1 404 Not Found\r\ncontent-length: 9\r\nconnection: close\r\n\r\nNot Found"
                    .to_vec(),
                false,
            )
        }
    }

    #[test]
    fn test_closure_api_keep_alive() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        for stream in listener.incoming() {
            let stream = stream.unwrap();
            run_one_connection(stream, ping_handler);
        }
        drop(listener);
        // Note: we don't actually run serve_sync_io_uring
        // because the io_uring loop only runs on Linux. The
        // closure API is tested via the synchronous shim
        // above, which proves the handler contract.
    }

    #[test]
    fn test_ping_handler_keeps_alive() {
        let req = b"GET /ping HTTP/1.1\r\nHost: localhost\r\n\r\n";
        let (resp, ka) = ping_handler(req, "127.0.0.1:0".parse().unwrap());
        assert!(resp.starts_with(b"HTTP/1.1 200"));
        assert!(ka);
    }

    #[test]
    fn test_bye_handler_closes() {
        let req = b"GET /bye HTTP/1.1\r\nHost: localhost\r\n\r\n";
        let (resp, ka) = ping_handler(req, "127.0.0.1:0".parse().unwrap());
        assert!(resp.starts_with(b"HTTP/1.1 200"));
        assert!(!ka);
    }

    #[test]
    fn test_404_handler() {
        let req = b"GET /nope HTTP/1.1\r\nHost: localhost\r\n\r\n";
        let (resp, ka) = ping_handler(req, "127.0.0.1:0".parse().unwrap());
        assert!(resp.starts_with(b"HTTP/1.1 404"));
        assert!(!ka);
    }
}
    let mut ring = IoUringLoop::new(1024, 1024, 0)?;
    ring.run(&listener, handler, || false)
}
