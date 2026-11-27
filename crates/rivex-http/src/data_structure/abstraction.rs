//! HTTP data-structure abstraction.

use crate::abstraction::HTTPTrait;

/// Umbrella trait for any HTTP data structure (`Request`,
/// `Response`, `HeaderMap`, `Cookie`, `Multipart`, etc.).
///
/// Extends [`HTTPTrait`] (the workspace-level HTTP umbrella)
/// and adds a finer-grained `data_structure_kind` so generic
/// code can distinguish between data structures under the
/// same HTTP umbrella.
pub trait HTTPDatastructureTrait: HTTPTrait {
    /// Identifies the data-structure kind
    /// (`"request"`, `"response"`, `"header"`, `"cookie"`,
    /// `"multipart"`, …).
    fn data_structure_kind(&self) -> &'static str;
}

/// Builder trait for HTTP data structures.
///
/// Each data structure has an associated `Builder` type that
/// implements this trait. Callers chain setter methods on the
/// builder, then call [`build`](Self::build) to produce the
/// final data structure.
pub trait DataStructureBuilderTrait: Sized {
    /// The data structure this builder produces.
    type Output: HTTPDatastructureTrait;
    /// Finalise the builder into the data structure.
    fn build(self) -> Self::Output;
}
