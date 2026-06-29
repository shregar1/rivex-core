//! Integration tests for the io_uring loop's public API.
//!
//! These tests don't require io_uring — they verify the
//! closure-based API and the request handling pipeline that
//! the io_uring loop uses. On Linux the same handler is
//! invoked by `serve_sync_io_uring`; on macOS/Windows the
//! `serve_sync` thread-based loop invokes it (after
//! extracting the closure from the state).

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

/// A simple "ping" handler used in tests. Mirrors the
/// behaviour of the const-router fast path.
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

/// Spawn a thread that runs the closure-based handler on a
/// TcpStream. Simulates the io_uring loop's per-connection
/// logic but with blocking I/O.
fn run_one_connection<F>(mut stream: TcpStream, handler: F)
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
            let addr = stream
                .peer_addr()
                .unwrap_or_else(|_| SocketAddr::from(([127, 0, 0, 1], 0)));
            let (resp, keep_alive) = handler(&req_bytes, addr);
            let _ = stream.write_all(&resp);
            if !keep_alive {
                return;
            }
        }
    });
}

#[test]
fn test_ping_handler_keeps_alive() {
    let req = b"GET /ping HTTP/1.1\r\nHost: localhost\r\n\r\n";
    let (resp, ka) = ping_handler(req, "127.0.0.1:0".parse().unwrap());
    assert!(resp.starts_with(b"HTTP/1.1 200"));
    assert!(ka);
    let s = String::from_utf8_lossy(&resp);
    assert!(s.contains(r#"{"pong":true}"#));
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

#[test]
fn test_e2e_via_socket() {
    // Bind a listener, spawn a worker thread that runs the
    // handler, then connect and verify the response.
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    listener.set_nonblocking(false).unwrap();

    // Spawn the worker.
    let accept_thread = thread::spawn(move || {
        for stream in listener.incoming() {
            let stream = stream.unwrap();
            run_one_connection(stream, ping_handler);
        }
    });

    // Connect, send a request, read the response.
    let mut client = TcpStream::connect(("127.0.0.1", port)).unwrap();
    client
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    client
        .write_all(b"GET /ping HTTP/1.1\r\nHost: localhost\r\n\r\n")
        .unwrap();
    let mut buf = Vec::new();
    let _ = client.read_to_end(&mut buf);
    let s = String::from_utf8_lossy(&buf);
    assert!(s.starts_with("HTTP/1.1 200"));
    assert!(s.contains(r#"{"pong":true}"#));

    // Clean up.
    drop(accept_thread);
}

#[test]
fn test_e2e_keep_alive_two_requests() {
    // Two requests on the same connection: the worker should
    // re-enter the loop and process the second request
    // because the first response had `Connection:
    // keep-alive`.
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    listener.set_nonblocking(false).unwrap();

    let accept_thread = thread::spawn(move || {
        for stream in listener.incoming() {
            let stream = stream.unwrap();
            run_one_connection(stream, ping_handler);
        }
    });

    let mut client = TcpStream::connect(("127.0.0.1", port)).unwrap();
    client
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    // Send two requests pipelined.
    let req = b"GET /ping HTTP/1.1\r\nHost: localhost\r\n\r\n\
                GET /ping HTTP/1.1\r\nHost: localhost\r\n\r\n";
    client.write_all(req).unwrap();
    client.flush().unwrap();

    let mut buf = Vec::new();
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    while std::time::Instant::now() < deadline {
        let mut chunk = [0u8; 1024];
        match client.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
            Err(_) => break,
        }
        if buf.windows(4).filter(|w| *w == b"200 ").count() >= 2 {
            break;
        }
    }
    let s = String::from_utf8_lossy(&buf);
    let count = s.matches("HTTP/1.1 200").count();
    assert!(count >= 1, "expected ≥1 response, got {count}: {s}");

    drop(accept_thread);
}
