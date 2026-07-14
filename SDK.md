# Rivex Multi-Language SDK

Rivex exposes its high-performance Rust runtime to **6 languages** through a
shared core + language-specific binding layers. All languages share the same
underlying engine — every function call is backed by Rust.

## Supported Languages

| Language | Package | Binding Mechanism | Status |
|----------|---------|-------------------|--------|
| **Rust** | `rivex-sdk` | Native re-export crate | Native |
| **Python** | `rivex` (PyPI) | PyO3 (`rivex_core` extension bundled inside the wheel) | Production |
| **Node.js** | `rivex` (npm) | NAPI-RS `.node` addon | Production |
| **Go** | `github.com/rivex-dev/rivex-go` | CGo over `librivex_ffi` | Stable |
| **Ruby** | `rivex` (gem) | FFI over `librivex_ffi` | Stable |
| **C / C++** | `rivex_ffi.h` + `librivex_ffi` | Direct C ABI calls | Stable |

## Build

```bash
# Build everything for the native target
make build-all

# Or using just
just build-all

# Generate the C header
make headers
# or: cbindgen --config cbindgen.toml --crate rivex-ffi --output crates/rivex-ffi/include/rivex_ffi.h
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

### C / C++

```c
#include "rivex_ffi.h"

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
| HTTP Server | `server_new`, `add_route`, `add_const_route`, `get_const_routes`, `run`, `stop` |
| Password | `hash_password`, `verify_password` (bcrypt/argon2) |
| JWT | `jwt_encode`, `jwt_decode` (HS256/HS384/HS512) |
| Validation | `validate_email`, `validate_url`, `validate_ip`, `validate_uuid`, `validate_phone`, `validate_iban`, `format_iban`, `luhn_check`, `sanitize_html`, `sanitize_html_custom`, `strip_html_tags`, `card_type` |
| Crypto | `sha256`, `sha512`, `sha256_bytes`, `sha512_bytes`, `hmac_sha256`, `hmac_sha512`, `hmac_sha256_bytes`, `hmac_sha512_bytes`, `hmac_sha256_verify`, `hmac_sha512_verify`, `md5_hex`, `aes_gcm_encrypt/decrypt`, `pbkdf2_derive/verify`, `random_bytes/token/hex`, `ed25519_keygen/sign/verify` |
| Encoding | `b64_encode/decode`, `b64url_encode/decode`, `hex_encode/decode`, `url_encode/decode` |
| Cache | `RustCache` (LRU+TTL concurrent cache: `set/get/delete/clear/len/contains/keys/evict_expired`) |
| Data structures | `BloomFilter`, `HyperLogLog`, `PriorityQueue`, `SortedSet`, `RingBuffer`, `SharedState` |
| Text | `slugify`, `normalize_unicode`, `escape_html`, `unescape_html`, `truncate`, `strip_html`, `camel_to_snake`, `snake_to_camel`, `markdown_to_html`, `render_template`, `render_template_dict`, `text_diff`, `text_diff_ops`, `levenshtein_distance`, `similarity_score`, `fuzzy_match`, `tokenize_words`, `tokenize_sentences` |
| UUID | `uuid_v4`, `uuid_v7`, `uuid_v4_bulk`, `uuid_v7_bulk` |
| ULID | `gen_ulid`, `ulid_bulk`, `ulid_timestamp` |
| Snowflake | `snowflake_id`, `snowflake_id_bulk`, `snowflake_timestamp`, `snowflake_machine_id` |
| NanoID | `nano_id`, `nano_id_bulk` |
| Date/Time | `now_iso`, `now_timestamp`, `parse_iso8601`, `format_iso8601`, `iso_to_timestamp`, `timestamp_to_iso`, `parse_http_date`, `format_http_date`, `cron_next`, `cron_validate`, `cron_describe`, `convert_timezone`, `list_timezones`, `now_in_timezone` |
| WebSocket | `ws_encode_text/binary/close/ping/pong`, `ws_decode_frame`, `ws_codec_encode/decode` |
| SSE | `format_sse_event` |
| Cookies | `parse_cookies`, `build_set_cookie` |
| Content-Negotiation | `parse_accept`, `best_match`, `negotiate_content_type`, `negotiate_language`, `parse_accept_language` |
| Serialization | JSON (`json_parse`, `json_stringify`, `json_stringify_pretty`), MessagePack (`msgpack_encode`, `msgpack_decode`), YAML (`yaml_parse`, `yaml_dump`), TOML (`toml_parse`, `toml_dump`), CSV (`csv_parse`, `csv_parse_records`, `csv_dump`), XML (`xml_to_json`, `json_to_xml`) |
| Compression | gzip (`gzip_compress`, `gzip_compress_level`, `gzip_decompress`, `gzip_decompress_raw`), Brotli (`brotli_compress`, `brotli_decompress`), Zstd (`zstd_compress`, `zstd_decompress`), LZ4 (`lz4_compress`, `lz4_decompress`) |
| Rate Limiting | `RateLimiter` (token bucket: `check`, `check_n`, `remaining`, `retry_after`, `reset`, `clear`), sliding-window `RateLimitState` |
| Platform Metrics | `PyPlatformMetrics` static API + `PyCounter`, `PyGauge`, `PyHistogram`, `PyMetricsRegistry`. Lock-free per-protocol counters (HTTP/WS/WebRTC/gRPC), EWMA p50/p95/p99 latency quantiles, adapter health registry. |
| Regex | `RustRegex` class (compile-once: `is_match`, `find`, `find_all`, `replace`, `replace_all`, `split`, `captures`); module-level `re_match`, `re_find_all`, `re_replace`, `re_split` |
| IP / CIDR | `ip_in_cidr`, `ip_in_cidrs`, `parse_cidr`, `is_private_ip` |
| ETag | `etag_crc32`, `etag_xxhash`, `etag_weak`, `etag_match`, `etag_matches` |
| Webhooks | `webhook_sign`, `webhook_verify_simple`, `webhook_verify`, `body_sha256`, `body_sha256_verify` |
| File / IO | `image_resize`, `image_thumbnail`, `image_dimensions`, `zip_create`, `zip_extract`, `zip_list`, `checksum_md5`, `checksum_sha256`, `checksum_crc32` |
| Protocol | `parse_raw_headers`, `parse_content_type`, `parse_url`, `build_url`, `resolve_url`, `sniff_mime_type`, `mime_from_extension`, `extension_from_mime` |
| GraphQL | `parse_graphql` (returns JSON string), `validate_graphql` |
| Routing helpers | `match_path`, `extract_type_constraints`, `validate_path_params` |
| Multipart | `parse_multipart`, `parse_multipart_raw` |
| Auth | `session_sign`, `session_verify`, `csrf_generate_token`, `hmac_compare`, `parse_bearer_token`, `parse_basic_auth`, `extract_client_ip` |
| Generators | `gen` module — `gen_list_json`, `gen_wrapped_list_json`, `gen_object_json`, `gen_array_json`, `gen_dict_py`, `gen_set_py`, `gen_frozenset_py`, `gen_tuple_py`, `gen_pylist`, `gen_csv`, `gen_ndjson`, `gen_matrix_json`, `gen_pairs_json`, `gen_namedtuple_py`, `gen_counter_py`, `gen_bytes_raw`, `gen_merge_json`, `gen_par_json` + `GenField`/`CompiledGen` builders |

## Directory Structure

```
core.rivex.vexarr.com/
├── crates/
│   ├── rivex-http/        # Foundation HTTP primitives
│   ├── rivex-routing/     # Route matching (matchit trie + const-route cache)
│   ├── rivex-middleware/  # Middleware pipeline
│   ├── rivex-server/      # Tokio+Hyper async server + std::thread sync server
│   ├── rivex-ws/          # WebSocket protocol
│   ├── rivex-openapi/     # OpenAPI 3.1 schema gen
│   ├── rivex-asyncapi/    # AsyncAPI 2.6.0 spec gen for event-driven surfaces
│   ├── rivex-python/      # PyO3 bindings → Python `rivex_core` (bundled in the `rivex` wheel)
│   ├── rivex-napi/        # NAPI-RS bindings → Node.js addon
│   ├── rivex-ffi/         # C ABI → Go, Ruby, C, etc. (header at `crates/rivex-ffi/include/rivex_ffi.h`)
│   ├── rivex-plugins/     # Optional: HTTP/3, io_uring, fiber (Cargo feature-gated)
│   └── rivex-smoke-test/  # End-to-end binary harness for CI
├── sdk/
│   └── rust/              # `rivex-sdk` re-export crate
├── docker/                # Multi-platform Docker build
├── cbindgen.toml          # C header generator config
├── Makefile               # Multi-target build system
└── justfile               # Alternative command runner
```
