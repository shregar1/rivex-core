# Rivex Core

**The Rust-powered HTTP runtime that drives every Rivex SDK.**

[![CI](https://github.com/rivex-dev/core.rivex.vexarr.com/actions/workflows/ci.yml/badge.svg)](https://github.com/rivex-dev/core.rivex.vexarr.com/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.75%2B-orange.svg)](https://www.rust-lang.org)

---

## What it is

`rivex-core` is the **shared engine** behind every Rivex SDK. It is a Cargo
workspace of focused Rust crates that, together, implement a complete async
HTTP runtime — the network listener, the request parser, the router, the
middleware pipeline, WebSocket framing, JSON encode/decode, crypto, hashing,
and validation.

The Rivex SDKs for Python, JavaScript/TypeScript, Go, and Ruby are **thin,
idiomatic bindings over this one core**. They do not reimplement routing,
parsing, or validation in their host language; they call straight into the
compiled Rust through a native extension.

Why this matters:

- **Consistent behavior across languages.** A path pattern, a CORS policy, a
  JWT, or a multipart body parses *identically* whether you are writing an app
  in Python or Go, because there is exactly one implementation.
- **Performance everywhere.** The hot paths — accept loop, header decode,
  route matching, JSON serialization — run as native, SIMD-accelerated Rust
  (`simdutf8`, `simd-json`, a `zlib-rs` deflate backend). Every SDK inherits
  that speed without a per-language rewrite.
- **One place to fix things.** A bug fixed or a primitive added in the core
  ships to all four SDKs at once.

```
        Python SDK    TS / Node SDK    Go SDK      Ruby SDK
            │              │             │            │
          PyO3          N-API        CGo / C-ABI FFI ─┘
            │              │             │
            └──────────────┴─────────────┘
                           │
                    rivex-core  (this workspace)
                           │
                  Tokio + Hyper async runtime
```

## Architecture — what lives in the core

The workspace is split into single-responsibility crates. The first nine are
pure Rust building blocks; the last three are the language-binding shells;
`rivex-asyncapi` ships its own spec generator and `rivex-smoke-test` is the
end-to-end harness CI uses to exercise the live binaries.

| Crate | Responsibility |
| --- | --- |
| `rivex-http` | Request/response primitives; header parsing; query-string and multipart parsing; cookies (`Cookie` / `Set-Cookie`); content negotiation (`Accept`); gzip/deflate compression; static-file serving + MIME detection; CORS helpers; HMAC-SHA256, MD5, base64/base64url, JWT (HS256), and session/CSRF token crypto. |
| `rivex-routing` | Route-matching engine: a radix-tree router built on `matchit`, with method-based dispatch, type-constrained path parameters, and `405 Method Not Allowed` detection. Also hosts the pre-baked const-route cache (`ConstRouter`) that short-circuits static endpoints before the trie is consulted. |
| `rivex-middleware` | The middleware `Pipeline` plus built-ins: CORS, compression, request logging, rate limiting, and HTTPS redirect. |
| `rivex-openapi` | OpenAPI 3.1 schema and document generation via a builder API. |
| `rivex-asyncapi` | AsyncAPI 2.6.0 spec and HTML doc generation for event-driven surfaces (WebSocket, SSE, MQTT, gRPC-Web, WebRTC). |
| `rivex-ws` | WebSocket upgrade handshake (`Sec-WebSocket-Accept`), frame encode/decode, and message types (Text, Binary, Ping, Pong, Close). |
| `rivex-server` | The async HTTP server built on **Tokio + Hyper** (HTTP/1.1 and HTTP/2), a std::thread sync server, graceful shutdown, multi-process worker pool, and a WebSocket route table. |
| `rivex-plugins` | Optional feature-gated drivers: HTTP/3 over QUIC, Linux io-uring, and a fiber-runtime engine. Built behind Cargo features so the default build stays minimal. |
| `rivex-smoke-test` | End-to-end harness that starts the binary, fires real HTTP/WebSocket requests against it, and asserts the responses. Used by CI to verify the workspace builds and runs on every supported platform. |
| `rivex-python` | **PyO3** bindings — compiles to the `rivex_core` Python extension module that's bundled inside the `rivex` wheel (no separate `rivex-core` package to install). |
| `rivex-ffi` | **C-ABI** shared/static library (`cdylib` + `staticlib`) for Go (CGo) and Ruby (FFI) consumers. The generated header is `crates/rivex-ffi/include/rivex_ffi.h`. |
| `rivex-napi` | **N-API** native addon (NAPI-RS) for the JavaScript/TypeScript SDK. |

### Beyond HTTP: the Rust-accelerated utility surface

The Python binding (`rivex-python`) exposes far more than the server. It
registers a large catalog of native functions and classes that the SDK uses to
move CPU-bound work out of the interpreter. These delegate to battle-tested
Rust crates rather than pure-Python implementations:

| Area | Backed by | What it covers |
| --- | --- | --- |
| JSON | `simd-json`, `serde_json`, `itoa`/`ryu` | Direct `PyObject` ⇄ JSON-bytes encode/decode (no intermediate `serde_json::Value`). |
| Password hashing | `argon2` (Argon2id), `bcrypt` | `hash_password` / `verify_password`, plus algorithm-specific helpers. |
| Tokens & crypto | `hmac`, `sha2`, `jsonwebtoken`, `aes-gcm`, `pbkdf2`, `ed25519-dalek` | JWT, session signing, CSRF, HMAC compare, MD5. |
| ID generation | `uuid` (v4/v7), `ulid`, `nanoid` | Collision-resistant identifiers. |
| Validation | `jsonschema`, `regex`, `url`, `ipnet`, `ammonia` | Email/URL/IP/UUID/phone checks, JSON-Schema validation, HTML sanitization, Luhn/IBAN. |
| Regex | `regex` | Compiled-pattern matching, find-all, replace, split. |
| Datetime | `chrono`, `chrono-tz`, `croner` | ISO-8601 and HTTP-date parsing/formatting, timezones, cron. |
| Encoding | `base64ct`, `percent-encoding` | base64 / base64url / hex / URL encode-decode. |
| Serialization | `rmp-serde`, `serde_yaml`, `toml`, `csv`, `quick-xml` | MessagePack, YAML, TOML, CSV, XML. |
| Compression | `flate2`, `brotli`, `zstd`, `lz4_flex` | Gzip, Brotli, Zstd, LZ4. |
| Text | `unicode-normalization`, `pulldown-cmark`, `similar` | Markdown, diff, Levenshtein, tokenization. |
| Platform metrics | native (atomics) | Lock-free per-protocol counters and EWMA p50/p95/p99 latency quantiles for HTTP, WebSocket, WebRTC, and gRPC — plus a shared adapter-health registry. Exposed to all SDKs via PyO3, C-ABI, and N-API. |
| Data structures | native | BloomFilter, HyperLogLog, PriorityQueue, SortedSet, RingBuffer, concurrent `SharedState` (`dashmap`). |
| File / IO | `image`, `zip`, `crc32fast`, `xxhash-rust` | Image decode, zip, checksums. |

> Note: this rich utility surface is exposed through the **Python** binding
> today. The C-ABI (`rivex-ffi`) and N-API (`rivex-napi`) shells currently
> bridge the HTTP server, routing, a focused subset of utilities, and the
> **platform metrics** module (all protocol counters + adapter registry).
>
> The Python SDK also exposes an **AsyncAPI** surface
> (`rivex.asyncapi.generate_asyncapi`) backed by `rivex-asyncapi` for
> documenting event-driven endpoints (WebSocket / SSE / gRPC-Web / WebRTC),
> matching the schema shape used by the OpenAPI surface in
> `rivex-openapi`.

### How a request flows

For a server-mode handler (e.g. the Python SDK in production):

1. Hyper accepts the connection and hands `rivex-server` a parsed request.
2. `rivex-routing` matches the method + path to a registered handler and
   extracts path parameters.
3. The `rivex-middleware` pipeline runs (CORS, compression, rate limiting…).
4. The binding dispatches the matched handler to the host language. In the
   Python binding this crosses into a **pool of worker threads** (sized from
   `RIVEX_WORKERS` or auto-detected CPU count, clamped to `[2, 32]`), each
   running its own asyncio event loop so sync and `async def` handlers, plus
   streaming and WebSocket handlers, all run concurrently under the GIL.
5. The handler's return value is converted back into a `RivexResponse`
   (JSON-encoded in Rust where possible) and written out by Hyper.

## How the SDKs bind to it

Each SDK uses the native interop mechanism that is idiomatic for its language.
All of them link against the same underlying Rust crates.

| SDK | Binding mechanism | Crate | Published artifact |
| --- | --- | --- | --- |
| Python | PyO3 native extension (built with **maturin**) | `rivex-python` | PyPI wheel `rivex` (import name `rivex_core` — the extension module bundled inside the wheel) |
| TypeScript / Node | N-API native addon (**NAPI-RS**) | `rivex-napi` | npm package `rivex-native` |
| Go | CGo over the C ABI | `rivex-ffi` | `cdylib` / `staticlib` + `rivex_ffi.h` |
| Ruby | FFI gem over the C ABI | `rivex-ffi` | `cdylib` + `rivex_ffi.h` |

- **`rivex-python`** builds a `cdylib` named `rivex_core` and registers its
  `#[pymodule] fn rivex_core(...)`. The wheel is published to PyPI as
  **`rivex-core`** and consumed by the Python SDK (`rivex`).
- **`rivex-ffi`** exposes opaque handles and `extern "C"` functions (each
  `*_new` paired with a `*_free`). Route handlers are C function pointers with
  a threaded-through `user_data` pointer, dispatched from a Tokio-backed worker
  pool. The generated header lives at
  `crates/rivex-ffi/include/rivex_ffi.h`.
- **`rivex-napi`** exposes `#[napi]` objects and a `ThreadsafeFunction`-based
  handler bridge so JS callbacks run safely off the Tokio runtime; prebuilt
  binaries target macOS (x64/arm64), Linux (x64/arm64), and Windows (x64).

## Requirements

| Tool | Version | Needed for |
| --- | --- | --- |
| Rust | **1.75+** (MSRV, enforced in CI) | building/testing the whole workspace |
| Python | **3.10+** | building the `rivex_core` extension |
| maturin | **>=1.0, <2.0** | packaging the Python wheel |
| Node.js | **>=20** | building the N-API addon |

Install Rust via [rustup](https://rustup.rs). The deflate backend uses the
pure-Rust `zlib-rs`, so **no C toolchain is required** for a standard build.

## Building

### The Rust workspace

```bash
# Build everything (release)
cargo build --workspace --release

# Run the full test suite (unit tests live in #[cfg(test)] modules per crate)
cargo test --workspace

# Lint and format — exactly what CI enforces
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check

# Build the API docs
cargo doc --workspace --no-deps
```

### The Python extension (maturin)

`pyproject.toml` points maturin at `crates/rivex-python` and builds the
extension module `rivex_core`:

```bash
python -m venv .venv
source .venv/bin/activate
pip install maturin

# Build + install into the active venv (for local development / testing)
maturin develop --release

# Or produce a distributable wheel under target/wheels/
maturin build --release
```

The resulting wheel is published to PyPI as **`rivex`** (the compiled
`rivex_core` extension module is bundled inside — there is no separate
`rivex-core` package to install). A type stub (`rivex_core.pyi`) ships inside
the wheel.

### The Node addon (NAPI-RS)

```bash
cd crates/rivex-napi
npm install
npx napi build --release      # emits the .node addon + index.d.ts
```

### Continuous integration

`.github/workflows/ci.yml` runs `cargo check`, `cargo fmt --check`,
`cargo clippy -D warnings`, `cargo doc`, and `cargo test --workspace` on
**stable + Rust 1.75 (MSRV)** across Ubuntu and macOS. It then builds wheels
via `PyO3/maturin-action` for CPython **3.10–3.13** across manylinux
(x86_64 / aarch64), macOS (x86_64 / arm64), and Windows (x64), plus an sdist.
Pushing a version bump to `main` cuts a GitHub Release and publishes the wheel
to PyPI.

## The Rivex ecosystem

Every Rivex SDK is a thin, idiomatic binding over this **Rust core (`rivex-core`)**, so routing, validation, and raw performance stay consistent across languages.

| Component | Package / module | Language |
| --- | --- | --- |
| Core runtime | `rivex-core` | Rust |
| Python SDK | `rivex` | Python ≥ 3.10 |
| TypeScript / JavaScript SDK | `rivex` | TypeScript / Node |
| Go SDK | `github.com/rivex-dev/rivex-go` | Go |
| Ruby SDK | `rivex` | Ruby |
| CLI | `rivex-cli` | Python |

## Contributing

See [`CONTRIBUTING.md`](CONTRIBUTING.md) for the full workflow. In short:

1. Branch from `main`.
2. Add unit tests alongside your change (`#[cfg(test)]` modules; `#[tokio::test]`
   for async code).
3. Run the CI gate locally before pushing:
   ```bash
   cargo fmt --all --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   ```
4. Open a PR targeting `main`.

All crates share one version, set in `[workspace.package]` of the root
`Cargo.toml`. The project follows [Semantic Versioning](https://semver.org/)
and is pre-1.0, so expect breaking changes between `0.x` releases; see
[`CHANGELOG.md`](CHANGELOG.md).

## License

MIT — see [`LICENSE`](LICENSE). All workspace crates inherit `license = "MIT"`
from `[workspace.package]`.
