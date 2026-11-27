# Changelog

All notable changes to this project will be documented in this file.

This project follows [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added
- Comprehensive unit test suite across all crates (90+ tests)
- GitHub Actions CI pipeline with formatting, linting, testing, and wheel builds
- CONTRIBUTING.md with development workflow documentation
- CHANGELOG.md for tracking releases
- Python type stubs for ~95 previously undocumented symbols: `RustCache`, `BloomFilter`, `HyperLogLog`, `PriorityQueue`, `SortedSet`, `RingBuffer`, `RateLimiter`, `RustRegex`, plus the full UUID v4/v7, ULID, Snowflake, NanoID, extended compression (Brotli, Zstd, LZ4, gzip-with-level), `ip_in_cidr`/`ip_in_cidrs`, `parse_cidr`, `is_private_ip`, ETag generators, `webhook_sign`/`webhook_verify_simple`, content negotiation, JSON / MessagePack / YAML / TOML / CSV / XML serde, text template / diff / Levenshtein / tokenizer, card-type / `sanitize_html_custom`, JWT algorithm-selectable, cron / timezone, image / zip / checksums, URL / MIME / GraphQL parsers, raw-header parsing, and `RivexServer`/`RivexSyncServer.add_const_route` + `get_const_routes`.
- **Path composition primitive** — new `path` module exposes `PathBuilder` (accumulator) and `join_paths(*parts)` (one-shot) as `rivex_core.PathBuilder` and `rivex_core.join_paths` in Python. Same normalistion rules across every SDK (Python, Go, TS, Ruby): drop empty / slash-only segments, strip leading/trailing slashes, join with `/`, root returns `"/"`. Used by \`rivex-python\` to compose `Controller` `path` across the MRO; usable directly by any language binding that needs hierarchical route prefixes. 11 Rust unit tests cover empty / single / multi / trailing-slash / path-parameter / diamond / idempotence edge cases.
- **Const-route pre-built response optimization** — the async server (hyper) now pre-builds a complete `hyper::Response` for every const route at startup (`build_const_hyper_responses` in `rivex-server/src/lib.rs`). Per-request cost for const routes (e.g. `/plaintext`, `/json`) dropped from ~8 operations (header iteration, `HeaderName::from_bytes`, `HeaderValue::from_bytes`, `StatusCode::from_u16`, DATE header formatting, body clone, Response construction) to a single `HashMap::get()` + `Response::clone()` (Arc refcount bumps). Benchmark impact: `/plaintext` went from 41,733 → 233,333 RPS on Azure D4s_v5 (5.6× improvement), now beating Robyn (162,645 RPS) by 43% at c=256. `ResponseBody` and `ConstBody` gained `Clone` impls to support this.

### Fixed
- `rivex-server/handler.rs`: Use `headers.append()` instead of `insert()` for multi-value HTTP headers (e.g. Set-Cookie)
- `rivex-server/handler.rs`: Handle TRACE/CONNECT methods instead of silently mapping unknown methods to GET
- `rivex-server/listener.rs`: Transient TCP accept errors no longer kill the server
- `rivex-extras/routing/tree.rs`: Failed route insertions no longer leave orphaned handler entries
- `rivex-http/response.rs`: `error()` method now escapes special characters in JSON detail strings
- `rivex-middleware/cors.rs`: Reflect single request origin per CORS spec instead of joining multiple origins with commas
- `rivex-middleware/cors.rs`: Add `Vary: Origin` header when not using wildcard origins
- `rivex-middleware/cors.rs`: Extract origin header before request is moved into the middleware chain
- `rivex-python/lib.rs`: Channel-based single worker thread replaces spawn_blocking for 2-5x performance improvement
- `rivex-python/lib.rs`: Fast-path coroutine resolution via `coro.send(None)` avoids event loop overhead
- `rivex-python/lib.rs`: Cache `is_async` flag at route registration time instead of per-request detection
- `rivex-python/{compress,serde_ext,file_io,protocol,crypto,ws_features}.rs`: 18 functions returning `Vec<u8>` were exposed to Python as `list[int]` instead of `bytes`, breaking every roundtrip (compression, msgpack, image, zip, crypto). All now wrap their `Vec<u8>` output with `PyBytes::new_bound` before returning. Affected: `gzip_compress_level`, `gzip_decompress_raw`, `brotli_compress`, `brotli_decompress`, `zstd_compress`, `zstd_decompress`, `lz4_compress`, `lz4_decompress`, `msgpack_encode`, `image_resize`, `image_thumbnail`, `zip_create`, `zip_extract`, `ws_encode_ping`, `ws_encode_pong`, `ws_codec_encode`, `sha256_bytes`, `sha512_bytes`, `hmac_sha256_bytes`, `hmac_sha512_bytes`, `aes_gcm_encrypt`, `aes_gcm_decrypt`, `pbkdf2_derive`, `random_bytes`, `ed25519_sign`, `ed25519_keygen`.
- `rivex-python/protocol.rs`: `ws_encode_ping` / `ws_encode_pong` `data` argument is now optional with default empty payload (`Optional<Vec<u8>>`).
- `rivex-python/data_structures.rs`: `SortedSet::range_by_score` now sorts its output by score ascending (previously iterated the internal `BTreeMap` in member-key order, contradicting the name).
- `rivex-python/`: Installed wheel previously shipped a stub (`rivex_core/__init__.pyi`) with an unclosed-paren syntax error — caused type checkers to fail outright. Source stub fixed; wheel rebuilt via `maturin build --release`.
- \`rivex-core/Makefile\`: `build-python` target was running `maturin` from `crates/rivex-python/` where the include path `rivex_core.pyi` (root-relative) couldn't be found, so wheels shipped without the stub. Now runs from project root, matching the relative path in `pyproject.toml`.
- \`rivex-python/stubs/rivex_core/__init__.pyi\`: in-tree mypy stub was 119 symbols vs. the wheel's 270 — missing everything listed under "Added" above. Synced to match the canonical wheel stub.

## [0.1.0] - 2025-05-10

### Added
- Initial release
- `rivex-http`: HTTP request/response primitives, gzip compression, multipart parsing
- `rivex-routing` (later folded into `rivex-extras`): Radix-tree router built on `matchit` with method-based dispatch
- `rivex-middleware`: Middleware pipeline with CORS, compression, logging, and rate limiting
- `rivex-openapi` (later folded into `rivex-extras`): OpenAPI 3.1 schema generation with builder pattern
- `rivex-ws`: WebSocket upgrade support
- `rivex-server`: HTTP/1.1 and HTTP/2 server built on Hyper with graceful shutdown
- `rivex-python`: PyO3 bindings with dedicated Python worker thread and async handler support

[Unreleased]: https://github.com/shregar1/rivex-core/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/shregar1/rivex-core/releases/tag/v0.1.0
