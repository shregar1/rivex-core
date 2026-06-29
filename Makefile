.PHONY: all build build-python build-node build-go build-c build-ruby \
        build-native build-ffi build-all test clean install \
        headers docker-build docker-release release lint docs

SHELL := /bin/bash
CARGO := cargo
NPM   := npm
GO    := go
RUBY  := ruby
GEM   := gem

# ── Target triples ───────────────────────────────────────────────────
TARGET_LINUX_AMD64   := x86_64-unknown-linux-gnu
TARGET_LINUX_ARM64   := aarch64-unknown-linux-gnu
TARGET_MACOS_AMD64   := x86_64-apple-darwin
TARGET_MACOS_ARM64   := aarch64-apple-darwin
TARGET_WINDOWS_AMD64 := x86_64-pc-windows-msvc

# ── Version ───────────────────────────────────────────────────────────
VERSION := $(shell grep '^version' Cargo.toml | head -1 | cut -d'"' -f2)

# ═══════════════════════════════════════════════════════════════════════
# BUILD TARGETS
# ═══════════════════════════════════════════════════════════════════════

all: build-all headers

# ── Rust workspace (all crates) ───────────────────────────────────────
build:
	$(CARGO) build --workspace --release

# ── Individual language targets ───────────────────────────────────────

build-python: ## Build Python wheel via maturin
	cd crates/rivex-python && maturin build --release --out ../../dist/

build-node: ## Build Node.js native addon via napi-rs
	cd crates/rivex-napi && $(CARGO) build --release && \
	  napi artifacts --cargo-cwd . --release --dir ../../dist/node/

build-go: ## Build Go shared library + copy headers
	$(CARGO) build --release -p rivex-ffi
	cp target/release/librivex_ffi.so sdk/go/librivex_ffi.so 2>/dev/null || true
	cp target/release/librivex_ffi.dylib sdk/go/librivex_ffi.dylib 2>/dev/null || true
	cp target/release/rivex_ffi.dll sdk/go/rivex_ffi.dll 2>/dev/null || true
	cp include/rivex.h sdk/go/rivex.h

build-c: ## Build C static + shared library
	$(CARGO) build --release -p rivex-ffi
	mkdir -p dist/c/
	cp target/release/librivex_ffi.a dist/c/
	cp target/release/librivex_ffi.so dist/c/ 2>/dev/null || true
	cp target/release/librivex_ffi.dylib dist/c/ 2>/dev/null || true
	cp include/rivex.h dist/c/

build-ruby: ## Build Ruby FFI gem
	$(CARGO) build --release -p rivex-ffi
	cd sdk/ruby && gem build rivex.gemspec && mv rivex-*.gem ../../dist/

build-native: ## Build Rust-native SDK crate
	$(CARGO) build --release -p rivex-sdk

build-ffi: ## Build C ABI library (static + dynamic)
	$(CARGO) build --release -p rivex-ffi

# ── Cross-compilation ─────────────────────────────────────────────────

build-all: ## Build all language bindings for native target
	$(MAKE) build-python build-node build-go build-c build-ruby build-native

cross-linux-amd64: ## Cross-compile all targets for Linux amd64
	$(CARGO) build --release --target $(TARGET_LINUX_AMD64) -p rivex-ffi
	mkdir -p dist/linux-amd64/
	cp target/$(TARGET_LINUX_AMD64)/release/librivex_ffi.so dist/linux-amd64/

cross-linux-arm64: ## Cross-compile all targets for Linux arm64
	$(CARGO) build --release --target $(TARGET_LINUX_ARM64) -p rivex-ffi
	mkdir -p dist/linux-arm64/
	cp target/$(TARGET_LINUX_ARM64)/release/librivex_ffi.so dist/linux-arm64/

cross-macos-arm64: ## Cross-compile for macOS Apple Silicon
	$(CARGO) build --release --target $(TARGET_MACOS_ARM64) -p rivex-ffi
	mkdir -p dist/macos-arm64/
	cp target/$(TARGET_MACOS_ARM64)/release/librivex_ffi.dylib dist/macos-arm64/

cross-windows: ## Cross-compile for Windows amd64
	$(CARGO) build --release --target $(TARGET_WINDOWS_AMD64) -p rivex-ffi
	mkdir -p dist/windows-amd64/
	cp target/$(TARGET_WINDOWS_AMD64)/release/rivex_ffi.dll dist/windows-amd64/

cross-all: ## Cross-compile for all platforms
	$(MAKE) cross-linux-amd64 cross-linux-arm64 cross-macos-arm64 cross-windows

# ── Headers ───────────────────────────────────────────────────────────

headers: ## Generate C headers via cbindgen
	cbindgen --config cbindgen.toml --crate rivex-ffi --output include/rivex.h

# ── Docker ────────────────────────────────────────────────────────────

docker-build: ## Build multi-platform release via Docker
	docker buildx build --platform linux/amd64,linux/arm64 \
	  -t rivex/sdk:$(VERSION) \
	  -f docker/Dockerfile.release \
	  --output type=local,dest=dist/docker/ .

docker-release: ## Push multi-platform Docker image
	docker buildx build --platform linux/amd64,linux/arm64 \
	  -t rivex/sdk:$(VERSION) -t rivex/sdk:latest \
	  -f docker/Dockerfile.release --push .

# ── Testing ───────────────────────────────────────────────────────────

test: ## Run all Rust tests
	$(CARGO) test --workspace --release

test-python: ## Run Python tests
	cd ../python.rivex.vexarr.com && python -m pytest tests/ -x -q

test-go: ## Run Go SDK tests
	cd sdk/go && $(GO) test ./...

test-node: ## Run Node.js SDK tests
	cd sdk/node && $(NPM) test

# ── Distribution ──────────────────────────────────────────────────────

dist: build-all ## Build all release artifacts into dist/
	mkdir -p dist/
	cp target/release/librivex_ffi.* dist/ 2>/dev/null || true
	cp include/rivex.h dist/
	ls -lh dist/

release: ## Full release: test → build → package → checksum
	$(MAKE) test
	$(MAKE) dist
	cd dist && shasum -a 256 * > SHA256SUMS

# ── Cleanup ───────────────────────────────────────────────────────────

clean: ## Clean all build artifacts
	$(CARGO) clean
	rm -rf dist/
	rm -rf sdk/go/librivex_ffi.*
	rm -rf sdk/go/rivex.h
	rm -rf sdk/node/*.node
	rm -rf sdk/ruby/*.gem

# ── Lint ──────────────────────────────────────────────────────────────

lint: ## Lint Rust code
	$(CARGO) clippy --workspace -- -D warnings
	$(CARGO) fmt -- --check

# ── Docs ──────────────────────────────────────────────────────────────

docs: ## Build Rust docs
	$(CARGO) doc --workspace --no-deps
	echo "Open: target/doc/rivex_ffi/index.html"

# ── Help ──────────────────────────────────────────────────────────────

help: ## Show this help menu
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | sort | \
	  awk 'BEGIN {FS = ":.*?## "}; {printf "\033[36m%-20s\033[0m %s\n", $$1, $$2}'

.DEFAULT_GOAL := help
