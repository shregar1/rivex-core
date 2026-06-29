# Rivex Multi-Language SDK

Rivex exposes its high-performance Rust runtime to **6 languages** through a
shared core + language-specific binding layers. All languages share the same
underlying engine — every function call is backed by Rust.

## Supported Languages

| Language | Package | Binding Mechanism | Status |
|----------|---------|-------------------|--------|
| **Rust** | `rivex-sdk` | Native re-export crate | Native |
| **Python** | `rivex` | PyO3 (`rivex_core` module) | Production |
| **Node.js** | `rivex` (npm) | NAPI-RS `.node` addon | Production |
| **Go** | `github.com/rivex-dev/rivex-go` | CGo over `librivex_ffi` | Stable |
| **Ruby** | `rivex` (gem) | FFI over `librivex_ffi` | Stable |
| **C** | `rivex.h` + `librivex_ffi` | Direct C ABI calls | Stable |

## Build

```bash
# Build everything for the native target
make build-all

# Or using just
just build-all

# Generate C headers
make headers
# or: cbindgen --config cbindgen.toml --crate rivex-ffi --output include/rivex.h
```

## Cross-Compilation

```bash
# Build for all supported platforms
make cross-all

# Docker multi-arch build
make docker-build
```

## Usage Examples

### Rust

```toml
[dependencies]
rivex-sdk = { git = "https://github.com/rivex-dev/core.rivex.vexarr.com" }
```

```rust
use rivex_sdk::prelude::*;

#[tokio::main]
async fn main() {
    let mut server = Server::new();
    server.add_route("GET", "/", |_| {
        http::response::json(200, r#"{"hello":"world"}"#)
    });
    server.serve("0.0.0.0:8080").await.unwrap();
}
```

### Python

```bash
pip install rivex
```

```python
from rivex import hash_password, verify_password, jwt_encode

hash = hash_password("my-password")
assert verify_password("my-password", hash)

token = jwt_encode({"sub": "123"}, "secret")
```

### Node.js

```bash
npm install rivex
```

```javascript
const rivex = require('rivex');

const hash = rivex.hashPassword('my-password');
console.log(rivex.verifyPassword('my-password', hash)); // true

const token = rivex.jwtEncode('{"sub":"123"}', 'secret', 3600);
```

### Go

```bash
go get github.com/rivex-dev/rivex-go
```

```go
import "github.com/rivex-dev/rivex-go"

hash := rivex.HashPassword("my-password")
println(rivex.VerifyPassword("my-password", hash)) // true

server := rivex.NewServer()
server.AddRoute("GET", "/hello", rivex.JSON(200, `{"msg":"hi"}`))
server.Run(":8080")
```

### Ruby

```bash
gem install rivex
```

```ruby
require 'rivex'

hash = Rivex.hash_password('my-password')
puts Rivex.verify_password('my-password', hash) # true

token = Rivex.jwt_encode('{"sub":"123"}', 'secret', 3600)
```

### C

```c
#include "rivex.h"

const char *hash = rivex_hash_password("my-password", "bcrypt");
printf("Verify: %d\n", rivex_verify_password("my-password", hash));
rivex_string_free((char*)hash);
```

Build:
```bash
gcc -o app app.c -lrivex_ffi -lpthread -ldl -lm
```

## Available Functions

All languages expose these capabilities:

| Category | Functions |
|----------|-----------|
| HTTP Server | `server_new`, `add_route`, `run`, `stop` |
| Password | `hash_password`, `verify_password` (bcrypt/argon2) |
| JWT | `jwt_encode`, `jwt_decode` (HS256/HS384/HS512) |
| Validation | `validate_email`, `validate_url`, `validate_ip`, `validate_uuid`, `validate_phone` |
| Crypto | `sha256`, `sha512`, `hmac_sha256`, `hmac_sha512`, `md5_hex`, `aes_gcm_encrypt/decrypt`, `ed25519_sign/verify` |
| Encoding | `b64_encode/decode`, `hex_encode/decode`, `url_encode/decode` |
| Cache | LRU+TTL concurrent cache (`set/get/delete/clear/len`) |
| Text | `slugify`, `escape_html`, `truncate`, `levenshtein`, `pluralize` |
| UUID | `generate_uuid` (v4/v7), ULID, NanoID |
| Date/Time | `now_iso`, `parse_iso8601`, `format_iso8601`, `parse_http_date` |
| WebSocket | `ws_encode_text/binary/close`, `ws_decode_frame` |
| SSE | `format_sse_event` |
| Cookies | `parse_cookies`, `build_set_cookie` |
| Content-Negotiation | `parse_accept`, `best_match` |
| Serialization | JSON, MessagePack, YAML, TOML, CSV, XML |
| Compression | gzip, brotli, zstd, lz4 |
| Rate Limiting | Token bucket rate limiter, sliding window |
| Platform Metrics | Lock-free per-protocol counters (HTTP/WS/WebRTC/gRPC), EWMA p50/p95/p99 latency quantiles, adapter health registry |
| Regex | `re_match`, `re_find_all`, `re_replace`, `re_split` |

## Directory Structure

```
core.rivex.vexarr.com/
├── crates/
│   ├── rivex-http/        # Foundation HTTP primitives
│   ├── rivex-routing/     # Route matching (matchit trie)
│   ├── rivex-middleware/  # Middleware pipeline
│   ├── rivex-server/      # Tokio + Hyper async server
│   ├── rivex-ws/          # WebSocket protocol
│   ├── rivex-openapi/     # OpenAPI 3.1 schema gen
│   ├── rivex-python/      # PyO3 bindings → Python rivex_core
│   ├── rivex-napi/        # NAPI-RS bindings → Node.js addon
│   ├── rivex-ffi/         # C ABI → Go, Ruby, C, etc.
│   └── rivex-plugins/     # Optional: HTTP/3, io_uring, fiber
├── sdk/
│   ├── rust/              # rivex-sdk crate
│   ├── go/                # Go module + cgo wrappers
│   ├── node/              # npm package + JS wrappers
│   ├── ruby/              # Ruby gem + FFI wrappers
│   └── c/                 # C example + header
├── include/               # Generated C headers
├── docker/                # Multi-platform Docker build
├── cbindgen.toml          # C header generator config
├── Makefile               # Multi-target build system
└── justfile               # Alternative command runner
```
