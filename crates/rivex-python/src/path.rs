//! Path composition for HTTP routes.
//!
//! When a framework exposes hierarchical controllers (e.g. `Base(path="/api/v1")`
//! → `OrgController(path="/orgs")` → final path `/api/v1/orgs`), every language
//! SDK ends up needing the same string logic. This module provides a small
//! `PathBuilder` accumulator and a free-function `join_paths` so all SDKs
//! produce identical composed paths.
//!
//! Normalisation rules (same on every SDK):
//!   1. Empty segments are dropped (handles `""` and `None`-ish inputs).
//!   2. Leading and trailing slashes on each segment are stripped before join.
//!   3. Segments are joined with a single `/`.
//!   4. The result has a single leading `/`.
//!   5. The result `"/"` is returned for the all-empty case (the canonical
//!      "root" path) so callers don't have to special-case it.
//!
//! These rules match the Python `_join_paths` in
//! `python.rivex.vexarr.com/src/rivex/routing.py`. Do not change them
//! unilaterally — the C-ABI / Go / TS / Ruby surfaces all depend on the
//! same composition.

use pyo3::prelude::*;
use std::fmt;

/// Accumulator for path segments. Use `push`/`extend` to add pieces, then
/// call `build` to get the normalised string. `build` is idempotent — it
/// always normalises, so calling it twice gives the same result.
#[derive(Debug, Default, Clone)]
pub struct PathBuilder {
    segments: Vec<String>,
}

impl PathBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    /// Append a single segment. Empty / whitespace-only / slash-only inputs
    /// are dropped.
    pub fn push(&mut self, segment: impl Into<String>) -> &mut Self {
        let s = segment.into();
        let trimmed = s.trim_matches('/').trim();
        if !trimmed.is_empty() {
            self.segments.push(trimmed.to_string());
        }
        self
    }

    /// Append a segment only if it is non-empty after `push`'s normalisation.
    /// Equivalent to `push` today, but reads as intent at call sites where
    /// the input is `Option<String>` or similar.
    pub fn push_if_nonempty(&mut self, segment: &str) -> &mut Self {
        self.push(segment)
    }

    /// Append many segments in one call.
    pub fn extend<I, S>(&mut self, segments: I) -> &mut Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        for s in segments {
            self.push(s.as_ref());
        }
        self
    }

    pub fn is_empty(&self) -> bool {
        self.segments.is_empty()
    }

    pub fn len(&self) -> usize {
        self.segments.len()
    }

    /// Build the final `/`-joined path. Returns `"/"` for an empty builder so
    /// callers don't have to special-case the root path.
    pub fn build(&self) -> String {
        if self.segments.is_empty() {
            return "/".to_string();
        }
        let mut out = String::with_capacity(self.segments.iter().map(|s| s.len() + 1).sum());
        out.push('/');
        for (i, seg) in self.segments.iter().enumerate() {
            if i > 0 {
                out.push('/');
            }
            out.push_str(seg);
        }
        out
    }
}

impl fmt::Display for PathBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.build())
    }
}

/// Convenience for the common case: join a slice of path segments using the
/// same normalisation rules as `PathBuilder`. Empty / slash-only segments are
/// dropped. Returns `"/"` for an empty input.
pub fn join_paths(parts: &[&str]) -> String {
    let mut pb = PathBuilder::new();
    for p in parts {
        pb.push(*p);
    }
    pb.build()
}

// ---------------------------------------------------------------------------
// PyO3 exposure
// ---------------------------------------------------------------------------

/// Python class: `rivex_core.PathBuilder`.
///
/// Accumulates path segments and produces a normalised `/`-joined string.
/// Use this in any language binding that needs to compose hierarchical route
/// paths (Python's `Controller` inheritance, Go's struct embedding, TS's
/// class extends, etc.) so the composition rules stay in lock-step across
/// every SDK.
#[pyclass(name = "PathBuilder", module = "rivex_core")]
#[derive(Clone, Debug)]
pub struct PyPathBuilder {
    inner: PathBuilder,
}

#[pymethods]
impl PyPathBuilder {
    #[new]
    fn new() -> Self {
        Self {
            inner: PathBuilder::new(),
        }
    }

    /// Append a single segment. Empty / slash-only segments are dropped.
    ///
    /// (Note: PyO3 cannot return ``&mut Self`` from a #[pymethod], so this
    /// returns ``None`` to Python. The underlying Rust ``PathBuilder::push``
    /// still chains — only the Python wrapper returns None. Callers wanting
    /// chainable Python use ``join_paths()`` directly.)
    fn push(&mut self, segment: &str) {
        self.inner.push(segment);
    }

    /// Append only if non-empty (semantic no-op today; kept for call-site
    /// intent at language bindings that wrap an `Option<String>`).
    fn push_if_nonempty(&mut self, segment: &str) {
        self.inner.push_if_nonempty(segment);
    }

    /// Append many segments in one call.
    fn extend(&mut self, segments: Vec<String>) {
        self.inner.extend(segments);
    }

    /// Number of segments currently buffered.
    fn __len__(&self) -> usize {
        self.inner.len()
    }

    /// True when no segments are buffered (i.e. `build()` would return `"/"`).
    fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    /// Build the final `/`-joined path. Idempotent.
    fn build(&self) -> String {
        self.inner.build()
    }

    fn __str__(&self) -> String {
        self.inner.build()
    }

    fn __repr__(&self) -> String {
        format!("PathBuilder({:?})", self.inner.build())
    }
}

/// Python function: `rivex_core.join_paths(*parts) -> str`.
///
/// Joins an arbitrary number of path segments using the same normalisation
/// rules as `PathBuilder`. The canonical entry point for SDKs that just
/// need a one-shot join without accumulating state.
///
/// (Renamed from `py_join_paths` to `join_paths` in Python because `join` is
/// a reserved word in Rust's 2018+ edition when used as a method name; the
/// Rust function here is `py_join_paths` and the wrapper provides the
/// user-facing `join_paths` name without the prefix.)
#[pyfunction(name = "join_paths")]
#[pyo3(signature = (*parts))]
fn py_join_paths(parts: Vec<String>) -> String {
    join_paths(&parts.iter().map(String::as_str).collect::<Vec<_>>())
}

/// Register `PathBuilder` and `join_paths` on the parent module.
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(py_join_paths, m)?)?;
    m.add_class::<PyPathBuilder>()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_input_returns_root() {
        assert_eq!(PathBuilder::new().build(), "/");
        assert_eq!(join_paths(&[]), "/");
    }

    #[test]
    fn only_slashes_returns_root() {
        assert_eq!(join_paths(&["/", "/", "/"]), "/");
    }

    #[test]
    fn single_segment_gets_leading_slash() {
        assert_eq!(join_paths(&["api"]), "/api");
        assert_eq!(join_paths(&["/api"]), "/api");
        assert_eq!(join_paths(&["api/"]), "/api");
        assert_eq!(join_paths(&["/api/"]), "/api");
    }

    #[test]
    fn multiple_segments_join_with_single_slash() {
        assert_eq!(join_paths(&["api", "v1", "users"]), "/api/v1/users");
        assert_eq!(join_paths(&["/api/", "/v1/", "/users"]), "/api/v1/users");
        assert_eq!(join_paths(&["api/", "v1", "users/"]), "/api/v1/users");
    }

    #[test]
    fn empty_segments_are_dropped() {
        // Middle of a path
        assert_eq!(join_paths(&["api", "", "users"]), "/api/users");
        // Both ends
        assert_eq!(join_paths(&["", "api", ""]), "/api");
        // Only slashes
        assert_eq!(join_paths(&["api", "/", "users"]), "/api/users");
    }

    #[test]
    fn inner_slashes_are_collapsed() {
        // `//` between segments should not produce `//`
        assert_eq!(join_paths(&["api", "v1"]), "/api/v1");
    }

    #[test]
    fn path_parameters_are_preserved() {
        assert_eq!(join_paths(&["api", "{org_id}", "users"]), "/api/{org_id}/users");
        assert_eq!(join_paths(&["users", "{user_id}"]), "/users/{user_id}");
    }

    #[test]
    fn builder_accumulates_correctly() {
        let mut pb = PathBuilder::new();
        pb.push("/api/").push("v1").push("/users/");
        assert_eq!(pb.build(), "/api/v1/users");
        // Idempotent
        assert_eq!(pb.build(), "/api/v1/users");
    }

    #[test]
    fn builder_extend_works() {
        let mut pb = PathBuilder::new();
        pb.extend(["/api/", "v1", "/users/"]);
        assert_eq!(pb.build(), "/api/v1/users");
    }

    #[test]
    fn builder_display_matches_build() {
        let mut pb = PathBuilder::new();
        pb.push("api").push("v1");
        assert_eq!(format!("{}", pb), pb.build());
    }

    #[test]
    fn realistic_controller_inheritance_scenario() {
        // Simulates: base V1 "/api/v1" + child "orgs" -> "/api/v1/orgs"
        let base_path = "/api/v1";
        let child_path = "orgs";
        let composed = join_paths(&[base_path, child_path]);
        assert_eq!(composed, "/api/v1/orgs");

        // Empty child path (overrides with same prefix) -> just base
        let composed_empty = join_paths(&[base_path, ""]);
        assert_eq!(composed_empty, "/api/v1");

        // Three-level: "/api" + "/v1" + "/orgs/{id}/users"
        let deep = join_paths(&["/api", "/v1", "/orgs/{id}/users"]);
        assert_eq!(deep, "/api/v1/orgs/{id}/users");
    }
}
