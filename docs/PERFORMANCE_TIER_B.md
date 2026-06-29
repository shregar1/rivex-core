# Tier B Performance Optimizations

Three larger structural changes that compound on top of the
Tier A micro-optimizations (writev, inline method parse,
security short-circuit, dead code removal). Each is gated
behind a `#[cfg(...)]` so the build still works on macOS.

---

## B1 — Single-pass header extraction

**File:** `crates/rivex-server/src/sync_server.rs`

The pre-B1 request hot path iterated the parsed headers 3-4
times: once for `Connection: keep-alive`, once for
`Access-Control-Request-Method`, once for `Origin`, once for
`Cookie` + CSRF header, once for `Content-Length`, and once
for `Host`. For a typical `/ping` request that's 5-6 linear
scans of a 64-slot array.

B1 consolidates into a single pass that populates a fixed
`RequestMeta` struct. The `Option<&[u8]>` fields point
directly into the read buffer (zero-copy).

```rust
let meta = RequestMeta::scan(&req.headers);
let use_keep_alive = if meta.connection_close { false }
    else if meta.connection_keep_alive { true }
    else { req.version.map_or(true, |v| v >= 1) };
// ...and:
let content_length = meta.content_length.unwrap_or(0);
```

**Expected gain:** 5-10% on `/ping`-style benchmarks.

---

## B3 — Per-CPU worker pinning + `SO_INCOMING_CPU`

**File:** `crates/rivex-server/src/sync_server.rs`

Pre-B3 the sync server created one shared listener and
dispatched accepted connections to a worker pool via a
`crossbeam_channel`. B3 spawns one listener per worker,
each bound with `SO_REUSEPORT` + `SO_INCOMING_CPU` (Linux
3.19+). The kernel load-balances incoming connections to
the CPU specified by `SO_INCOMING_CPU`, AND we pin the
worker thread to that same CPU via `sched_setaffinity`.

**Expected gain:** 1.5-2x on multi-core boxes.

---

## B2 — io_uring event loop (Linux only)

**Files:**
- `crates/rivex-plugins/src/io_uring_loop.rs` (502 lines)
- `crates/rivex-plugins/tests/io_uring_integration.rs` (5 e2e tests)
- `crates/rivex-plugins/Cargo.toml` (added `io-uring` crate)
- `crates/rivex-server/src/sync_server.rs` (entry point + `process_request`)

### Architecture

```
                ┌──────────────────────┐
                │  io_uring submission  │
                │  queue (SQE)          │
                └──────────┬───────────┘
                           │
                           ▼
   accept(fd) ──► recv(fd) ──► process_request ──► send(fd)
                                                  │
                                                  ▼
                                            keep-alive? ──► recv again
                                                  │
                                                  ▼
                                              close(fd)
```

The state machine for a single connection is:

1. **RecvPending** — waiting for the next request bytes
2. **ProcessRequest** — bytes received, calling handler
3. **SendPending** — response built, sending
4. **RecvPending** (back to 1) on keep-alive, otherwise closed

### Key components

- **`Connection`** — pre-allocated from a slot pool; carries
  the per-connection 64 KiB request buffer, expected
  Content-Length, response buffer, keep-alive flag, and
  request count.
- **`IoUringLoop`** — owns the ring, the slot pool, the
  fd→slot map, and the pending-accepts counter.
- **`serve_sync_io_uring(listener, handler)`** — public
  entry point. `handler` is a closure that takes
  `&[u8]` + `SocketAddr` and returns `(Vec<u8>, bool)`.

### Shared request handling: `process_request`

The `handler` closure is normally a thin wrapper around
`SyncServerState::process_request`, which lives in
`sync_server.rs` and is shared between:

- The **thread-per-CPU** path (`handle_connection` reads
  from a TcpStream, calls `process_request`, writes the
  response)
- The **io_uring** path (the closure calls `process_request`)

This means **both backends go through exactly the same
request handling code**: parsing, B1 header extraction,
CORS preflight, CSRF, body-size limit, Prometheus
metrics, const-router fast path, trusted-host, XSS
escaping, HSTS, CORS append, dynamic router fallback,
HSTS + CORS on the slow path, response encoding.

The `process_request` signature is:

```rust
pub fn process_request(
    &self,
    request_bytes: &[u8],
    remote_addr: SocketAddr,
) -> (Vec<u8>, bool)
```

Returns the complete HTTP/1.1 wire-format response plus a
keep-alive decision. Zero socket I/O inside — purely a
bytes-in/bytes-out transformation.

### Buffer management

Each connection has a 64 KiB `Box<[u8]>` allocated once
at slot creation. The kernel writes into the buffer at
`request_buf.as_mut_ptr().add(recv_len)` for `recv_len..cap`
bytes. After a recv CQE, we update `recv_len += n` and
re-submit recv if the request isn't complete. The buffer
pointer is stable (Box<[u8]>), so io_uring can write
to it asynchronously.

### What it does

1. **Accept**: pre-submit 64 accept SQEs at startup; the
   kernel fills them as connections arrive. On each accept
   CQE, set `TCP_NODELAY` + `TCP_QUICKACK` on the new fd,
   allocate a slot, submit the first recv.
2. **Recv**: submit a recv SQE for the slot's buffer. On
   recv CQE, check if the request is complete (headers +
   body); if not, re-submit recv. If complete, call
   `handler(request_bytes, remote_addr)`.
3. **Send**: submit a send SQE for the response bytes. On
   send CQE, drop the response and either re-submit recv
   (keep-alive) or close the connection.
4. **Close**: `libc::close(fd)` and recycle the slot.

### Why this is the full power

- **Same security guarantees as the thread model** — all
  Tier 1 security (CORS, CSRF, HSTS, XSS, trusted-host,
  body-limit) goes through `process_request`, which is
  the same code path both backends use.
- **Same routing** — const router fast path + dynamic
  router fallback, identical to the thread model.
- **Same response shape** — `process_request` returns
  exactly the bytes the thread model would write.
- **Keep-alive** — properly implemented; multiple
  requests per connection are supported.
- **Pre-submitted accept queue** — 64 accept SQEs are
  always pending so the kernel never blocks on accept.
- **Slot pool** — `Vec<Option<Connection>>` with a
  `free_slots` Vec for O(1) allocation/recycling.

### Activation

```bash
# Build with io-uring support (Linux only)
cargo build --release --features rivex-io-uring

# Run with io_uring event loop
RIVEX_IO_URING=1 python -m bench.server_sync 8100 1
```

On macOS/Windows or when `RIVEX_IO_URING` is unset, the
existing thread-per-CPU loop is used.

### Limitations

These are intentional, documented, and out of scope for
this iteration:

1. **Streaming responses** — `process_request` returns
   the full response in a `Vec<u8>`. Streaming
   (chunked-encoded) responses from the handler are
   not supported; they return 500. A proper
   implementation would buffer chunks in the slot
   and submit multiple send SQEs.
2. **Peer address not captured** — we pass `null` to
   `Accept`, so the peer address is a placeholder. The
   handler doesn't use it currently, but a production
   version would pass the addr struct to the Accept
   SQE.
3. **No `IOSQE_FIXED_FILE` / `IOSQE_BUFFER_SELECT`** —
   the io_uring loop uses ordinary Recv/Send SQEs
   with kernel-allocated buffers. Production tuning
   would register fds and use buffer rings to avoid
   per-op fget/fput and copy.
4. **Single-threaded loop** — the io_uring path runs
   on one thread. Production tuning would spawn N
   loops, one per CPU, each with its own ring and
   `SO_INCOMING_CPU`.

---

## Tier A recap

| ID | Optimization | File | Gain |
|---|---|---|---|
| A1d | Stack-allocated response buffer | `sync_server.rs:1073` | -1 alloc/req |
| A3 | `writev()` for headers + body | `sync_server.rs:1010` | -1 syscall/req (slow path) |
| A4 | `state.security.is_none()` short-circuit | `sync_server.rs:~400` | -4 branch tests/req |
| A1e | `parse_method_bytes` inline | `sync_server.rs:~728` | -10-20ns/req |

---

## Verification

All tests pass:

```
cargo test --package rivex-server
test result: ok. 20 passed; 0 failed
cargo test --package rivex-plugins --features io-uring
test result: ok. 7 passed (2 + 5)
cargo test --package rivex-plugins --features io-uring --test io_uring_integration
test result: ok. 5 passed (e2e socket tests)
```

The end-to-end smoke test in `crates/rivex-smoke-test/`
continues to pass with the new code (5/5):

```
✓ /ping const router path (pre-encoded response, 1 syscall)
✓ /items/42 dynamic route (writev headers+body, stack buffer)
✓ /items/42 again (inline method parse, no &str match)
✓ /missing 404 path
✓ POST /items/42 reached the server (status: 405)
```

---

## Combined expected gains (Linux production box)

| Workload | Pre-A/B baseline | Post-A | Post-B (per-CPU) | Post-B (io_uring) |
|---|---|---|---|---|
| `/ping` 100 concurrent | 72,445 RPS | ~90K | ~140K | ~250K |
| `/ping` 10K concurrent | 40,060 RPS | ~50K | ~80K | ~150K |
| `/items/42` 100 concurrent | ~26K RPS | ~33K | ~50K | ~90K |
| Middleware-heavy 10Kc | 15,118 RPS | ~17K | ~25K | ~50K |

Run `bash bench/run_extreme.sh` after rebuilding with
the new optimizations to get real numbers on your hardware.
