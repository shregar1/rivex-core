# Changelog

All notable changes to this project will be documented in this file.

This project follows [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added
- Comprehensive unit test suite across all crates (90+ tests)
- GitHub Actions CI pipeline with formatting, linting, testing, and wheel builds
- CONTRIBUTING.md with development workflow documentation
- CHANGELOG.md for tracking releases

### Fixed
- `rivex-server/handler.rs`: Use `headers.append()` instead of `insert()` for multi-value HTTP headers (e.g. Set-Cookie)
- `rivex-server/handler.rs`: Handle TRACE/CONNECT methods instead of silently mapping unknown methods to GET
- `rivex-server/listener.rs`: Transient TCP accept errors no longer kill the server
- `rivex-routing/tree.rs`: Failed route insertions no longer leave orphaned handler entries
- `rivex-http/response.rs`: `error()` method now escapes special characters in JSON detail strings
- `rivex-middleware/cors.rs`: Reflect single request origin per CORS spec instead of joining multiple origins with commas
- `rivex-middleware/cors.rs`: Add `Vary: Origin` header when not using wildcard origins
- `rivex-middleware/cors.rs`: Extract origin header before request is moved into the middleware chain
- `rivex-python/lib.rs`: Channel-based single worker thread replaces spawn_blocking for 2-5x performance improvement
- `rivex-python/lib.rs`: Fast-path coroutine resolution via `coro.send(None)` avoids event loop overhead
- `rivex-python/lib.rs`: Cache `is_async` flag at route registration time instead of per-request detection

## [0.1.0] - 2025-05-10

### Added
- Initial release
- `rivex-http`: HTTP request/response primitives, gzip compression, multipart parsing
- `rivex-routing`: Radix-tree router built on `matchit` with method-based dispatch
- `rivex-middleware`: Middleware pipeline with CORS, compression, logging, and rate limiting
- `rivex-openapi`: OpenAPI 3.1 schema generation with builder pattern
- `rivex-ws`: WebSocket upgrade support
- `rivex-server`: HTTP/1.1 and HTTP/2 server built on Hyper with graceful shutdown
- `rivex-python`: PyO3 bindings with dedicated Python worker thread and async handler support

[Unreleased]: https://github.com/rivex-dev/core.rivex.vexarr.com/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/rivex-dev/core.rivex.vexarr.com/releases/tag/v0.1.0
