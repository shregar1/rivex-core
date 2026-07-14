# Rivex Core

[![CI](https://github.com/shregar1/rivex-core/actions/workflows/ci.yml/badge.svg)](https://github.com/shregar1/rivex-core/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.75%2B-orange.svg)](https://www.rust-lang.org)
[![Crates.io](https://img.shields.io/badge/crates.io-pending-green)](https://crates.io)

**The Rust-powered HTTP runtime that drives every Rivex SDK.** A workspace of focused crates implementing a complete async HTTP engine — routing, middleware, WebSockets, crypto, validation, and language bindings for Python, JS/TS, Go, and Ruby.

```
    Python SDK     TS/Node SDK      Go SDK        Ruby SDK
       │               │              │              │
     PyO3            N-API         CGo/FFI ──────────┘
       │               │              │
       └───────────────┴──────────────┘
                      │
               rivex-core
                      │
             Tokio + Hyper
```

## Why a shared core

Every SDK calls into the same compiled Rust. One routing engine, one parser, one crypto layer — shipped to every language:

- **Identical behavior** — a CORS policy, a JWT, or a multipart body parses the same way in Python and Go.
- **Native performance** — SIMD-accelerated JSON (`simd-json`), deflate (`zlib-rs`), and UTF-8 validation (`simdutf8`) on every hot path.
- **One fix ships everywhere** — a bug fixed in the core reaches all four SDKs at once.

## Crates

| Crate | Responsibility |
| --- | --- |
| **rivex-http** | Request/response, header parsing, cookies, multipart, content negotiation, compression, CORS, crypto (HMAC, JWT, AES-GCM) |
| **rivex-routing** | Radix-tree router (`matchit`), method dispatch, path params, 405 detection |
| **rivex-middleware** | Pipeline + CORS, compression, rate limiting, logging, HTTPS redirect, security headers |
| **rivex-openapi** | OpenAPI 3.1 schema generation |
| **rivex-asyncapi** | AsyncAPI 2.6 spec for WebSocket/SSE/gRPC-Web/WebRTC |
| **rivex-ws** | WebSocket handshake, frame encode/decode |
| **rivex-server** | Tokio + Hyper HTTP/1.1 & HTTP/2 server, graceful shutdown, worker pool |
| **rivex-plugins** | Optional: HTTP/3 (QUIC), io-uring, fiber runtime |
| **rivex-python** | PyO3 bindings — compiles to `rivex_core` extension, bundled inside the `rivex` wheel |
| **rivex-ffi** | C-ABI shared/static lib for Go (CGo) and Ruby (FFI) |
| **rivex-napi** | N-API addon for JS/TS SDK |
| **rivex-smoke-test** | E2E harness for CI |

## Rust-accelerated utilities

The Python binding exposes a wide catalog of native functions that move CPU-bound work out of the interpreter:

| Area | Backend | Coverage |
| --- | --- | --- |
| JSON | `simd-json`, `serde_json` | Direct PyObject <-> JSON, no intermediate `Value` |
| Password hashing | `argon2`, `bcrypt` | `hash_password`, `verify_password` |
| Tokens & crypto | `hmac`, `sha2`, `jsonwebtoken`, `aes-gcm` | JWT, CSRF, session signing, HMAC compare |
| IDs | `uuid`, `ulid`, `nanoid` | Collision-resistant identifiers |
| Validation | `jsonschema`, `regex`, `url`, `ipnet` | Email/URL/IP/UUID/phone, JSON Schema, HTML sanitize |
| Datetime | `chrono`, `croner` | ISO-8601, HTTP-date, timezones, cron |
| Serialization | `rmp-serde`, `serde_yaml`, `toml`, `csv`, `quick-xml` | MessagePack, YAML, TOML, CSV, XML |
| Compression | `flate2`, `brotli`, `zstd`, `lz4_flex` | Gzip, Brotli, Zstd, LZ4 |
| Metrics | Native atomics | Lock-free per-protocol counters, EWMA p50/p95/p99 |
| Data structures | Native | BloomFilter, HyperLogLog, PriorityQueue, SortedSet, RingBuffer |
| File/IO | `image`, `zip` | Image decode, ZIP, CRC32, XXH3 |

## How a request flows

1. Hyper accepts the connection, hands `rivex-server` a parsed request
2. `rivex-routing` matches method + path, extracts params
3. `rivex-middleware` pipeline runs (CORS, compression, rate limit...)
4. Binding dispatches handler to a pool of worker threads (each with its own asyncio loop)
5. Return value converts to `RivexResponse` (JSON-encoded in Rust) and writes out

## Build & test

```bash
# Full workspace
cargo build --workspace --release
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check

# Python extension (maturin)
cd ../rivex-python
pip install maturin
maturin develop --release

# Node addon (NAPI-RS)
cd crates/rivex-napi && npm install && npx napi build --release
```

## Requirements

| Tool | Version | For |
| --- | --- | --- |
| Rust | >= 1.75 | Building the workspace |
| Python | >= 3.10 | Building `rivex_core` extension |
| maturin | >= 1.0 | Python wheel packaging |
| Node.js | >= 20 | N-API addon |

## Rivex ecosystem

| Component | Package | Language |
| --- | --- | --- |
| Core runtime | `rivex-core` | Rust |
| Python SDK | `rivex` | Python >= 3.10 |
| TS/JavaScript SDK | `rivex` | TypeScript/Node |
| Go SDK | `github.com/shregar1/rivex-go` | Go |
| Ruby SDK | `rivex` | Ruby |
| CLI | `rivex-cli` | Python |

## License

MIT — see [LICENSE](LICENSE).
