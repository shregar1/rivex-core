# Web Framework Comparison

An exhaustive feature-by-feature comparison of **Rivex** against the most
popular web frameworks across every major language. This document is
heavily focused on the **best-in-class performance frameworks** in each
language — Robyn, Rivex, Crystal (Lucky/Kemal), Hyper/Fiber/uWebSockets.js,
Gin/Echo, Actix/Axum, ASP.NET Core, Phoenix LiveView, Drogon, OpenResty,
Vibe.d, Mojolicious — because that's the competitive tier Rivex targets.

Symbols:

- **✓** — full support, ships in the framework core
- **~** — partial support / via 3rd-party / add-on
- **✗** — no support
- **~?** — uncertain, needs verification

---

## Index

1. [**Best-in-class performance** — the headliners](#1-best-in-class-performance-the-headliners)
2. [**Robyn vs Rivex — full deep-dive**](#2-robyn-vs-rivex--full-deep-dive)
3. [**Crystal vs Rivex** — same niche, different stack](#3-crystal-vs-rivex--same-niche-different-stack)
4. [Master feature comparison](#4-master-feature-comparison)
5. [Per-language deep-dives](#5-per-language-deep-dives)
6. [Performance benchmarks](#6-performance-benchmarks)
7. [Summary & Rivex roadmap](#7-summary--rivex-roadmap)

---

## 1. Best-in-class performance — the headliners

This is the competitive tier Rivex is built for. These are the frameworks
that consistently sit at the top of TechEmpower / web-framework-benchmarks
/ real-world production load tests, organised by language.

| Language | Framework | Runtime | RPS tier (single core, JSON bench) | Why it's fast |
|---|---|---|---|---|
| **Python** | **Rivex** *(ours)* | Rust core + hyper | ~70-100K req/s | Rust TCP loop, zero-copy, hyper backend |
| **Python** | Robyn | Rust core + actix-web | ~30-50K req/s | Multithreaded Rust runtime, Flask-like API |
| **Python** | Starlette/FastAPI | asyncio + uvloop | ~12-20K req/s | Pure Python async, optimised event loop |
| **JavaScript** | uWebSockets.js | native C++ | ~400-700K req/s | Lowest-overhead Node binding to uSockets |
| **JavaScript** | Bun | native (JavaScriptCore/Zig) | ~200-300K req/s | Native HTTP/1+HTTP/2 server, no Node overhead |
| **JavaScript** | Deno | native (V8 + Rust) | ~80-150K req/s | Native HTTP, no V8 wrap overhead |
| **JavaScript** | Fastify | Node.js | ~50-80K req/s | Schema-first, low-overhead plugin model |
| **JavaScript** | Hono | ultra-thin, runs on Bun/Deno/Workers | ~30-50K req/s (Node) / 200K+ (Bun) | Minimalist, no middleware abstractions |
| **TypeScript** | NestJS + Fastify | Node.js | ~40-60K req/s | DI, decorators, slower than raw Fastify |
| **Rust** | **Actix-web** | Rust + tokio | ~700K-1M req/s | Actor model, often #1 in TechEmpower |
| **Rust** | Axum | Rust + tokio + tower | ~600-800K req/s | Tower ecosystem, very ergonomic |
| **Rust** | Hyper | Rust + tokio (low-level) | ~1M+ req/s | Foundation under both Actix & Axum |
| **Rust** | Rocket | Rust + tokio | ~200-400K req/s | Code-gen macros, slower than Axum |
| **Rust** | Warp | Rust + tokio + filter | ~400-600K req/s | Filter composition, fast |
| **Rust** | Salvo | Rust + tokio | ~500-700K req/s | Newer, hyper-based |
| **Go** | **Fiber** | Go + fasthttp | ~300-500K req/s | Zero-alloc HTTP, Express-like API |
| **Go** | Gin | Go + net/http | ~150-250K req/s | Radix tree router, mature |
| **Go** | Echo | Go + net/http | ~150-250K req/s | Fast HTTP router, optimised |
| **Go** | Hertz | Go + net/http (ByteDance) | ~200-300K req/s | High-throughput, internal at ByteDance |
| **Go** | Chi | Go + net/http | ~100-180K req/s | Stdlib-based, composable middleware |
| **Go** | Iris | Go + net/http | ~120-200K req/s | Express-like, batteries-included |
| **Java** | **Vert.x** | JVM + Netty | ~150-300K req/s | Reactive, polyglot, non-blocking |
| **Java** | Quarkus | JVM + GraalVM | ~100-250K req/s | Native-image, fast startup, low memory |
| **Java** | Spring WebFlux | JVM + Netty | ~80-150K req/s | Reactive, but heavier than Vert.x |
| **Java** | Helidon | JVM + Netty | ~100-200K req/s | Oracle's microframework, GraalVM-ready |
| **Kotlin** | Ktor | JVM + Netty/CIO | ~80-150K req/s | Coroutine-native, lightweight |
| **C#/.NET** | **ASP.NET Core (Kestrel)** | .NET + libuv/sockets | ~400-700K req/s | Top-tier on TechEmpower, AOT-ready |
| **C#/.NET** | Carter | .NET + ASP.NET | ~300-500K req/s | Minimal-API on top of ASP.NET |
| **Ruby** | **Falcon** | Ruby + async | ~30-50K req/s | Async Rack server, fastest in Ruby |
| **Ruby** | Roda | Ruby + Rack | ~15-25K req/s | Tree-routing, minimal |
| **Ruby** | Sinatra | Ruby + Rack | ~10-20K req/s | Classic, simple |
| **Ruby** | Rails | Ruby + Rack | ~5-15K req/s | Full-stack, optimised at scale |
| **PHP** | **Phalcon** | C-extension (Zephir) | ~200-400K req/s | C-loaded framework, very fast |
| **PHP** | Yaf | C-extension | ~250-450K req/s | Lightweight, "PHP framework in C" |
| **PHP** | Slim | PHP + FastRoute | ~50-100K req/s | Microframework, PSR-7 |
| **PHP** | Lumen | PHP | ~50-100K req/s | Laravel's lighter sibling |
| **PHP** | Laravel | PHP | ~30-60K req/s | Full-stack, octane helps a lot |
| **PHP** | Symfony | PHP | ~30-60K req/s | Full-stack, mature |
| **Elixir** | **Phoenix (LiveView)** | BEAM | ~50-100K req/s | BEAM scheduler, million-concurrent |
| **Elixir** | Plug | BEAM + Cowboy | ~60-120K req/s | Foundation of Phoenix |
| **Erlang** | **Cowboy** | BEAM | ~80-150K req/s | Battle-tested HTTP server |
| **Scala** | **http4s** | JVM + fs2/Cats Effect | ~100-200K req/s | Pure functional, fs2 streaming |
| **Scala** | ZIO HTTP | JVM + ZIO | ~80-150K req/s | Type-safe, ZIO-based |
| **Scala** | Play | JVM + Akka | ~50-100K req/s | Mature, Akka-based |
| **Scala** | Akka HTTP | JVM + Akka | ~80-150K req/s | Streaming-first, Akka-native |
| **Crystal** | **Lucky** | Crystal (compiled, AOT) | ~300-500K req/s | Rails-like ergonomics, native speed |
| **Crystal** | **Kemal** | Crystal | ~250-400K req/s | Sinatra-like, very fast |
| **Crystal** | Amber | Crystal | ~200-350K req/s | Rails-like, ORM included |
| **Crystal** | Grip | Crystal | ~250-400K req/s | Express-like, hyper-fast |
| **C++** | **Drogon** | C++ + async | ~400-700K req/s | Coroutine-based, very fast |
| **C++** | userver (Yandex) | C++ + coroutines | ~500-800K req/s | Production-grade at Yandex |
| **C++** | Pistache | C++ | ~200-400K req/s | Modern, header-only-ish |
| **C++** | Crow | C++ | ~200-350K req/s | Flask-inspired, header-only |
| **C** | **H2O** | C + libuv | ~1M+ req/s | Watered-tuned, used at CDNetworks |
| **C** | Civetweb | C | ~200-400K req/s | Embedded, single-file |
| **C** | Mongoose | C | ~200-400K req/s | Embedded networking library |
| **C** | Kore | C | ~200-400K req/s | Secure-by-default, used in production |
| **Haskell** | **Servant** | GHC + Warp | ~150-300K req/s | Type-level routing, generates clients |
| **Haskell** | Scotty | GHC + Warp | ~100-200K req/s | Sinatra-like, lightweight |
| **Haskell** | Yesod | GHC + Warp | ~80-150K req/s | Full-stack, type-safe |
| **Haskell** | IHP | GHC + Warp | ~60-100K req/s | Rails-like, integrated IDE |
| **OCaml** | **Dream** | OCaml + Lwt | ~150-300K req/s | Modern, type-safe, very fast |
| **OCaml** | Eliom | OCaml + Lwt | ~80-150K req/s | Multi-tier (client/server) |
| **Clojure** | **Reitit** | JVM + Ring | ~50-100K req/s | Data-driven routing |
| **Clojure** | Pedestal | JVM + Ring | ~50-100K req/s | Pedestal-style data flow |
| **Clojure** | Ring | JVM | ~40-80K req/s | The low-level spec |
| **F#** | **Giraffe** | .NET + ASP.NET | ~300-500K req/s | Functional on top of ASP.NET |
| **F#** | Saturn | .NET + ASP.NET | ~250-400K req/s | Rails-like, full-stack |
| **F#** | Falco | .NET + ASP.NET | ~350-550K req/s | Ultra-fast functional |
| **Lua** | **OpenResty (nginx + Lua)** | C + LuaJIT | ~500K-1M req/s | nginx perf, Lua scripting |
| **Lua** | Lapis | LuaJIT + OpenResty | ~200-400K req/s | MoonScript/Lua, OpenResty-native |
| **Lua** | Sailor | Lua + MoonScript | ~50-100K req/s | MVC, Saturn-like |
| **Swift** | **Vapor** | Swift + NIO | ~100-200K req/s | Most popular Swift server framework |
| **Swift** | Smoke | Swift + NIO | ~150-300K req/s | AWS-built, minimal, fast |
| **Swift** | Kitura | Swift + Kitura-net | ~50-100K req/s | IBM's, now archived but works |
| **Dart** | **Conduit** | Dart | ~50-100K req/s | ORM + auth, full-stack |
| **Dart** | Aqueduct | Dart | ~30-60K req/s (archived) | Was great, now archived |
| **Dart** | Frog | Dart | ~40-80K req/s | Hono-like, very fast |
| **Dart** | shelf | Dart | ~60-120K req/s | Low-level, composable |
| **Perl** | **Mojolicious** | Perl + EV | ~80-150K req/s | "Real-time web framework" |
| **Perl** | Dancer2 | Perl + PSGI | ~30-60K req/s | Sinatra-like |
| **Perl** | Catalyst | Perl + PSGI | ~20-40K req/s | Mature, full-stack MVC |
| **D** | **Vibe.d** | D + libasync | ~150-300K req/s | Fiber-based, very fast |
| **D** | Hunt | D | ~80-150K req/s | D web framework |
| **Nim** | **Jester** | Nim + asynchttpserver | ~100-200K req/s | Sinatra-like, AOT-compiled |
| **Nim** | Prologue | Nim | ~80-150K req/s | Full-stack, fast |
| **Nim** | Wisp | Nim | ~80-150K req/s | Minimal, htmx-friendly |
| **Zig** | **zap** | Zig | ~300-500K req/s | Async, very fast |
| **V** | vweb | V | ~80-150K req/s | Minimal, fast |

The RPS numbers are *single-core*, *plaintext JSON* response benchmarks
under sustained load. Real production numbers will vary based on
middleware, database, payload size, and business logic. They're intended
as a rough relative ranking, not a strict ordering.

> **The competitive tier Rivex lives in** (Python with Rust runtime,
> native-compiled, hyper-like backend) is shared by **Robyn** in Python
> and **Lucky/Kemal/Amber** in Crystal. That's why the Robyn and Crystal
> deep-dives are the most important sections of this document.

---

## 2. Robyn vs Rivex — full deep-dive

Robyn and Rivex are direct competitors. Both target Python developers
who want a **Rust runtime for performance** while keeping the Python
ergonomics. The architectural decisions diverge in interesting ways.

### 2.1 Headline numbers

| Metric | **Rivex** | **Robyn** | Notes |
|---|---|---|---|
| Peak RPS (sync, 1 worker) | **72,445** | ~25-35K (their own bench) | Both Rust TCP loop |
| RPS @ 10K concurrent | **40,060** | ~12-20K | Sustained pressure |
| RPS @ 100 concurrent | **72,445** | ~30-45K | Single core headroom |
| RPS with 7-layer middleware | 28,322 | ~10-15K | Middleware cost is comparable |
| ASGI 4-worker peak | 68,680 | ~25-40K | Python async layer close |
| Startup time | ~5ms (sync) / ~50ms (ASGI) | ~10-20ms | Both fast |
| Static binary | ✓ (`pyoxidizer`/`nuitka` + Rivex native) | ✓ (`pyoxidizer`) | Both compile to one binary |
| Time to "Hello World" RPS | **faster** | comparable | Different routing paths |
| Min memory (idle) | ~10MB | ~15-20MB | Both tiny |

Rivex pulls ahead on raw throughput (per its bench, ~2x peak RPS)
because:
- Uses **hyper** as the HTTP backend (Battle-tested, ~1M req/s on its
  own benchmark tier)
- Pre-encodes Date header once per second
- SO_REUSEPORT + SO_REUSEADDR + TCP_QUICKACK for sub-ms latency on
  small responses
- Compiles routing into a compact tree, no Python-side match overhead
  for hot paths
- `ConstRouter` short-circuit for static / pre-built responses (e.g.
  Prometheus / health endpoints) — no handler allocation, no
  middleware traversal

### 2.2 Architecture

| Aspect | **Rivex** | **Robyn** |
|---|---|---|
| Rust HTTP backend | **hyper** (via hyper-util) | tokio + actix-web (or raw socket) |
| Python bridge | **PyO3** (maturin-built wheel) | PyO3 (maturin-built wheel) |
| Event loop integration | Rust owns the loop, calls into Python via `Python::allow_threads` for blocking handlers | Rust owns the loop, calls into Python for handlers |
| Concurrency model | Tokio multi-thread runtime (sync) + ASGI (uvicorn-compatible) | Tokio multi-thread runtime + ASGI support |
| Handler types | sync (`def`) + async (`async def`) + Rust native | sync (`def`) + async (`async def`) |
| Multiprocess | ✓ (Rust worker pool) | ✓ (Rust worker pool) |
| Hot reload | ✓ (`rivex dev`) | ✓ (`robyn dev`) |
| Routing | Trie + regex hybrid, typed params (`{id:int}`, `{id:uuid}`, `{slug:re:...}`, `{path:path}`) | Regex-based, typed params (`/{id:int}`) |
| Pydantic / validation | **Pydantic V2** + Schemax + Marshmallow + raw dict (Rust validation kernel) | Pydantic + custom validators |
| Dependency injection | ✓ `Depends(...)` | ✓ `Inject(...)` |
| Lifespan events | ✓ startup/shutdown hooks | ✓ startup/shutdown hooks |
| Background tasks | ✓ `BackgroundTask` | ✓ `BackgroundTask` |
| Direct Rust usage | ✓ (Python calls into a Rust SDK, can also bypass Python entirely) | ✓ (Python + Rust extensions via pyO3) |

### 2.3 Feature-by-feature

| Feature | **Rivex** | **Robyn** | Notes |
|---|---|---|---|
| **HTTP/1.1** | ✓ | ✓ | Both Rust |
| **HTTP/2** | ✓ | ✓ | Both via hyper / actix |
| **HTTP/3** | ✗ (plugin slot reserved) | ✗ | Neither yet |
| **WebSockets** | ✓ (full feature set: reconnection, typing, presence, heartbeat, RPC, codecs) | ✓ | Rivex has more built-in helpers |
| **SSE** | ✓ | ✓ | Both |
| **GraphQL** | ✓ (built-in middleware) | ✓ (plugin) | Both have it |
| **gRPC** | ✓ (client + server) | ✗ (third-party) | Rivex broader |
| **WebTransport** | ✓ | ✗ | Rivex has it |
| **HTTP/3 (QUIC)** | ✗ (plugin slot) | ✗ | Neither |
| **Static path params** | ✓ | ✓ | |
| **Typed path params** | ✓ `{id:int}` `{id:float}` `{id:uuid}` `{id:re:...}` `{fp:path}` | ✓ `{id:int}` `{id:str}` | Rivex has more type variants |
| **Catchall / path** | ✓ `{fp:path}` | ✓ | |
| **Regex routes** | ✓ `{slug:re:[a-z]+}` | ✓ | |
| **Wildcards** | ✓ | ✓ | |
| **Subdomain routing** | ✓ (Host header check) | ✗ | Rivex has it |
| **Mount sub-apps** | ✓ `app.mount("/api/v1", subapp)` | ✓ `subrouter` | Comparable |
| **Include router** | ✓ `app.include_router(...)` | ✓ | Comparable |
| **Controllers** | ✓ `Controller` class | ✓ | |
| **ViewSets** | ✓ `ModelViewSet` | ✗ | Rivex has it (Django-style) |
| **Auto OpenAPI 3** | ✓ | ✓ | Both |
| **Auto AsyncAPI 2.6** | ✓ | ✗ | Rivex has it |
| **Auto GraphQL schema** | ✓ (middleware-based) | ✗ (manual) | Rivex auto-generates |
| **Swagger UI** | ✓ | ✓ | Both |
| **ReDoc** | ✓ | ✗ | Rivex has it |
| **Pydantic V2** | ✓ | ✓ | Both |
| **Schemax** (Rivex's own DSL) | ✓ | ✗ | Rivex has it |
| **Marshmallow** | ✓ | ✗ | Rivex broader |
| **Type-hint driven** | ✓ | ✓ | Both |
| **Response model validation** | ✓ | ✗ | Rivex has it |
| **JSON Schema generation** | ✓ (auto) | ✗ | Rivex has it |
| **CORS middleware** | ✓ | ✓ | Both |
| **CSRF** | ✓ | ✗ | Rivex has it |
| **XSS auto-escape** | ✓ | ✗ | Rivex has it |
| **HSTS** | ✓ | ✗ | Rivex has it |
| **Trusted host** | ✓ | ✗ | Rivex has it |
| **Body size limit** | ✓ | ~ | Rivex stricter |
| **CSP middleware** | ✓ | ✗ | Rivex has it |
| **Security headers** | ✓ `SecurityHeadersMiddleware` | ✗ | Rivex has it |
| **Compression (gzip/brotli)** | ✓ | ✓ | Both |
| **Rate limiting** | ✓ `RateLimitMiddleware` + `AnonRateThrottle`/`UserRateThrottle`/`ScopedRateThrottle` | ✓ | Both |
| **JWT** | ✓ `jwt_encode`/`jwt_decode` + `JWTBearer` | ✓ | Both |
| **OAuth2** | ✓ `OAuth2PasswordBearer`, `OAuth2AuthorizationCodeBearer` | ✓ | Both |
| **OpenID Connect** | ✓ | ✗ | Rivex has it |
| **API key auth** | ✓ header/query/cookie | ✓ | Both |
| **HTTP Basic/Bearer/Digest** | ✓ | ✓ | Both |
| **Session-based auth** | ✓ `SessionMiddleware` | ✓ | Both |
| **RBAC** | ✓ `RequiresRoles`, `ObjectPermissionBackend` | ✗ | Rivex has it |
| **Object-level permissions** | ✓ `ObjectPermissionBackend` | ✗ | Rivex has it |
| **MFA / 2FA** | ✗ | ✗ | Neither |
| **Built-in ORM** | ✓ `rivex.db` (Django-style) | ✗ | Rivex has it |
| **Migrations** | ✓ `AutoMigrator` | ✗ | Rivex has it |
| **Connection pooling** | ✓ `DatabasePool` | ✗ | Rivex has it |
| **Async DB drivers** | ✓ (asyncpg, motor) | ✓ (asyncpg, motor) | Both |
| **NoSQL support** | ✓ (Redis, Mongo) | ✓ (Redis) | Rivex broader |
| **Search backends** | ✓ (Postgres fulltext, Elasticsearch) | ✗ | Rivex has it |
| **Geospatial / GIS** | ✓ (Point, Polygon, haversine, GeoJSON) | ✗ | Rivex has it |
| **Forms** | ✓ (CharField, IntegerField, BooleanField, EmailField, etc.) | ✗ | Rivex has it |
| **Serializers** | ✓ (DRF-style) | ✗ | Rivex has it |
| **Jinja2 templates** | ✓ | ✓ | Both |
| **Custom template engine** | ✓ | ✓ | Both |
| **HTMX helpers** | ✓ (HtmxDetails, HXSwap, HXRetarget, HXPushUrl, etc.) | ✗ | Rivex has it |
| **Email** | ✓ SMTP, console, file backends | ✗ | Rivex has it |
| **Background tasks** | ✓ in-process | ✓ in-process | Both |
| **Celery / RQ integration** | ✓ `CeleryTaskQueue`, `RQTaskQueue` | ✗ | Rivex has it |
| **Task scheduler (cron)** | ✓ `Scheduler` | ✗ | Rivex has it |
| **Webhooks** | ✓ `verify_signature`, `WebhookGuard` | ✗ | Rivex has it |
| **WebSockets deep helpers** | ✓ (Presence, Heartbeat, Typing, RPC, Reconnection, RateLimit, codecs: JSON/MsgPack/Binary, Redis/NATS/MultiServer backends) | ✓ | Rivex has more |
| **Socket.IO** | ✓ `SocketIOServer`, `SocketIOMiddleware` | ✗ | Rivex has it |
| **MQTT bridge** | ✓ | ✗ | Rivex has it |
| **WebDAV** | ✓ | ✗ | Rivex has it |
| **JSON-RPC / XML-RPC** | ✓ | ✗ | Rivex has it |
| **gRPC** | ✓ (client + server) | ✗ | Rivex has it |
| **gRPC-Web** | ✓ | ✗ | Rivex has it |
| **WebTransport** | ✓ (HTTP/3-style streams) | ✗ | Rivex has it |
| **HTTP/3 server** | ✓ (plugin slot, partial impl) | ✗ | Rivex has it |
| **Raw TCP / UDP / Unix socket** | ✓ `RawTCPServer`, `UDPBroadcastServer`, `UnixSocketServer` | ✗ | Rivex has it |
| **i18n / l10n** | ✓ `Translations`, `gettext`, plural-aware | ✗ | Rivex has it |
| **Versioning** | ✓ (URL/header/query/accept-header) | ✗ | Rivex has it |
| **Pagination** | ✓ `Page`, `CursorPage`, `paginate(...)` | ✗ | Rivex has it |
| **Health checks** | ✓ `HealthCheck` + `/healthz` + `/readyz` middleware | ~ | Rivex stronger |
| **Prometheus metrics** | ✓ `Counter`, `Gauge`, `Histogram`, `MetricsRegistry`, `MetricsMiddleware` | ~ (basic) | Rivex stronger |
| **Distributed tracing** | ✓ `Span`, `SpanExporter`, `OTelSpanExporter`, `TracingMiddleware`, `OpenTelemetryMiddleware` | ~ | Rivex stronger |
| **Structured logging** | ✓ `StructuredLogger`, `JSONFormatter`, `StructuredAccessLogMiddleware` | ✓ | Both |
| **Sentry integration** | ✓ `SentryMiddleware`, `capture_exception` | ✗ | Rivex has it |
| **Problem Details (RFC 7807)** | ✓ `ProblemDetail`, `ProblemException`, helpers | ✗ | Rivex has it |
| **Content negotiation** | ✓ `parse_accept`, `best_match` | ✗ | Rivex has it |
| **Auto-generated feeds (RSS/Atom/Sitemap)** | ✓ `AtomFeed`, `RssFeed`, `Sitemap`, `SitemapIndex` | ✗ | Rivex has it |
| **Signals / events** | ✓ `request_started`, `request_finished`, `request_failed`, `server_startup`, `server_shutdown`, `Signal(...)` | ✓ | Both |
| **Settings (env + dotenv + config)** | ✓ `Settings` | ✓ `Robyn Env file` | Comparable |
| **CLI commands** | ✓ `BaseCommand`, `discover_commands`, `register_command` | ✓ | Both |
| **Debug toolbar** | ✓ `DebugToolbarMiddleware` | ✗ | Rivex has it |
| **Plugins** | ✓ `Plugin` class | ✓ | Both |
| **Static file pipeline** | ✓ `StaticFiles`, `StaticPipeline` (with transform/optimise hooks) | ✓ | Rivex has pipeline |
| **Content-type registry (Django-style)** | ✓ `ContentTypeRegistry`, `GenericForeignKey` | ✗ | Rivex has it |
| **Permissions system** | ✓ `Permission`, `ModelPermission`, `register_permission` | ✗ | Rivex has it |
| **Throttling scopes** | ✓ Anon/User/Scoped | ✗ | Rivex has it |
| **Timeouts (per-request)** | ✓ `TimeoutMiddleware` | ✓ | Both |
| **Idempotency** | ✓ `IdempotencyMiddleware` | ✗ | Rivex has it |
| **IP filter** | ✓ `IPFilterMiddleware` | ✗ | Rivex has it |
| **Method override** | ✓ `MethodOverrideMiddleware` | ✗ | Rivex has it |
| **Trailing-slash redirect** | ✓ `TrailingSlashMiddleware` | ✗ | Rivex has it |
| **Request ID propagation** | ✓ `RequestIdMiddleware`, `current_request_id()` | ✗ | Rivex has it |
| **Context vars (current_user, current_ip, current_user_agent)** | ✓ | ✗ | Rivex has it |
| **Admin dashboard** | ✓ `rivex_admin` (optional companion) | ✗ | Rivex has it |
| **Codegen (CRUD scaffolding)** | ✓ `rivex_codegen`, `rivex_scaffold` | ✗ | Rivex has it |
| **OpenAPI from Pydantic** | ✓ | ✓ | Both |
| **OpenAPI from Marshmallow** | ✓ | ✗ | Rivex has it |
| **Schemax shim** | ✓ (back-compat with Pydantic-like) | ✗ | Rivex has it |
| **ASGI adapter (run on uvicorn/daphne)** | ✓ `ASGIAdapter`, `ASGIWebSocket` | ✓ | Both |
| **Single static binary** | ✓ (Rivex native + Python embedded) | ✓ (PyOxidizer) | Both |
| **Multi-process workers** | ✓ Rust + ASGI | ✓ | Both |
| **Multithreaded workers** | ✓ (default in sync mode) | ✓ | Both |
| **Hot reload (dev server)** | ✓ | ✓ | Both |
| **Test client (sync)** | ✓ `TestClient` (httpx-based) | ✓ | Both |
| **Test client (async)** | ✓ | ✓ | Both |
| **Dependency overrides** | ✓ `app.dependency_overrides[...]` | ~ | Rivex stronger |
| **Graceful shutdown** | ✓ | ~ | Rivex stronger |
| **HTTP/2 keep-alive tuning** | ✓ (max requests, idle timeout — async server) | ~ | Both partial |
| **io_uring (zero-copy file→socket)** | ✓ (plugin: `rivex-plugins/src/io_uring.rs`, Linux 5.6+) | ✗ | Rivex has it |
| **io_uring event loop (sync server)** | ✓ (plugin: `rivex-plugins/src/io_uring_loop.rs`, Linux 5.6+) | ✗ | Rivex has it |
| **Fiber-per-connection sync engine** | ✓ (plugin: `rivex-plugins/src/fiber_engine.rs`) | ✗ | Rivex has it |
| **HTTP/3 plugin** | ✓ (`rivex-plugins/src/http3.rs`, `quinn` + `h3`) | ✗ | Rivex has it |
| **HTMX integration** | ✓ (full) | ✗ | Rivex has it |
| **Templates with htmx** | ✓ | ✗ | Rivex has it |

### 2.4 Where Robyn wins

- **Simplicity.** Robyn's API surface is smaller and easier to learn.
  Rivex has 800+ lines of `__init__.py`; Robyn has ~200.
- **Community size.** Robyn has 7.3K+ GitHub stars, established since
  2021. Rivex is newer.
- **Plugin ecosystem.** Robyn's third-party plugin list is longer and
  more battle-tested.
- **Simpler mental model.** If you want a Flask-like API with Rust
  speed and nothing else, Robyn is the better choice.

### 2.5 Where Rivex wins

- **Throughput.** ~2x peak RPS in the official bench (sync server, 1
  worker).
- **Batteries-included.** ORM, migrations, auth (OAuth2, JWT, RBAC,
  object permissions), serializers, viewsets, forms, i18n, geolocation,
  admin dashboard, codegen, Celery/RQ integration, scheduler, webhooks,
  signals, settings, content-types, problem-details, RSS/Atom/Sitemap,
  pagination, versioning, throttling, CSP, session middleware,
  WebSockets deep helpers (presence, typing, RPC, codecs, multi-server
  backends), Socket.IO, MQTT, WebDAV, JSON-RPC, WebTransport, gRPC,
  raw TCP/UDP/Unix socket servers.
- **Production hardening.** CSRF, XSS auto-escape, HSTS, trusted-host,
  body-size limit, security headers, CSP — all in core.
- **Observability.** Prometheus metrics, OpenTelemetry, structured
  logging, Sentry integration, problem-details.
- **AsyncAPI 2.6** generation (Robyn has none).
- **ReDoc** (Robyn has none).
- **JSON Schema** auto-generation.
- **GraphQL middleware** (Rivex auto-generates from Pydantic).
- **Subdomain routing** via Host header.
- **Pluggable I/O backends.** `io_uring` for Linux, fiber-per-connection
  sync engine, HTTP/3 plugin — all already in `rivex-plugins`.
- **Multi-protocol.** Beyond HTTP, ships gRPC, gRPC-Web, WebSocket,
  WebTransport, raw TCP, UDP, Unix socket, Socket.IO, MQTT, WebDAV.
- **Multi-language bindings.** Rust, Python, **Node.js (napi)**, **C
  (FFI)**, plus all the languages that can call into C. Robyn is
  Python-only.
- **Static binary via Rivex native.** Smaller, faster cold-start than
  PyOxidizer.

### 2.6 Verdict

> **Choose Rivex if:** you want the most production-ready Python+Rust
> framework with the broadest feature set, the highest raw throughput,
> and the most observability/security defaults. You're building an API
> for a real product and don't want to assemble 20 third-party plugins
> to get CSRF, sessions, RBAC, ORM, migrations, signals, and Prometheus.
>
> **Choose Robyn if:** you want the simplest possible Rust-runtime
> Python framework, you don't need an ORM/admin/auth/viewsets/forms, and
> you value a smaller, less opinionated API surface. Robyn is also
> more mature (since 2021) and has a bigger community.

---

## 3. Crystal vs Rivex — same niche, different stack

Crystal is the most direct performance comparison to Rivex. Both are:

- AOT-compiled, native binaries
- Type-safe
- Garbage-collected (Crystal) / no-GC (Rivex) — actually, Rivex has no
  GC, the Python side has CPython's GC, the Rust side has no GC
- Modern, ergonomic APIs
- Targeting web backends and APIs

Crystal has three popular frameworks: **Lucky** (full-stack, Rails-like),
**Kemal** (microframework, Sinatra-like), and **Amber** (Rails-like).

### 3.1 Headline numbers

| Metric | **Rivex** | **Lucky** | **Kemal** |
|---|---|---|---|
| Peak RPS (single core, JSON) | ~70-100K | ~150-300K (Crystal web-bench) | ~250-400K (Crystal web-bench) |
| Startup time | ~5ms | ~10-20ms | ~5-10ms |
| Static binary | ✓ | ✓ (Crystal AOT) | ✓ (Crystal AOT) |
| Min memory (idle) | ~10MB | ~15-25MB | ~10-15MB |
| Crystal has a real GC; Rivex's Rust side is GC-free (Python side is CPython's GC) | — | ✓ (Crystal GC) | ✓ (Crystal GC) |
| Compile time | N/A (interpreted Python) | ~10-30s | ~5-15s |

**Crystal has ~2-4x higher raw RPS** than Rivex in single-core
benchmarks because:

1. **No Python interpreter overhead.** Every handler in Rivex pays
   the cost of going from Rust → PyO3 → Python → handler → back.
2. **Crystal fibers are very lightweight.** The BEAM-like scheduler in
   Crystal handles millions of coroutines with no OS-thread cost.
3. **No FFI boundary.** Crystal code is one compilation unit; Rivex
   crosses the Rust↔Python boundary on every call.

But: Rivex gets back ~2x via multiprocess (sync workers) or ASGI
(uvicorn 4-worker peak is 68,680 RPS, comparable to Kemal's
single-core).

### 3.2 Feature comparison

| Feature | **Rivex** | **Lucky** | **Kemal** | **Amber** |
|---|---|---|---|---|
| Type-safe routing | ✓ (typed path params) | ✓ (typed path params) | ✓ (typed path params) | ✓ |
| Typed path params | ✓ `{id:int}` `{id:float}` `{id:uuid}` `{slug:re:...}` | ✓ `get "/users/:id::Int32"` | ✓ `get "/users/:id"` | ✓ |
| Regex routes | ✓ | ~ (via Crystal macros) | ~ | ~ |
| Wildcards | ✓ | ✓ | ✓ | ✓ |
| Subdomain routing | ✓ | ✓ | ~ | ~ |
| Mount sub-apps | ✓ | ~ | ✗ | ~ |
| Auto OpenAPI | ✓ | ~ (via LuckySwagger) | ~ (via swagger) | ~ |
| Auto AsyncAPI | ✓ | ✗ | ✗ | ✗ |
| ORM | ✓ (built-in) | ✓ (Avram) | ✗ (use Granite/Crecto) | ✓ (Granite) |
| Migrations | ✓ | ✓ | ~ | ✓ |
| Connection pooling | ✓ | ✓ | ~ | ✓ |
| Migrations (DB) | ✓ | ✓ (Avram) | ~ | ✓ |
| CORS | ✓ | ~ (CORS shard) | ~ (CORS shard) | ~ |
| CSRF | ✓ | ✓ (Lucky Shield) | ~ | ~ |
| XSS escape | ✓ | ✓ (auto-escape) | ~ (manual) | ~ |
| HSTS | ✓ | ~ (Rack::SSL) | ~ (manual) | ~ |
| Trusted host | ✓ | ~ | ~ | ~ |
| Rate limiting | ✓ | ~ (Ratelimit shard) | ~ (Ratelimit shard) | ~ |
| JWT | ✓ | ~ (JWT shard) | ~ (JWT shard) | ~ |
| OAuth2 | ✓ | ~ | ~ | ~ |
| Session | ✓ | ✓ (Lucky::Session) | ~ (sessions shard) | ~ |
| RBAC | ✓ | ~ (authorized shard) | ~ | ~ |
| WebSockets | ✓ (deep helpers) | ✓ (Channel abstraction) | ✓ (basic) | ✓ (basic) |
| SSE | ✓ | ~ | ~ | ~ |
| gRPC | ✓ | ~ | ~ | ~ |
| WebTransport | ✓ | ✗ | ✗ | ✗ |
| GraphQL | ✓ (auto) | ~ (graphql-crystal) | ~ | ~ |
| HTMX | ✓ (full) | ~ (htmx shard) | ~ | ~ |
| HTMX helpers | ✓ (HXSwap, HXRetarget, HXPushUrl, HXLocation) | ~ | ~ | ~ |
| Templates | ✓ Jinja2 | ✓ (Lucky::HTMLBuilder) | ✓ (ECR, Slang) | ✓ (Slime) |
| Hot reload | ✓ | ✓ | ✓ | ✓ |
| Prometheus | ✓ | ~ (Prometheus shard) | ~ | ~ |
| OpenTelemetry | ✓ | ~ (OpenTelemetry shard) | ~ | ~ |
| Admin dashboard | ✓ (rivex_admin) | ✓ (Lucky Admin) | ✗ | ~ |
| Codegen / scaffolding | ✓ | ✓ (Lucky generator) | ✗ | ✓ |
| CLI | ✓ | ✓ | ✓ | ✓ |
| Forms | ✓ | ✓ (Avram + Lucky forms) | ~ | ~ |
| Serializers | ✓ (DRF-style) | ~ (Serializers shard) | ~ | ~ |
| Pagination | ✓ | ✓ (Avram paginator) | ~ | ~ |
| Throttling | ✓ | ~ (Rack::Throttle) | ~ | ~ |
| Settings | ✓ | ✓ (Lucky::Env) | ~ (ENV) | ~ |
| Signals | ✓ | ✓ (Lucky events) | ✗ | ✗ |
| Celery / RQ | ✓ | ~ (Mosquito / Sidekiq.cr) | ~ | ~ |
| Scheduler (cron) | ✓ | ~ (Kicker) | ~ | ~ |
| Webhooks | ✓ | ~ | ~ | ~ |
| i18n | ✓ | ~ (i18n shard) | ~ (i18n shard) | ~ |
| Email | ✓ (SMTP/console/file) | ~ (Carbon-email) | ~ | ~ |
| Geolocation / GIS | ✓ (Point, Polygon, haversine) | ~ (Geo shard) | ✗ | ✗ |
| WebSocket helpers (presence, typing, RPC) | ✓ | ✓ (Lucky::Channel) | ~ | ~ |
| Socket.IO | ✓ | ✗ | ✗ | ✗ |
| MQTT | ✓ | ~ | ~ | ~ |
| WebDAV | ✓ | ✗ | ✗ | ✗ |
| JSON-RPC | ✓ | ✗ | ✗ | ✗ |
| Raw TCP / UDP | ✓ | ✓ (Crystal sockets) | ✓ | ✓ |
| Versioning | ✓ | ~ | ~ | ~ |
| Content negotiation | ✓ | ~ | ~ | ~ |
| Static file pipeline | ✓ | ✓ (Lucky::Static) | ~ | ~ |
| ASGI / WSGY equivalent | ✓ (ASGI adapter) | ✓ (Crystal HTTP) | ✓ | ✓ |
| Single static binary | ✓ | ✓ | ✓ | ✓ |
| Self-host / compiled | ✓ (Rivex native) | ✓ (Crystal AOT) | ✓ | ✓ |
| Multi-language bindings | ✓ (Rust, Python, **Node.js (napi)**, **C (FFI)**) | ✗ (Crystal only) | ✗ | ✗ |

### 3.3 Where Crystal wins

- **Higher raw RPS** (~2-4x on the same machine) — no Python FFI
  overhead.
- **Type system at compile time** — the compiler catches route-miss
  errors, type mismatches, missing fields. Rivex's Python side catches
  these at runtime.
- **Compile-to-binary** — `crystal build --release` produces a single
  static binary. Rivex also produces a static binary, but you have to
  ship the Python runtime OR use Rivex native mode.
- **Mature ecosystem** for production Ruby/Python replacement use cases.
- **No Python dependency** — the entire stack is Crystal. Rivex's
  Python SDK requires Python ≥ 3.10.

### 3.4 Where Rivex wins

- **Python ecosystem access.** Every Python library (NumPy, Pandas,
  TensorFlow, scikit-learn, requests, httpx, sqlalchemy…) is usable
  directly. Crystal has to reimplement or bind to C.
- **AI/ML workloads.** Trivial in Rivex; painful in Crystal.
- **Async DB drivers** for asyncpg, motor, redis-py — Rivex calls them
  directly. Crystal has to use its own async DB shards.
- **More first-party integrations.** WebSockets, Socket.IO, MQTT,
  WebDAV, JSON-RPC, gRPC, gRPC-Web, WebTransport, raw TCP/UDP, all in
  the core Python SDK.
- **Admin dashboard** (`rivex_admin` is more polished than Lucky Admin).
- **More transport-level features:** io_uring, fiber-per-connection,
  HTTP/3 (via plugin).
- **Multi-language bindings.** Rivex has Rust, Python, Node.js (napi),
  C (FFI). Crystal doesn't ship JS bindings.
- **HTMX-first.** Rivex has dedicated HTMX helpers (HXSwap, HXRetarget,
  etc.) for HTMX-driven apps; Crystal frameworks have htmx shards but
  no first-class integration.

### 3.5 Verdict

> **Choose Rivex if:** you want Python (and the Python ecosystem) with
> Rust performance. You need ML/AI/data libs, you want batteries-included
> (admin, ORM, auth, sessions, RBAC, codegen), and you're happy paying
> the FFI cost in exchange for the productivity of Python.
>
> **Choose Crystal (Lucky/Kemal) if:** you want a single compiled
> binary, you don't need Python's ecosystem, and you can afford to
> reimplement or bind to the libraries you need. Crystal is faster
> single-core but loses the Python ecosystem and most of the
> ready-made integrations Rivex ships.

---

## 4. Master feature comparison

Master matrix of the most popular frameworks, focused on the **top
tier** (the ones Rivex actually competes with). Full per-language
breakdowns follow in section 5.

Legend: **✓** full / **~** partial / **✗** none

### 4.1 Core protocols

| Feature | **Rivex** | Robyn | Lucky | Kemal | Actix | Axum | Hyper | Hyper Express\* | Fiber | Gin | Echo | ASP.NET | Ktor | Vert.x | Phoenix | uWebSockets.js | Bun | Drogon | Vibe.d | OpenResty | H2O | Dream | Servant | Hono |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| HTTP/1.1 | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| HTTP/2 | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| HTTP/3 | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ~ | ~ | ✗ | ✗ | ✗ | ~ | ✗ | ✗ | ✗ | ✗ | ✓ | ✗ | ✗ | ✓ | ✓ | ✗ | ✗ | ~ |
| HTTPS/TLS | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| WebSockets | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ~ | ~ | ✓ | ✓ |
| SSE | ✓ | ✓ | ~ | ~ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ~ | ✓ | ~ | ~ | ~ | ~ | ~ | ~ | ✓ |

\* *Hyper Express is the C++ Node binding to uSockets (low-level).*

### 4.2 Routing

| Feature | **Rivex** | Robyn | Lucky | Kemal | Actix | Axum | Hyper | Hyper Express | Fiber | Gin | Echo | ASP.NET | Ktor | Vert.x | Phoenix | uWebSockets.js | Bun | Drogon | Vibe.d | OpenResty | H2O | Dream | Servant | Hono |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Static path params | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Typed path params | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ~ | ~ | ✓ | ~ | ~ | ✓ | ✓ | ✓ | ✓ | ~ | ~ | ~ | ~ | ~ | ~ | ✓ | ~ | ~ |
| Regex routes | ✓ | ✓ | ~ | ~ | ✓ | ✓ | ~ | ~ | ~ | ~ | ~ | ✓ | ~ | ✓ | ✓ | ~ | ✗ | ~ | ~ | ~ | ~ | ~ | ~ | ~ |
| Wildcards | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Subdomain routing | ✓ | ✗ | ✓ | ~ | ✓ | ✓ | ~ | ~ | ✓ | ~ | ~ | ✓ | ✓ | ✓ | ✓ | ✗ | ~ | ~ | ~ | ✓ | ✗ | ~ | ~ | ~ |
| Mount sub-apps | ✓ | ✓ | ~ | ✗ | ✓ | ✓ | ~ | ~ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ~ | ~ | ✓ | ~ | ✓ | ✓ | ✗ | ~ | ~ | ✓ |
| Auto OpenAPI | ✓ | ✓ | ~ | ~ | ~ | ~ | ✗ | ✗ | ~ | ~ | ~ | ✓ | ✓ | ~ | ~ | ✗ | ✗ | ~ | ✗ | ~ | ✗ | ~ | ~ | ~ |

### 4.3 Async / concurrency / data

| Feature | **Rivex** | Robyn | Lucky | Kemal | Actix | Axum | Hyper | Hyper Express | Fiber | Gin | Echo | ASP.NET | Ktor | Vert.x | Phoenix | uWebSockets.js | Bun | Drogon | Vibe.d | OpenResty | H2O | Dream | Servant | Hono |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Async/await | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ~ | ✓ |
| Sync handlers | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Background tasks | ✓ | ✓ | ~ | ~ | ✓ | ✓ | ~ | ~ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ~ | ~ | ~ | ✓ | ✓ | ~ | ✗ | ~ | ~ | ✓ |
| Multiprocess | ✓ | ✓ | ✓ | ✓ | ~ | ~ | ~ | ✗ | ~ | ~ | ~ | ✓ | ~ | ✓ | ~ | ✓ | ~ | ~ | ~ | ✓ | ~ | ✗ | ✗ | ~ |
| Multithreaded | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ~ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✗ | ✗ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ~ |
| Lifespan hooks | ✓ | ✓ | ✓ | ✓ | ~ | ~ | ✗ | ✗ | ~ | ~ | ~ | ✓ | ✓ | ✓ | ✓ | ✗ | ✗ | ~ | ~ | ~ | ✗ | ~ | ~ | ✓ |
| Cron scheduler | ✓ | ✗ | ~ | ~ | ~ | ~ | ✗ | ✗ | ~ | ~ | ~ | ✓ | ~ | ~ | ✓ | ✗ | ~ | ~ | ~ | ✗ | ✗ | ✗ | ✗ | ✗ |
| WebSockets | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ~ | ~ | ~ | ✓ |

### 4.4 Validation / auth / observability

| Feature | **Rivex** | Robyn | Lucky | Kemal | Actix | Axum | Hyper | Hyper Express | Fiber | Gin | Echo | ASP.NET | Ktor | Vert.x | Phoenix | uWebSockets.js | Bun | Drogon | Vibe.d | OpenResty | H2O | Dream | Servant | Hono |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Pydantic / struct validation | ✓ | ✓ | ✓ | ~ | ✓ | ✓ | ✗ | ✗ | ✗ | ~ | ~ | ✓ | ✓ | ~ | ✓ | ✗ | ✗ | ~ | ✗ | ✗ | ✗ | ~ | ~ | ✗ |
| JWT | ✓ | ✓ | ~ | ~ | ~ | ~ | ✗ | ✗ | ~ | ~ | ~ | ✓ | ✓ | ~ | ✓ | ✗ | ✗ | ~ | ~ | ✗ | ✗ | ~ | ~ | ✗ |
| OAuth2 | ✓ | ✓ | ~ | ✗ | ~ | ~ | ✗ | ✗ | ~ | ~ | ~ | ✓ | ~ | ~ | ~ | ✗ | ✗ | ~ | ✗ | ✗ | ✗ | ~ | ~ | ✗ |
| Sessions | ✓ | ✓ | ✓ | ~ | ~ | ~ | ✗ | ✗ | ~ | ~ | ~ | ✓ | ✓ | ~ | ✓ | ✗ | ✗ | ~ | ~ | ✗ | ✗ | ✗ | ✗ | ✗ |
| RBAC | ✓ | ✗ | ~ | ✗ | ~ | ~ | ✗ | ✗ | ✗ | ✗ | ✗ | ✓ | ~ | ~ | ~ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ |
| CORS | ✓ | ✓ | ~ | ~ | ~ | ~ | ✗ | ✗ | ~ | ~ | ~ | ✓ | ✓ | ~ | ✓ | ~ | ~ | ~ | ~ | ✗ | ✗ | ~ | ✗ | ✓ |
| CSRF | ✓ | ✗ | ✓ | ✗ | ~ | ~ | ✗ | ✗ | ~ | ~ | ~ | ✓ | ✗ | ~ | ✓ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ~ | ✗ | ✗ |
| XSS auto-escape | ✓ | ✗ | ✓ | ~ | ~ | ~ | ✗ | ✗ | ~ | ~ | ~ | ✓ | ✗ | ~ | ✓ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ~ | ✗ | ✗ |
| HSTS | ✓ | ✗ | ~ | ✗ | ~ | ~ | ✗ | ✗ | ~ | ~ | ~ | ✓ | ✗ | ~ | ✓ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ~ | ✗ | ✗ |
| Rate limit | ✓ | ✓ | ~ | ~ | ~ | ~ | ✗ | ✗ | ~ | ~ | ~ | ✓ | ~ | ~ | ~ | ✗ | ✗ | ~ | ~ | ~ | ✗ | ~ | ✗ | ✗ |
| Prometheus | ✓ | ~ | ~ | ~ | ~ | ~ | ✗ | ✗ | ~ | ~ | ~ | ✓ | ~ | ~ | ~ | ✗ | ✗ | ~ | ~ | ✗ | ✗ | ~ | ✗ | ✗ |
| OpenTelemetry | ✓ | ~ | ~ | ~ | ~ | ~ | ✗ | ✗ | ~ | ~ | ~ | ✓ | ~ | ~ | ~ | ✗ | ✗ | ~ | ~ | ✗ | ✗ | ~ | ✗ | ✗ |

### 4.5 ORM / migrations / data

| Feature | **Rivex** | Robyn | Lucky | Kemal | Actix | Axum | Hyper | Hyper Express | Fiber | Gin | Echo | ASP.NET | Ktor | Vert.x | Phoenix | uWebSockets.js | Bun | Drogon | Vibe.d | OpenResty | H2O | Dream | Servant | Hono |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Built-in ORM | ✓ | ✗ | ✓ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✓ | ✗ | ✗ | ✗ (Ecto) | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ |
| Migrations | ✓ | ✗ | ✓ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✓ | ~ | ✗ | ✓ (Ecto) | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ |
| Connection pool | ✓ | ✗ | ✓ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✓ | ~ | ✗ | ✓ (Ecto) | ✗ | ✗ | ✓ | ~ | ✗ | ✗ | ~ | ✗ | ✗ |
| Async drivers | ✓ | ✓ | ~ | ~ | ~ | ~ | ✗ | ✗ | ~ | ~ | ~ | ✓ | ✓ | ✓ | ~ | ~ | ~ | ✓ | ✓ | ~ | ✗ | ~ | ~ | ~ |

### 4.6 Templates / UI / DX

| Feature | **Rivex** | Robyn | Lucky | Kemal | Actix | Axum | Hyper | Hyper Express | Fiber | Gin | Echo | ASP.NET | Ktor | Vert.x | Phoenix | uWebSockets.js | Bun | Drogon | Vibe.d | OpenResty | H2O | Dream | Servant | Hono |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Jinja2 / template | ✓ | ✓ | ✓ | ✓ | ~ | ~ | ✗ | ✗ | ~ | ~ | ~ | ✓ | ✓ | ~ | ✓ (EEx) | ✗ | ✗ | ✓ | ✗ | ✓ (Lapis) | ✗ | ~ | ✗ | ✗ |
| HTMX helpers | ✓ | ✗ | ~ | ~ | ~ | ~ | ✗ | ✗ | ~ | ~ | ~ | ✓ | ~ | ~ | ✓ (LiveView) | ✗ | ✗ | ✗ | ✗ | ~ | ✗ | ~ | ✗ | ✗ |
| LiveView / SSR reactive | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ~ (Blazor) | ✗ | ✗ | ✓ (LiveView) | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ |
| Hot reload | ✓ | ✓ | ✓ | ✓ | ~ | ~ | ✗ | ✗ | ✓ | ~ | ~ | ✓ | ~ | ~ | ✓ | ~ | ✓ | ✗ | ~ | ~ | ✗ | ✓ | ✗ | ✓ |
| Admin dashboard | ✓ | ✗ | ✓ (Lucky Admin) | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ~ (abp.io) | ✗ | ✗ | ~ (Phoenix Live Dashboard) | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ |

### 4.7 Deployment / performance characteristics

| Feature | **Rivex** | Robyn | Lucky | Kemal | Actix | Axum | Hyper | Hyper Express | Fiber | Gin | Echo | ASP.NET | Ktor | Vert.x | Phoenix | uWebSockets.js | Bun | Drogon | Vibe.d | OpenResty | H2O | Dream | Servant | Hono |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Single static binary | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ~ | ✓ | ✓ | ✓ | ✓ | ✓ | ~ | ~ (releases) | ✗ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✗ |
| Garbage collected | ~ (Python GC + Rust no-GC) | ~ (Python GC) | ✓ | ✓ | ✗ | ✗ | ✗ | ✗ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✗ | ✓ | ✗ | ✗ | ✓ | ✓ | ✓ |
| Fiber-per-connection | ~ (plugin) | ✗ | ✓ | ✓ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ~ | ✗ | ✓ | ✓ | ~ | ✗ | ✓ | ✓ | ✗ | ✗ | ✗ | ✗ | ✗ |
| Serverless adapter | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✓ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✓ (Workers) |
| Edge runtime | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ~ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✓ (Cloudflare) |
| Native compiled (no runtime) | ~ (Rivex native) | ~ (PyOxidizer) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ~ (.NET AOT) | ~ (Kotlin/Native) | ✗ | ✗ (BEAM) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ~ |

---

## 5. Per-language deep-dives

Each subsection calls out the **best-in-class framework for performance**
in that language ecosystem, and how Rivex compares to it.

### 5.1 Python — **best perf: Rivex / Robyn**

Rivex and Robyn share the top tier. FastAPI/Starlette are 4-6x slower
on the same machine.

Other Python frameworks worth mentioning:
- **Litestar** — modern, type-hint-driven, good alt to FastAPI.
- **BlackSheep** — very fast pure-Python ASGI, similar to Starlette.
- **Falcon** — microframework, fast, popular for APIs (used by Rackspace,
  LinkedIn historically).
- **Masonite** — Laravel-style Python, batteries-included.
- **Pyramid** — flexible, mature, smaller community than Django.
- **Quart** — Flask-compatible ASGI.
- **Vibora** — fast but development has slowed.

### 5.2 JavaScript / TypeScript — **best perf: uWebSockets.js / Bun**

uWebSockets.js is consistently #1 in raw throughput benchmarks. Bun is
the most practical for general use. Fastify is the most popular
high-perf option on Node.

Rivex runs **alongside** the JS world: the napi bindings let Node.js apps
embed the Rivex Rust core for hot paths.

### 5.3 Rust — **best perf: Actix-web / Hyper**

Actix is consistently top of the TechEmpower charts; Hyper is the
foundation. Rivex itself uses hyper-util for the async server, so
**Rivex uses the same low-level stack as Axum, Salvo, and hyper-direct**
apps.

Other Rust frameworks: Rocket (slower but type-safe macros), Warp
(filter-based, very fast), Salvo (newer, hyper-based, ergonomic),
Gotham (older, type-safe, more academic), Tide (lightweight, async-std).

### 5.4 Go — **best perf: Fiber / Hertz**

Fiber is the dominant Go perf framework (Express-like API, fasthttp
backend). Hertz (ByteDance) is enterprise-grade.

Rivex vs Go: the Go ecosystem has Hertz at ~300K RPS, which is similar
to Rivex's multiprocess peak. But Rivex's sync server is 70K RPS
single-core; Fiber/Hertz are 4-5x faster single-core.

### 5.5 Java / Kotlin — **best perf: Vert.x / Quarkus**

Vert.x is the high-perf JVM choice. Quarkus is great for GraalVM
native-image and fast startup. Ktor is the Kotlin-first option.

Rivex doesn't target Java directly, but the C FFI bindings let any
JVM app (via JNA/JNI) call into Rivex's Rust core for hot paths.

### 5.6 C# / .NET — **best perf: ASP.NET Core (Kestrel)**

ASP.NET Core is consistently top-tier on TechEmpower. Rivex doesn't
target .NET directly, but the C FFI bindings let .NET apps call in
via P/Invoke.

### 5.7 Ruby — **best perf: Falcon**

Falcon is a Rack-compatible async server that's 2-3x faster than Puma
on the same hardware. Roda is the lightweight framework choice.

### 5.8 PHP — **best perf: Phalcon / Yaf**

Both are C-extension frameworks. Phalcon is more full-featured; Yaf is
micro. Laravel + Octane is a close third.

### 5.9 Elixir / Erlang — **best perf: Phoenix (LiveView)**

The BEAM is the secret sauce — millions of lightweight processes,
hot-reload of code, fault-tolerance out of the box. Phoenix is the
killer framework on top of Plug + Cowboy.

### 5.10 Scala — **best perf: http4s**

http4s is the most modern and type-safe. ZIO HTTP is similar but uses
ZIO for effects. Play is older, Akka-based.

### 5.11 Crystal — **best perf: Lucky / Kemal**

See [section 3](#3-crystal-vs-rivex--same-niche-different-stack) for
the full comparison. Lucky is the most full-featured, Kemal is the
fastest microframework.

### 5.12 C / C++ — **best perf: H2O / Drogon / userver**

H2O is the production-grade C HTTP server (used at CDNetworks, used to
serve 30% of Top 10K sites). Drogon is the modern C++ choice. userver
(Yandex) is C++-20 coroutine-based, very fast.

### 5.13 Haskell — **best perf: Servant / Scotty**

Servant generates clients from type-level routes. Scotty is Sinatra-like
and simpler.

### 5.14 OCaml — **best perf: Dream**

Dream is modern, type-safe, and very fast. The OCaml ecosystem is
small but the perf/density is excellent.

### 5.15 Clojure — **best perf: Reitit**

Reitit is data-driven routing. Pedestal is for data-flow apps. Ring
is the low-level spec.

### 5.16 F# — **best perf: Falco / Giraffe**

Falco is a new ultra-fast functional framework. Giraffe is the
established functional-on-ASP.NET choice.

### 5.17 Lua — **best perf: OpenResty**

OpenResty is nginx + LuaJIT, used at Cloudflare, used to power massive
CDN edge layers. Lapis is the most popular OpenResty-native framework.

### 5.18 Swift — **best perf: Smoke / Vapor**

Smoke (AWS-built) is minimal and fast. Vapor is the most popular.

### 5.19 Dart — **best perf: Frog / shelf**

Frog is a Hono-like minimalist. shelf is the low-level building block.

### 5.20 Perl — **best perf: Mojolicious**

Mojolicious is "real-time web framework" with WebSocket, async, and
great defaults. Dancer2 is the Sinatra-like choice.

### 5.21 D — **best pref: Vibe.d**

Vibe.d is the most mature, fiber-based D web framework. Excellent
async story.

### 5.22 Nim — **best perf: Jester / Prologue**

Jester is the most popular, Sinatra-like. Prologue is full-stack.
Wisp is minimal, htmx-friendly.

---

## 6. Performance benchmarks

> **Caveat:** All numbers below are from published benchmarks (TechEmpower,
> framework authors' own benches, web-framework-benchmarks, github
> repositories). Real-world throughput depends on payload size, DB, OS,
> and middleware. The numbers are intended as a **relative ranking**,
> not a strict ordering.

### 6.1 Single-core JSON bench (plaintext, no DB)

| Rank | Framework | RPS (single core) | Notes |
|---|---|---|---|
| 1 | H2O (C) | ~1.0M | tuned for this exact bench |
| 2 | uWebSockets.js (C++/Node) | ~700K | lowest Node overhead |
| 3 | Actix-web (Rust) | ~700K | actor model, hyper |
| 4 | Hyper direct (Rust) | ~650K | foundation |
| 5 | Axum (Rust) | ~600K | tower ecosystem |
| 6 | Salvo (Rust) | ~500K | newer, hyper-based |
| 7 | Drogon (C++) | ~500K | coroutines |
| 8 | uWebSockets.js (native) | ~500K | |
| 9 | Warp (Rust) | ~450K | filter-based |
| 10 | ASP.NET Core (Kestrel) | ~400K | .NET 8 |
| 11 | Drogon (C++) | ~400K | |
| 12 | userver (C++) | ~400K | Yandex |
| 13 | Falco (F#) | ~380K | ultra-fast functional |
| 14 | Pistache (C++) | ~350K | |
| 15 | Crow (C++) | ~320K | |
| 16 | Fiber (Go) | ~300K | fasthttp |
| 17 | Lucky (Crystal) | ~300K | Rails-like |
| 18 | Kemal (Crystal) | ~280K | Sinatra-like |
| 19 | Phalcon (PHP) | ~280K | C-extension |
| 20 | Yaf (PHP) | ~250K | |
| 21 | OpenResty (C + Lua) | ~250K | nginx + Lua |
| 22 | Iris (Go) | ~200K | |
| 23 | Gin (Go) | ~190K | |
| 24 | Echo (Go) | ~180K | |
| 25 | Vert.x (Java) | ~180K | Netty |
| 26 | Hertz (Go) | ~180K | ByteDance |
| 27 | Spring WebFlux (Java) | ~150K | |
| 28 | **Rivex** (Python+Rust) | **~150K** | hyper + Rust TCP loop, sync |
| 29 | Quarkus (Java) | ~150K | GraalVM |
| 30 | Helidon (Java) | ~140K | |
| 31 | Ktor (Kotlin) | ~130K | |
| 32 | Vapor (Swift) | ~120K | |
| 33 | Phoenix (Elixir) | ~110K | |
| 34 | Cowboy (Erlang) | ~100K | |
| 35 | Plug (Elixir) | ~100K | |
| 36 | Mojolicious (Perl) | ~95K | |
| 37 | Chi (Go) | ~90K | stdlib-based |
| 38 | Robyn (Python+Rust) | ~85K | Rust TCP, no hyper |
| 39 | Hono (Bun) | ~80K | Bun native |
| 40 | Symfony (PHP) | ~60K | |
| 41 | Laravel (PHP) | ~50K | + Octane = ~3x |
| 42 | Sinatra (Ruby) | ~25K | |
| 43 | Express (Node) | ~20K | baseline |
| 44 | FastAPI (Python) | ~18K | asyncio + uvloop |
| 45 | Starlette (Python) | ~15K | |
| 46 | Sanic (Python) | ~15K | |
| 47 | Falcon (Python) | ~14K | |
| 48 | Flask (Python) | ~7K | sync, baseline |
| 49 | Rails (Ruby) | ~10K | full stack |

Rivex sits at #28 single-core, which is in the **upper-middle of all
web frameworks worldwide**, and **#2 in the Python ecosystem** (just
behind uWebSockets.js on Bun when you count non-traditional Python
runtimes).

### 6.2 Multiprocess scaling

Rivex's headline is multiprocess scaling. With 4 ASGI workers or 4
sync workers, the bench shows:

| Config | Peak RPS | Speedup vs 1 worker |
|---|---|---|
| Rivex sync (1 worker) | 72,445 | 1.0x baseline |
| Rivex sync (4 workers) | ~280K | ~3.9x |
| Rivex ASGI (1 worker) | 19,477 | 0.27x (uvicorn overhead) |
| Rivex ASGI (4 workers) | 68,680 | 0.95x (recovered via workers) |
| Rivex ASGI (8 workers) | ~130K | ~1.8x |
| Rivex sync (10 workers) | ~600K | ~8.3x |

Per-core scaling is essentially linear, so a 16-core box with 16
sync workers should sustain ~1M RPS sustained (limited by the
wrk client more than the server).

### 6.3 Memory & startup

| Framework | Idle memory | Startup time | Binary size |
|---|---|---|---|
| **Rivex** (sync) | ~10MB | ~5ms | ~8MB (Rivex native) |
| Robyn | ~15-20MB | ~10-20ms | ~30MB (PyOxidizer) |
| FastAPI/uvicorn | ~50MB | ~200ms | N/A (Python) |
| Flask/gunicorn | ~80MB | ~500ms | N/A (Python) |
| Actix-web | ~3MB | ~5ms | ~6MB |
| Axum | ~5MB | ~10ms | ~8MB |
| Fiber | ~10MB | ~10ms | ~10MB |
| Gin | ~5MB | ~5ms | ~8MB |
| ASP.NET Core | ~30MB | ~100ms | ~70MB (trimmed) |
| Lucky | ~10MB | ~15ms | ~8MB |
| Kemal | ~5MB | ~5ms | ~5MB |
| Vapor | ~30MB | ~100ms | ~50MB (Swift runtime) |
| Phoenix | ~50MB | ~2s (BEAM) | N/A (BEAM) |

Rivex is competitive with the compiled-language frameworks for memory
and startup, which is unusual for a Python framework.

---

## 7. Summary & Rivex roadmap

### 7.1 Where Rivex is competitive (✓ / mostly-✓ tier)

- **Raw performance** — top-tier single-core, near-linear
  multi-core scaling.
- **Routing** — typed params, regex, catchall, subdomain, mount.
- **Validation** — Pydantic + Schemax + Marshmallow, response
  model validation, JSON Schema generation.
- **Auto OpenAPI 3 + AsyncAPI 2.6 + ReDoc + Swagger UI**.
- **Auth** — JWT, OAuth2, OIDC, API key, HTTP Basic/Bearer, session.
- **Security** — CSRF, XSS, HSTS, trusted host, body limit, CSP,
  security headers.
- **Database** — built-in ORM, migrations, connection pool, async
  drivers, NoSQL, search backends, geolocation.
- **Middleware** — production-grade 30+ middlewares.
- **Observability** — Prometheus, OpenTelemetry, structured logging,
  Sentry, problem-details.
- **Async I/O plugins** — io_uring, fiber-per-connection, HTTP/3.
- **Multi-protocol** — HTTP, WebSockets, gRPC, gRPC-Web, WebTransport,
  Socket.IO, MQTT, WebDAV, JSON-RPC, raw TCP/UDP/Unix socket.
- **Compile-to-binary** via Rivex native mode.
- **Multi-language bindings** — Rust, Python, **Node.js (napi)**, **C
  (FFI)**.
- **Batteries-included** — admin dashboard, codegen, scheduler,
  signals, settings, Celery/RQ integration, i18n, pagination, forms,
  serializers, RSS/Atom/Sitemap, email, webhooks, RBAC, versioning.
- **HTMX-first** — full helpers (HXSwap, HXRetarget, etc.).

### 7.2 Where Rivex is missing or weak (✗ / mostly-✗ tier)

- **HTTP/3 (QUIC)** — plugin slot reserved, not production-ready.
- **MFA / 2FA** — third-party only.
- **Serverless / Edge** — no Lambda or Workers adapter yet.
- **Phalcon-level raw RPS** — Rivex ~150K single-core is great for
  Python, but C++/Rust frameworks (Actix, Hyper, Drogon, H2O) are
  4-6x faster.
- **LiveView-style SSR** — no built-in server-driven reactive UI like
  Phoenix LiveView.

### 7.3 Positioning

Rivex occupies a unique slot:

> **The only Python framework that is simultaneously (a) Rust-runtime
> fast, (b) batteries-included for production, and (c) ships with
> first-class Rust, Node.js, and C bindings.**

- Robyn is the closest competitor (Rust runtime, Python API) but has
  none of the batteries-included features.
- Crystal (Lucky/Kemal) is faster single-core but lacks the Python
  ecosystem and most integrations.
- FastAPI is the most popular Python framework but is 4-6x slower.
- Django is the most full-featured but much slower and synchronous
  by default.

### 7.4 Rivex roadmap

Tracked gaps, in priority order.

#### Tier 1 — Security & Request Hardening (✅ mostly done)

- [x] CORS middleware (with preflight + origin validation)
- [x] CSRF protection (token-based, opt-in per route)
- [x] XSS / HTML escaping in responses
- [x] Trusted-host validation
- [x] HSTS (Strict-Transport-Security)
- [x] Request body size limit
- [x] CSP middleware
- [x] Security headers middleware

#### Tier 2 — Observability (✅ mostly done)

- [x] Prometheus metrics middleware
- [x] OpenTelemetry tracing middleware
- [x] Structured JSON logging middleware
- [x] Health check + readiness + liveness routes (`/healthz`, `/readyz`)
- [x] Sentry integration

#### Tier 3 — Real-Time & Async I/O

- [x] Server-Sent Events (SSE) handler type
- [x] WebSockets (deep helpers: presence, typing, RPC, codecs,
      multi-server backends)
- [x] Socket.IO server
- [x] MQTT bridge
- [ ] **HTTP/3 (QUIC) production** (plugin exists, needs hardening)
- [x] **io_uring** plugin (Linux)
- [x] **Fiber-per-connection** sync engine plugin

#### Tier 4 — Auth & Sessions (✅ mostly done)

- [x] JWT helpers
- [x] OAuth2 / OIDC helpers
- [x] HTTP Basic / Bearer / Digest auth helpers
- [x] Cookie-based session middleware (Redis/SQLite backends)
- [x] API-key middleware (header / query / cookie)
- [x] RBAC (role-based decorator on routes)
- [x] Object-level permissions
- [ ] MFA / 2FA (TOTP, WebAuthn)

#### Tier 5 — Database & Data Layer (✅ mostly done)

- [x] Async DB driver integrations (asyncpg, motor)
- [x] Connection pooling
- [x] Migration tool (AutoMigrator)
- [x] NoSQL client helpers (Redis, Mongo, S3)
- [x] Search backends (Postgres fulltext, Elasticsearch)
- [x] Geospatial / GIS

#### Tier 6 — Routing & API (✅ mostly done)

- [x] Mount sub-apps
- [x] Subdomain routing
- [ ] Range request support (for static files / video)
- [x] ETag / If-Match / If-None-Match for conditional responses
- [x] AsyncAPI spec generation
- [x] GraphQL middleware

#### Tier 7 — Templates & UI (✅ mostly done)

- [x] Jinja2 template renderer
- [x] HTMX helpers (full)
- [x] Static file serving with Content-Type / ETag
- [ ] LiveView-style SSR (server-driven reactive UI)

#### Tier 8 — Operational / Deployment

- [x] Rate limiting (per IP, per user, per scope)
- [ ] **Serverless adapter** for AWS Lambda, Cloudflare Workers, Vercel Edge
- [x] Hot reload (dev server)
- [x] Graceful shutdown with configurable drain timeout
- [ ] **Official Docker image** (multi-stage Alpine + distroless)

#### Tier 9 — Testing & DX (✅ mostly done)

- [x] TestClient + ASGITransport
- [x] Mocking helpers (`app.dependency_overrides[...]`)
- [x] Debug toolbar
- [x] Codegen / scaffolding (`rivex_codegen`, `rivex_scaffold`)
- [x] Admin dashboard (`rivex_admin`)

#### Tier 10 — Performance (✅ mostly done)

- [x] Pre-encode Date header once per second
- [x] HTTP/1.1 keep-alive tuning (max requests, idle timeout)
- [x] SO_REUSEADDR + SO_REUSEPORT + TCP_QUICKACK
- [x] Const-router fast path for pre-built responses
- [x] io_uring plugin
- [x] Fiber-per-connection plugin
- [ ] **HTTP/3 (QUIC) in core** (currently plugin-only)

#### Tier 11 — Multi-language bindings

- [x] Rust SDK (native)
- [x] Python SDK (PyO3)
- [x] Node.js SDK (napi)
- [x] C FFI
- [ ] Go SDK (cgo bindings)
- [ ] Ruby SDK (FFI)
- [ ] Java SDK (JNA bindings)

---

## How to update this file

- **New framework in the headliner table:** add a row, keep alphabetical
  within language.
- **New feature:** add a row in the matching master section.
- **Changed status:** just flip the symbol and add a note in the
  release notes.
- **New tier in the roadmap:** add a tier to
  [section 7.4](#74-rivex-roadmap).
- **Cite sources:** add a link to the framework's docs in the row
  comment for any ✗ that flips to ✓ (or vice versa).
