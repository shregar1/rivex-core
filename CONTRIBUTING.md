# Contributing to Rivex Core

Thank you for your interest in contributing to Rivex! This guide covers
the Rust core runtime — the crate workspace that powers the framework.

## Prerequisites

- **Rust** 1.75+ (install via [rustup](https://rustup.rs))
- **Python** 3.10+ (for building the PyO3 extension)
- **maturin** (`pip install maturin`)

## Repository Layout

```
crates/
  rivex-http/        # HTTP request/response primitives, compression, multipart
  rivex-routing/     # Radix-tree router (matchit)
  rivex-middleware/   # Middleware pipeline, CORS, compression, rate limiting
  rivex-openapi/     # OpenAPI 3.1 schema generation
  rivex-ws/          # WebSocket upgrade support
  rivex-server/      # Hyper-based HTTP server
  rivex-python/      # PyO3 bindings
```

## Getting Started

```bash
# Clone the repository
git clone https://github.com/rivex-dev/core.rivex.vexarr.com.git
cd core.rivex.vexarr.com

# Run all tests
cargo test --workspace

# Check formatting
cargo fmt --all --check

# Run linter
cargo clippy --workspace --all-targets -- -D warnings

# Build the Python extension (for integration testing)
python -m venv .venv
source .venv/bin/activate
pip install maturin
maturin develop --release
```

## Development Workflow

1. **Create a branch** from `main` for your change
2. **Write tests** before or alongside your code
3. **Run the full check suite** before pushing:
   ```bash
   cargo fmt --all --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   ```
4. **Open a pull request** targeting `main`

## Writing Tests

Every crate includes `#[cfg(test)]` modules in its source files. When adding
new functionality:

- Add unit tests in the same file as the implementation
- Use `#[tokio::test]` for async tests (middleware, pipeline, server)
- Keep test helpers local to the test module

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_my_feature() {
        // ...
    }
}
```

## Commit Messages

Use concise, descriptive commit messages:

```
fix(routing): handle trailing slashes in path matching
feat(middleware): add request timeout middleware
test(http): add multipart parsing edge case tests
```

## Versioning

This project uses [Semantic Versioning](https://semver.org/):

- **PATCH** (0.1.x): Bug fixes, documentation updates
- **MINOR** (0.x.0): New features, non-breaking API additions
- **MAJOR** (x.0.0): Breaking API changes

Version is set in the workspace `Cargo.toml` under `[workspace.package]`.
All crates share the same version. When bumping, update `Cargo.toml` and
add entries to `CHANGELOG.md`.

## Code Style

- Follow standard Rust formatting (`cargo fmt`)
- No `unwrap()` in library code — propagate errors with `?` or return `Result`
- Use `clippy` suggestions as guidance
- Document public API items with `///` doc comments
- Keep functions focused and small

## CI

GitHub Actions runs automatically on every push and PR:

| Check | Command |
|-------|---------|
| Format | `cargo fmt --all --check` |
| Lint | `cargo clippy --workspace --all-targets -- -D warnings` |
| Test | `cargo test --workspace` |
| Docs | `cargo doc --workspace --no-deps` |
| Wheel | `maturin build --release` |

All checks must pass before merging.
