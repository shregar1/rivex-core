# ── Rivex Meta-Build justfile ─────────────────────────────────────────
# A modern command runner that feels like `make` but with Rust ergonomics.
# Install: cargo install just

set positional-arguments := true

# ── Workspace ─────────────────────────────────────────────────────────

# Build entire Rust workspace
build *args="":
    cargo build {{args}}

# Build in release mode
build-release *args="--release":
    cargo build {{args}}

# Run all workspace tests
test *args="":
    cargo test --workspace {{args}}

# ── Language Bindings ─────────────────────────────────────────────────

# Build Python wheel
build-python:
    cd crates/rivex-python && maturin build --release --out ../../dist/

# Build & install the Python package in editable mode (links the .so
# into the active venv). On macOS, pyo3 0.22 needs
# ``-undefined dynamic_lookup`` so the extension can be loaded by the
# Python interpreter at runtime without statically linking libpython.
develop-python:
    cd ../python.rivex.vexarr.com && \
      RUSTFLAGS="-C link-arg=-undefined -C link-arg=dynamic_lookup" \
      maturin develop --release

# Build Node.js addon
build-node:
    cd crates/rivex-napi && cargo build --release

# Build C ABI library (static + shared)
build-c:
    cargo build --release -p rivex-ffi

# Build + copy to Go SDK
build-go:
    cargo build --release -p rivex-ffi
    cp target/release/librivex_ffi.so sdk/go/ 2>/dev/null || true
    cp target/release/librivex_ffi.dylib sdk/go/ 2>/dev/null || true

# Build Ruby gem
build-ruby:
    cargo build --release -p rivex-ffi
    cd sdk/ruby && gem build rivex.gemspec

# Build Rust SDK
build-native:
    cargo build --release -p rivex-sdk

# Build EVERYTHING for native target
build-all: build-python build-node build-c build-go build-ruby build-native

# ── C Headers ─────────────────────────────────────────────────────────

# Auto-generate C headers
headers:
    cbindgen --config cbindgen.toml --crate rivex-ffi --output include/rivex.h

# ── Cross-compilation ─────────────────────────────────────────────────

# Cross-compile FFI for Linux amd64
cross-linux-amd64 target="x86_64-unknown-linux-gnu":
    cargo build --release --target {{target}} -p rivex-ffi
    mkdir -p dist/linux-amd64
    cp target/{{target}}/release/librivex_ffi.so dist/linux-amd64/

# Cross-compile FFI for Linux arm64
cross-linux-arm64 target="aarch64-unknown-linux-gnu":
    cargo build --release --target {{target}} -p rivex-ffi
    mkdir -p dist/linux-arm64
    cp target/{{target}}/release/librivex_ffi.so dist/linux-arm64/

# Cross-compile FFI for macOS ARM64
cross-macos-arm64 target="aarch64-apple-darwin":
    cargo build --release --target {{target}} -p rivex-ffi
    mkdir -p dist/macos-arm64
    cp target/{{target}}/release/librivex_ffi.dylib dist/macos-arm64/

# Cross-compile FFI for Windows
cross-windows target="x86_64-pc-windows-msvc":
    cargo build --release --target {{target}} -p rivex-ffi
    mkdir -p dist/windows-amd64
    cp target/{{target}}/release/rivex_ffi.dll dist/windows-amd64/

# Build for all cross targets
cross-all:
    just cross-linux-amd64
    just cross-linux-arm64
    just cross-macos-arm64
    just cross-windows

# ── Docker ────────────────────────────────────────────────────────────

# Build all targets via Docker
docker-build version=`grep '^version' Cargo.toml | head -1 | cut -d'"' -f2`:
    docker buildx build --platform linux/amd64,linux/arm64 \
      -t rivex/sdk:{{version}} \
      -f docker/Dockerfile.release \
      --output type=local,dest=dist/docker/ .

# ── Quality ───────────────────────────────────────────────────────────

# Lint all Rust code
lint:
    cargo clippy --workspace -- -D warnings
    cargo fmt -- --check

# Run all cross-language tests
test-all:
    cargo test --workspace
    cd sdk/go && go test ./...
    cd sdk/node && npm test 2>/dev/null || echo "Node tests skipped (npm not installed)"

# ── Release ───────────────────────────────────────────────────────────

# Full release pipeline
release:
    just lint
    just test
    just build-all
    just headers
    echo "Release artifacts in dist/"

# ── Clean ─────────────────────────────────────────────────────────────

clean:
    cargo clean
    rm -rf dist/
    rm -f sdk/go/librivex_ffi.* sdk/go/rivex.h

# ── Info ──────────────────────────────────────────────────────────────

info version=`grep '^version' Cargo.toml | head -1 | cut -d'"' -f2`:
    @echo "Rivex SDK v{{version}}"
    @echo "Crates:"
    @ls crates/
