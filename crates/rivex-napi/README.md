# rivex-napi

[NAPI-RS](https://napi.rs) bindings for the [Rivex](https://github.com/shregar1/rivex-core) Rust HTTP runtime.

This crate exposes the Rivex server to Node.js via NAPI, powering the `rivex` npm package with native Rust performance.

## Usage

This crate is consumed by the `rivex-native` npm package. End users interact with the higher-level `rivex` TypeScript framework, not this crate directly.

```typescript
// In rivex-native (internal)
const { RivexServer } = require('rivex-native');

const server = new RivexServer();
server.addRoute('GET', '/hello', (req) => ({
  status: 200,
  bodyJson: { message: 'Hello!' },
}));
await server.run('127.0.0.1', 8000);
```

## Building

```bash
cargo build --release -p rivex-napi
```

For npm packaging with NAPI-RS:

```bash
npx napi build --release --platform
```

## Features

- **ThreadsafeFunction** bridge for calling JS handlers from Rust async context
- **body_json fast-path**: JSON serialization in Rust via serde_json
- **Async run()**: Returns a JS Promise, integrates with Node.js event loop
- Prebuilt binaries for macOS (aarch64/x86_64), Linux (aarch64/x86_64), Windows (x86_64)

## License

MIT
