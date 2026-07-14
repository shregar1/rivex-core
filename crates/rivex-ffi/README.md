# rivex-ffi

C ABI FFI bindings for the [Rivex](https://github.com/shregar1/rivex-core) Rust HTTP runtime.

This crate exposes the Rivex server, router, and middleware pipeline through a stable C ABI, enabling language bindings for Go (via CGo), Ruby (via FFI gem), and any other language with C interop.

## Usage

Link against `librivex_ffi.so` / `librivex_ffi.dylib` / `rivex_ffi.dll` and include the provided C header:

```c
#include "rivex_ffi.h"

RivexServer *server = rivex_server_new();
rivex_server_add_route(server, "GET", "/hello", my_handler, NULL, 200);
rivex_server_run(server, "127.0.0.1", 8000);
rivex_server_free(server);
```

## Building

```bash
cargo build --release -p rivex-ffi
```

Produces both a dynamic library (`cdylib`) and static library (`staticlib`) in `target/release/`.

The C header is at `include/rivex_ffi.h`.

## API

| Function | Description |
|----------|-------------|
| `rivex_server_new` | Create a new server instance |
| `rivex_server_free` | Free a server instance |
| `rivex_server_add_route` | Register a route with a callback |
| `rivex_server_run` | Start the server (blocking) |
| `rivex_response_json` | Create a JSON response |
| `rivex_response_text` | Create a text response |
| `rivex_response_data_free` | Free response data |
| `rivex_request_data_free` | Free request data |
| `rivex_string_free` | Free a Rust-allocated string |
| `rivex_version` | Get the library version |

## License

MIT
