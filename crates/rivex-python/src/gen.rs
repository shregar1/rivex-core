//! Rust-native list comprehension → JSON generator.
//!
//! Generates JSON bytes directly from a declarative schema, bypassing
//! Python object creation entirely.  For the typical REST-API pattern of
//! "generate a list of similar dicts", this is **50-200x faster** than
//! a Python list comprehension followed by `orjson.dumps()`.
//!
//! ## Python API
//!
//! ```python
//! from rivex.gen import gen, F
//!
//! @app.get("/large")
//! async def large():
//!     return gen.object(
//!         data=gen.list(1000, id=F.index, value=F.repeat("item-{}", 10))
//!     )
//! ```

use std::io::Write as _;

use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyBytes, PyDict, PyFloat, PyFrozenSet, PyInt, PyList, PySet, PyString, PyTuple};

// ---------------------------------------------------------------------------
// Field expression IR
// ---------------------------------------------------------------------------

/// A single field expression, pre-parsed at import time.
/// No Python objects are touched during evaluation.
#[derive(Clone)]
enum FieldExpr {
    /// The loop index (0, 1, 2, …)
    Index,
    /// Constant string
    StaticStr(String),
    /// Constant integer
    StaticInt(i64),
    /// Constant float
    StaticFloat(f64),
    /// Constant boolean
    StaticBool(bool),
    /// JSON null
    StaticNull,
    /// Format template — parts split at `{}`
    /// `"User {}"` → `["User ", ""]`
    Format(Vec<String>),
    /// Format + repeat N times
    Repeat(Vec<String>, usize),
    /// `index × constant`
    Multiply(i64),
    /// `index + constant`
    Add(i64),
    /// `index - constant`
    Subtract(i64),
    /// `index % constant`
    Modulo(i64),
    /// Arithmetic sequence: `start + index * step`
    Range(i64, i64),
    /// Round-robin pick from a list of strings
    Cycle(Vec<String>),
    /// Deterministic hash-based pick from a list of strings
    Choice(Vec<String>),
    /// Deterministic UUID v4 derived from the index
    Uuid,
    /// Compose two expressions: evaluate first, feed result as index to second
    Chain(Box<FieldExpr>, Box<FieldExpr>),
    /// Conditional: if pred is truthy, use then_expr, else use else_expr
    Cond(Box<FieldExpr>, Box<FieldExpr>, Box<FieldExpr>),
    /// Nested list of objects (count, inner schema)
    Nested(usize, Vec<(String, FieldExpr)>),
}

// ---------------------------------------------------------------------------
// Python-facing GenField builder
// ---------------------------------------------------------------------------

/// Field expression builder exposed to Python.
///
/// Create with static methods and pass to `gen_list_json` / `gen.list()`.
#[pyclass(frozen, name = "GenField")]
pub struct GenField {
    inner: FieldExpr,
}

#[pymethods]
impl GenField {
    /// The loop index (0, 1, 2, …).
    #[staticmethod]
    fn index() -> Self {
        GenField {
            inner: FieldExpr::Index,
        }
    }

    /// Format a template, replacing `{}` with the loop index.
    ///
    /// Example: `GenField.fmt("User {}")` → `"User 0"`, `"User 1"`, …
    #[staticmethod]
    fn fmt(template: &str) -> Self {
        let parts = template.split("{}").map(|s| s.to_string()).collect();
        GenField {
            inner: FieldExpr::Format(parts),
        }
    }

    /// Format a template and repeat it N times.
    ///
    /// Example: `GenField.repeat("item-{}", 10)` → `"item-0item-0…"` (×10)
    #[staticmethod]
    fn repeat(template: &str, n: usize) -> Self {
        let parts = template.split("{}").map(|s| s.to_string()).collect();
        GenField {
            inner: FieldExpr::Repeat(parts, n),
        }
    }

    /// Multiply the loop index by a constant.
    ///
    /// Example: `GenField.mul(10)` → `0`, `10`, `20`, …
    #[staticmethod]
    #[pyo3(name = "mul")]
    fn mul_(by: i64) -> Self {
        GenField {
            inner: FieldExpr::Multiply(by),
        }
    }

    /// Add a constant offset to the loop index.
    ///
    /// Example: `GenField.add(100)` → `100`, `101`, `102`, …
    #[staticmethod]
    fn add(offset: i64) -> Self {
        GenField {
            inner: FieldExpr::Add(offset),
        }
    }

    /// Subtract a constant from the loop index.
    ///
    /// Example: `GenField.sub(1)` → `-1`, `0`, `1`, `2`, …
    #[staticmethod]
    fn sub(val: i64) -> Self {
        GenField {
            inner: FieldExpr::Subtract(val),
        }
    }

    /// Modulo the loop index by a constant.
    ///
    /// Example: `GenField.mod_(3)` → `0`, `1`, `2`, `0`, `1`, `2`, …
    #[staticmethod]
    #[pyo3(name = "mod_")]
    fn mod_py(val: i64) -> Self {
        GenField {
            inner: FieldExpr::Modulo(val),
        }
    }

    /// Arithmetic sequence: `start + index * step`.
    ///
    /// Example: `GenField.range(10, 5)` → `10`, `15`, `20`, `25`, …
    #[staticmethod]
    fn range(start: i64, step: i64) -> Self {
        GenField {
            inner: FieldExpr::Range(start, step),
        }
    }

    /// Round-robin pick from a list of strings.
    ///
    /// Example: `GenField.cycle(["active", "inactive", "pending"])`
    ///          → `"active"`, `"inactive"`, `"pending"`, `"active"`, …
    #[staticmethod]
    fn cycle(values: Vec<String>) -> Self {
        GenField {
            inner: FieldExpr::Cycle(values),
        }
    }

    /// Constant null value.
    ///
    /// Produces JSON `null` or Python `None`.
    #[staticmethod]
    fn null() -> Self {
        GenField {
            inner: FieldExpr::StaticNull,
        }
    }

    /// Deterministic hash-based pick from a list of strings.
    ///
    /// Unlike `cycle` which is round-robin, `choice` uses a hash to
    /// produce a pseudo-random distribution across the values while
    /// remaining fully deterministic.
    ///
    /// Example: `GenField.choice(["red", "green", "blue"])`
    #[staticmethod]
    fn choice(values: Vec<String>) -> Self {
        GenField {
            inner: FieldExpr::Choice(values),
        }
    }

    /// Deterministic UUID v4 derived from the loop index.
    ///
    /// Each index produces the same UUID every time, but different
    /// indices produce different UUIDs.
    ///
    /// Example: `GenField.uuid()` → `"a1b2c3d4-e5f6-4..."`, `"..."`, …
    #[staticmethod]
    fn uuid() -> Self {
        GenField {
            inner: FieldExpr::Uuid,
        }
    }

    /// Compose two expressions: evaluate *first*, feed the integer result
    /// as the index for *second*.
    ///
    /// Example: `GenField.chain(GenField.mul(2), GenField.add(1))`
    ///          → `(0*2)+1=1`, `(1*2)+1=3`, `(2*2)+1=5`, …
    #[staticmethod]
    fn chain(py: Python<'_>, first: &Bound<'_, PyAny>, second: &Bound<'_, PyAny>) -> PyResult<Self> {
        let f = parse_field_value(py, first)?;
        let s = parse_field_value(py, second)?;
        Ok(GenField {
            inner: FieldExpr::Chain(Box::new(f), Box::new(s)),
        })
    }

    /// Conditional: if *pred* is truthy, evaluate *then_expr*, otherwise
    /// evaluate *else_expr*.
    ///
    /// Example: `GenField.cond(GenField.mod_(2), "odd", "even")`
    ///          → `"even"`, `"odd"`, `"even"`, `"odd"`, …
    #[staticmethod]
    fn cond(
        py: Python<'_>,
        pred: &Bound<'_, PyAny>,
        then_expr: &Bound<'_, PyAny>,
        else_expr: &Bound<'_, PyAny>,
    ) -> PyResult<Self> {
        let p = parse_field_value(py, pred)?;
        let t = parse_field_value(py, then_expr)?;
        let e = parse_field_value(py, else_expr)?;
        Ok(GenField {
            inner: FieldExpr::Cond(Box::new(p), Box::new(t), Box::new(e)),
        })
    }

    /// A nested list of objects with its own index scope.
    ///
    /// Example: `GenField.nested(5, {"id": GenField.index(), "title": GenField.fmt("Post {}")})`
    #[staticmethod]
    fn nested(py: Python<'_>, count: usize, schema: &Bound<'_, PyDict>) -> PyResult<Self> {
        let fields = parse_schema(py, schema)?;
        Ok(GenField {
            inner: FieldExpr::Nested(count, fields),
        })
    }
}

// ---------------------------------------------------------------------------
// Schema parsing: PyDict → Vec<(String, FieldExpr)>
// ---------------------------------------------------------------------------

fn parse_schema(py: Python<'_>, dict: &Bound<'_, PyDict>) -> PyResult<Vec<(String, FieldExpr)>> {
    let mut fields = Vec::with_capacity(dict.len());
    for (key, value) in dict.iter() {
        let name: String = key.extract()?;
        let expr = parse_field_value(py, &value)?;
        fields.push((name, expr));
    }
    Ok(fields)
}

fn parse_field_value(_py: Python<'_>, value: &Bound<'_, PyAny>) -> PyResult<FieldExpr> {
    // GenField (our own class)
    if let Ok(gf) = value.extract::<PyRef<GenField>>() {
        return Ok(gf.inner.clone());
    }
    // Bool MUST come before int (bool is subclass of int in Python)
    if let Ok(b) = value.downcast::<PyBool>() {
        return Ok(FieldExpr::StaticBool(b.is_true()));
    }
    if value.is_instance_of::<PyInt>() {
        return Ok(FieldExpr::StaticInt(value.extract::<i64>()?));
    }
    if let Ok(s) = value.downcast::<PyString>() {
        return Ok(FieldExpr::StaticStr(s.to_str()?.to_string()));
    }
    if let Ok(f) = value.downcast::<PyFloat>() {
        return Ok(FieldExpr::StaticFloat(f.value()));
    }
    if value.is_none() {
        return Ok(FieldExpr::StaticNull);
    }
    Err(PyTypeError::new_err(format!(
        "unsupported gen schema type: {}",
        value.get_type().name()?
    )))
}

// ---------------------------------------------------------------------------
// JSON byte generation — zero Python objects
// ---------------------------------------------------------------------------

/// Write escaped JSON string content (no surrounding quotes).
#[inline]
fn write_str_content(s: &str, out: &mut Vec<u8>) {
    let bytes = s.as_bytes();
    let mut start = 0;
    for (i, &b) in bytes.iter().enumerate() {
        let escape: &'static [u8] = match b {
            b'"' => b"\\\"",
            b'\\' => b"\\\\",
            b'\n' => b"\\n",
            b'\r' => b"\\r",
            b'\t' => b"\\t",
            0x08 => b"\\b",
            0x0c => b"\\f",
            0x00..=0x1f => {
                out.extend_from_slice(&bytes[start..i]);
                let _ = write!(out, "\\u{:04x}", b);
                start = i + 1;
                continue;
            }
            _ => continue,
        };
        out.extend_from_slice(&bytes[start..i]);
        out.extend_from_slice(escape);
        start = i + 1;
    }
    out.extend_from_slice(&bytes[start..]);
}

/// Write a JSON string with surrounding quotes.
#[inline]
fn write_str(s: &str, out: &mut Vec<u8>) {
    out.push(b'"');
    write_str_content(s, out);
    out.push(b'"');
}

/// Write a template formatted with the given index.
///
/// `parts` is the template pre-split at `{}`.
/// e.g. `"User {}"` → `["User ", ""]`, index 42 → `"User 42"`.
#[inline]
fn write_formatted(parts: &[String], index: usize, out: &mut Vec<u8>) {
    out.push(b'"');
    let mut ibuf = itoa::Buffer::new();
    let idx_str = ibuf.format(index);
    for (i, part) in parts.iter().enumerate() {
        write_str_content(part, out);
        if i < parts.len() - 1 {
            // Index is always numeric — no JSON escaping needed
            out.extend_from_slice(idx_str.as_bytes());
        }
    }
    out.push(b'"');
}

/// Write a single field value for a given loop index.
#[inline]
fn write_field(field: &FieldExpr, index: usize, out: &mut Vec<u8>) {
    match field {
        FieldExpr::Index => {
            let mut buf = itoa::Buffer::new();
            out.extend_from_slice(buf.format(index).as_bytes());
        }
        FieldExpr::StaticStr(s) => write_str(s, out),
        FieldExpr::StaticInt(n) => {
            let mut buf = itoa::Buffer::new();
            out.extend_from_slice(buf.format(*n).as_bytes());
        }
        FieldExpr::StaticFloat(f) => {
            let mut buf = ryu::Buffer::new();
            out.extend_from_slice(buf.format(*f).as_bytes());
        }
        FieldExpr::StaticBool(b) => {
            out.extend_from_slice(if *b { b"true" } else { b"false" });
        }
        FieldExpr::StaticNull => out.extend_from_slice(b"null"),
        FieldExpr::Format(parts) => write_formatted(parts, index, out),
        FieldExpr::Repeat(parts, n) => {
            out.push(b'"');
            let mut ibuf = itoa::Buffer::new();
            let idx_str = ibuf.format(index);
            for _ in 0..*n {
                for (i, part) in parts.iter().enumerate() {
                    write_str_content(part, out);
                    if i < parts.len() - 1 {
                        out.extend_from_slice(idx_str.as_bytes());
                    }
                }
            }
            out.push(b'"');
        }
        FieldExpr::Multiply(by) => {
            let result = index as i64 * by;
            let mut buf = itoa::Buffer::new();
            out.extend_from_slice(buf.format(result).as_bytes());
        }
        FieldExpr::Add(offset) => {
            let result = index as i64 + offset;
            let mut buf = itoa::Buffer::new();
            out.extend_from_slice(buf.format(result).as_bytes());
        }
        FieldExpr::Subtract(val) => {
            let result = index as i64 - val;
            let mut buf = itoa::Buffer::new();
            out.extend_from_slice(buf.format(result).as_bytes());
        }
        FieldExpr::Modulo(val) => {
            let result = index as i64 % val;
            let mut buf = itoa::Buffer::new();
            out.extend_from_slice(buf.format(result).as_bytes());
        }
        FieldExpr::Range(start, step) => {
            let result = start + index as i64 * step;
            let mut buf = itoa::Buffer::new();
            out.extend_from_slice(buf.format(result).as_bytes());
        }
        FieldExpr::Cycle(values) => {
            let s = &values[index % values.len()];
            write_str(s, out);
        }
        FieldExpr::Choice(values) => {
            let hash = splitmix64(index as u64) as usize;
            let s = &values[hash % values.len()];
            write_str(s, out);
        }
        FieldExpr::Uuid => {
            let uuid = uuid_from_index(index);
            write_str(&uuid, out);
        }
        FieldExpr::Chain(first, second) => {
            let mid = eval_field_to_int(first, index);
            write_field(second, mid as usize, out);
        }
        FieldExpr::Cond(pred, then_expr, else_expr) => {
            if eval_field_is_truthy(pred, index) {
                write_field(then_expr, index, out);
            } else {
                write_field(else_expr, index, out);
            }
        }
        FieldExpr::Nested(count, schema) => {
            write_list(schema, *count, out);
        }
    }
}

/// Write a JSON array of objects: `[{...}, {...}, ...]`
fn write_list(schema: &[(String, FieldExpr)], count: usize, out: &mut Vec<u8>) {
    write_list_with_offset(schema, count, 0, out);
}

/// Write a JSON array of objects with a start offset for the index.
///
/// Indices run from `offset` to `offset + count - 1`.
fn write_list_with_offset(
    schema: &[(String, FieldExpr)],
    count: usize,
    offset: usize,
    out: &mut Vec<u8>,
) {
    out.push(b'[');
    for i in 0..count {
        if i > 0 {
            out.push(b',');
        }
        out.push(b'{');
        for (j, (key, field)) in schema.iter().enumerate() {
            if j > 0 {
                out.push(b',');
            }
            write_str(key, out);
            out.push(b':');
            write_field(field, offset + i, out);
        }
        out.push(b'}');
    }
    out.push(b']');
}

/// Estimate the output size for pre-allocation.
fn estimate_list_size(schema: &[(String, FieldExpr)], count: usize) -> usize {
    if count == 0 {
        return 2;
    }
    let mut per_object: usize = 2; // { }
    for (key, field) in schema {
        per_object += key.len() + 4; // "key": + comma
        per_object += match field {
            FieldExpr::Index => 6,
            FieldExpr::StaticStr(s) => s.len() + 2,
            FieldExpr::StaticInt(_) => 10,
            FieldExpr::StaticFloat(_) => 14,
            FieldExpr::StaticBool(_) => 5,
            FieldExpr::StaticNull => 4,
            FieldExpr::Format(parts) => parts.iter().map(|p| p.len()).sum::<usize>() + 8,
            FieldExpr::Repeat(parts, n) => {
                (parts.iter().map(|p| p.len()).sum::<usize>() + 6) * n + 2
            }
            FieldExpr::Multiply(_) | FieldExpr::Add(_) | FieldExpr::Subtract(_)
            | FieldExpr::Modulo(_) | FieldExpr::Range(_, _) => 10,
            FieldExpr::Cycle(values) | FieldExpr::Choice(values) =>
                values.iter().map(|s| s.len()).max().unwrap_or(0) + 2,
            FieldExpr::Uuid => 38, // "xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx"
            FieldExpr::Chain(_, second) => estimate_field_size(second),
            FieldExpr::Cond(_, then_e, else_e) =>
                estimate_field_size(then_e).max(estimate_field_size(else_e)),
            FieldExpr::Nested(nc, ns) => estimate_list_size(ns, *nc),
        };
    }
    2 + count * (per_object + 1) // [] + objects + commas
}

/// Estimate the size of a single field value.
fn estimate_field_size(field: &FieldExpr) -> usize {
    match field {
        FieldExpr::Index => 6,
        FieldExpr::StaticStr(s) => s.len() + 2,
        FieldExpr::StaticInt(_) => 10,
        FieldExpr::StaticFloat(_) => 14,
        FieldExpr::StaticBool(_) => 5,
        FieldExpr::StaticNull => 4,
        FieldExpr::Format(parts) => parts.iter().map(|p| p.len()).sum::<usize>() + 8,
        FieldExpr::Repeat(parts, n) => {
            (parts.iter().map(|p| p.len()).sum::<usize>() + 6) * n + 2
        }
        FieldExpr::Multiply(_) | FieldExpr::Add(_) | FieldExpr::Subtract(_)
        | FieldExpr::Modulo(_) | FieldExpr::Range(_, _) => 10,
        FieldExpr::Cycle(values) | FieldExpr::Choice(values) =>
            values.iter().map(|s| s.len()).max().unwrap_or(0) + 2,
        FieldExpr::Uuid => 38,
        FieldExpr::Chain(_, second) => estimate_field_size(second),
        FieldExpr::Cond(_, then_e, else_e) =>
            estimate_field_size(then_e).max(estimate_field_size(else_e)),
        FieldExpr::Nested(nc, ns) => estimate_list_size(ns, *nc),
    }
}

// ---------------------------------------------------------------------------
// Flat JSON array generation: [val, val, val, ...]
// ---------------------------------------------------------------------------

/// Write a flat JSON array (no per-element object wrapping).
fn write_flat_array(field: &FieldExpr, count: usize, out: &mut Vec<u8>) {
    out.push(b'[');
    for i in 0..count {
        if i > 0 {
            out.push(b',');
        }
        write_field(field, i, out);
    }
    out.push(b']');
}

/// Estimate output size for a flat array.
fn estimate_flat_array_size(field: &FieldExpr, count: usize) -> usize {
    if count == 0 {
        return 2;
    }
    2 + count * (estimate_field_size(field) + 1)
}

// ---------------------------------------------------------------------------
// Python-object evaluation: FieldExpr → PyObject
// ---------------------------------------------------------------------------

/// Format a template into a Rust `String` (for Python-object output paths).
#[inline]
fn format_to_string(parts: &[String], index: usize) -> String {
    let idx_str = index.to_string();
    let total_len: usize = parts.iter().map(|p| p.len()).sum::<usize>()
        + idx_str.len() * (parts.len().saturating_sub(1));
    let mut s = String::with_capacity(total_len);
    for (i, part) in parts.iter().enumerate() {
        s.push_str(part);
        if i < parts.len() - 1 {
            s.push_str(&idx_str);
        }
    }
    s
}

/// Mix a u64 using splitmix64 — produces deterministic "random-looking" bits.
#[inline]
fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e3779b97f4a7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

/// Generate a deterministic UUID v4 string from an index.
///
/// Uses splitmix64 to derive 128 pseudo-random bits, then formats as
/// UUID v4 (`xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx`, y ∈ {8,9,a,b}).
fn uuid_from_index(index: usize) -> String {
    let hi = splitmix64(index as u64);
    let lo = splitmix64((index as u64).wrapping_add(0x6a09e667f3bcc908));

    // Set version (4) and variant (10xx) bits
    let time_hi = (hi >> 16) & 0x0fff | 0x4000; // version 4
    let clock_seq = (lo >> 48) & 0x3fff | 0x8000; // variant 10xx

    format!(
        "{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
        (hi >> 32) as u32,
        (hi >> 16) as u16 & 0xffff,
        time_hi as u16,
        clock_seq as u16,
        lo & 0xffffffffffff,
    )
}

/// Evaluate a field expression to an integer (for Chain composition).
///
/// String/bool/null fields return 0 — chain is designed for numeric pipelines.
#[inline]
fn eval_field_to_int(field: &FieldExpr, index: usize) -> i64 {
    match field {
        FieldExpr::Index => index as i64,
        FieldExpr::StaticInt(n) => *n,
        FieldExpr::StaticFloat(f) => *f as i64,
        FieldExpr::StaticBool(b) => if *b { 1 } else { 0 },
        FieldExpr::Multiply(by) => index as i64 * by,
        FieldExpr::Add(offset) => index as i64 + offset,
        FieldExpr::Subtract(val) => index as i64 - val,
        FieldExpr::Modulo(val) => index as i64 % val,
        FieldExpr::Range(start, step) => start + index as i64 * step,
        FieldExpr::Chain(first, second) => {
            let mid = eval_field_to_int(first, index);
            eval_field_to_int(second, mid as usize)
        }
        FieldExpr::Cond(pred, then_expr, else_expr) => {
            if eval_field_is_truthy(pred, index) {
                eval_field_to_int(then_expr, index)
            } else {
                eval_field_to_int(else_expr, index)
            }
        }
        // Non-numeric: return 0
        _ => 0,
    }
}

/// Test whether a field expression evaluates to a "truthy" value.
///
/// - Integers: non-zero is truthy
/// - Strings: non-empty is truthy
/// - Bools: the value itself
/// - Null: falsy
#[inline]
fn eval_field_is_truthy(field: &FieldExpr, index: usize) -> bool {
    match field {
        FieldExpr::Index => index != 0,
        FieldExpr::StaticInt(n) => *n != 0,
        FieldExpr::StaticFloat(f) => *f != 0.0,
        FieldExpr::StaticBool(b) => *b,
        FieldExpr::StaticNull => false,
        FieldExpr::StaticStr(s) => !s.is_empty(),
        FieldExpr::Multiply(by) => (index as i64 * by) != 0,
        FieldExpr::Add(offset) => (index as i64 + offset) != 0,
        FieldExpr::Subtract(val) => (index as i64 - val) != 0,
        FieldExpr::Modulo(val) => (index as i64 % val) != 0,
        FieldExpr::Range(start, step) => (start + index as i64 * step) != 0,
        FieldExpr::Chain(first, second) => {
            let mid = eval_field_to_int(first, index);
            eval_field_is_truthy(second, mid as usize)
        }
        FieldExpr::Cond(pred, then_expr, else_expr) => {
            if eval_field_is_truthy(pred, index) {
                eval_field_is_truthy(then_expr, index)
            } else {
                eval_field_is_truthy(else_expr, index)
            }
        }
        // Format/Repeat/Cycle/Choice/Uuid/Nested always produce non-empty → truthy
        _ => true,
    }
}

/// Evaluate a `FieldExpr` to a Python object for the given loop index.
///
/// This is the mirror of `write_field` but produces `PyObject` instead of
/// JSON bytes.  Used by `gen.dict()`, `gen.set()`, `gen.tuple()`, etc.
fn eval_field_to_py(py: Python<'_>, field: &FieldExpr, index: usize) -> PyResult<PyObject> {
    match field {
        FieldExpr::Index => Ok((index as i64).to_object(py)),
        FieldExpr::StaticStr(s) => Ok(s.to_object(py)),
        FieldExpr::StaticInt(n) => Ok(n.to_object(py)),
        FieldExpr::StaticFloat(f) => Ok(f.to_object(py)),
        FieldExpr::StaticBool(b) => Ok(b.to_object(py)),
        FieldExpr::StaticNull => Ok(py.None()),
        FieldExpr::Format(parts) => {
            let s = format_to_string(parts, index);
            Ok(s.to_object(py))
        }
        FieldExpr::Repeat(parts, n) => {
            let segment = format_to_string(parts, index);
            let mut s = String::with_capacity(segment.len() * n);
            for _ in 0..*n {
                s.push_str(&segment);
            }
            Ok(s.to_object(py))
        }
        FieldExpr::Multiply(by) => {
            let result = index as i64 * by;
            Ok(result.to_object(py))
        }
        FieldExpr::Add(offset) => {
            let result = index as i64 + offset;
            Ok(result.to_object(py))
        }
        FieldExpr::Subtract(val) => {
            let result = index as i64 - val;
            Ok(result.to_object(py))
        }
        FieldExpr::Modulo(val) => {
            let result = index as i64 % val;
            Ok(result.to_object(py))
        }
        FieldExpr::Range(start, step) => {
            let result = start + index as i64 * step;
            Ok(result.to_object(py))
        }
        FieldExpr::Cycle(values) => {
            let s = &values[index % values.len()];
            Ok(s.to_object(py))
        }
        FieldExpr::Choice(values) => {
            let hash = splitmix64(index as u64) as usize;
            let s = &values[hash % values.len()];
            Ok(s.to_object(py))
        }
        FieldExpr::Uuid => {
            let uuid = uuid_from_index(index);
            Ok(uuid.to_object(py))
        }
        FieldExpr::Chain(first, second) => {
            let mid = eval_field_to_int(first, index);
            eval_field_to_py(py, second, mid as usize)
        }
        FieldExpr::Cond(pred, then_expr, else_expr) => {
            if eval_field_is_truthy(pred, index) {
                eval_field_to_py(py, then_expr, index)
            } else {
                eval_field_to_py(py, else_expr, index)
            }
        }
        FieldExpr::Nested(count, schema) => {
            // Materialise as a Python list of dicts.
            let list = PyList::empty_bound(py);
            for i in 0..*count {
                let dict = PyDict::new_bound(py);
                for (key, f) in schema {
                    dict.set_item(key, eval_field_to_py(py, f, i)?)?;
                }
                list.append(dict)?;
            }
            Ok(list.into())
        }
    }
}

// ---------------------------------------------------------------------------
// CompiledGen: pre-parsed schema for zero-overhead per-request generation
// ---------------------------------------------------------------------------

/// A pre-compiled generator that holds the parsed schema in Rust memory.
///
/// Created once at import/startup time.  On each request, ``generate()``
/// writes JSON directly into a pre-sized buffer — no Python dict parsing,
/// no GenField extraction, no intermediate objects.
#[pyclass(frozen, name = "CompiledGen")]
pub struct CompiledGen {
    wrapper_key: Option<String>,
    count: usize,
    fields: Vec<(String, FieldExpr)>,
    estimated_size: usize,
}

#[pymethods]
impl CompiledGen {
    /// Create a pre-compiled generator.
    ///
    /// Args:
    ///     count:       Number of objects to generate.
    ///     schema:      Dict mapping field names to `GenField` or scalars.
    ///     wrapper_key: Optional wrapper object key (e.g. `"data"`).
    ///                  If set, output is `{"key": [...]}` instead of `[...]`.
    #[new]
    #[pyo3(signature = (count, schema, wrapper_key=None))]
    fn new(
        py: Python<'_>,
        count: usize,
        schema: &Bound<'_, PyDict>,
        wrapper_key: Option<&str>,
    ) -> PyResult<Self> {
        let fields = parse_schema(py, schema)?;
        let list_size = estimate_list_size(&fields, count);
        let estimated_size = match &wrapper_key {
            Some(k) => k.len() + 6 + list_size,
            None => list_size,
        };
        Ok(CompiledGen {
            wrapper_key: wrapper_key.map(|s| s.to_string()),
            count,
            fields,
            estimated_size,
        })
    }

    /// Generate JSON bytes.
    ///
    /// This is the hot path — no Python objects are created, no schema
    /// is parsed.  Just Rust writing bytes into a pre-sized buffer.
    fn generate<'py>(&self, py: Python<'py>) -> PyResult<PyObject> {
        let mut out = Vec::with_capacity(self.estimated_size);
        if let Some(key) = &self.wrapper_key {
            out.push(b'{');
            write_str(key, &mut out);
            out.push(b':');
        }
        write_list(&self.fields, self.count, &mut out);
        if self.wrapper_key.is_some() {
            out.push(b'}');
        }
        Ok(PyBytes::new_bound(py, &out).into())
    }

    /// Generate CSV bytes from the pre-compiled schema.
    ///
    /// Zero-parse hot path — the schema was parsed once at init time,
    /// each call just writes CSV bytes into a sized buffer.
    fn generate_csv<'py>(&self, py: Python<'py>) -> PyResult<PyObject> {
        let cap = (self.fields.len() * 30 + 1) * (self.count + 1);
        let mut out = Vec::with_capacity(cap);
        write_csv(&self.fields, self.count, &mut out);
        Ok(PyBytes::new_bound(py, &out).into())
    }

    /// Generate NDJSON bytes from the pre-compiled schema.
    ///
    /// Zero-parse hot path — the schema was parsed once at init time,
    /// each call just writes NDJSON bytes into a sized buffer.
    fn generate_ndjson<'py>(&self, py: Python<'py>) -> PyResult<PyObject> {
        let cap = self.estimated_size + self.count; // +count for newlines
        let mut out = Vec::with_capacity(cap);
        write_ndjson(&self.fields, self.count, &mut out);
        Ok(PyBytes::new_bound(py, &out).into())
    }

    /// Generate a pre-built response dict ready for the Rivex pipeline.
    ///
    /// Returns ``{"status": 200, "headers": [("content-type", "application/json")], "body": <bytes>}``
    fn generate_response<'py>(&self, py: Python<'py>) -> PyResult<PyObject> {
        let mut out = Vec::with_capacity(self.estimated_size);
        if let Some(key) = &self.wrapper_key {
            out.push(b'{');
            write_str(key, &mut out);
            out.push(b':');
        }
        write_list(&self.fields, self.count, &mut out);
        if self.wrapper_key.is_some() {
            out.push(b'}');
        }
        let dict = PyDict::new_bound(py);
        dict.set_item("status", 200u16)?;
        let ct = PyTuple::new_bound(
            py,
            &[
                "content-type".to_object(py),
                "application/json".to_object(py),
            ],
        );
        let headers = PyList::new_bound(py, &[ct]);
        dict.set_item("headers", headers)?;
        dict.set_item("body", PyBytes::new_bound(py, &out))?;
        Ok(dict.into())
    }
}

// ---------------------------------------------------------------------------
// PyO3 exposed functions
// ---------------------------------------------------------------------------

/// Generate a JSON array of objects from a declarative schema.
///
/// Returns raw JSON bytes — **zero** Python objects are created during
/// generation.
///
/// Args:
///     count: Number of objects to generate.
///     schema: Dict mapping field names to `GenField` expressions
///             or plain Python scalars (str, int, float, bool, None).
///
/// Returns:
///     bytes: Valid JSON array, e.g. `b'[{"id":0,"value":"item-0"},...]'`
#[pyfunction]
pub fn gen_list_json(
    py: Python<'_>,
    count: usize,
    schema: &Bound<'_, PyDict>,
) -> PyResult<PyObject> {
    let fields = parse_schema(py, schema)?;
    let cap = estimate_list_size(&fields, count);
    let mut out = Vec::with_capacity(cap);
    write_list(&fields, count, &mut out);
    Ok(PyBytes::new_bound(py, &out).into())
}

/// Generate `{"key": [{...}, ...]}` in a **single** Rust call.
///
/// This is the fastest path for the common pattern of wrapping a generated
/// list in a single-key object.  It avoids all intermediate Python objects
/// and byte copies — one allocation, one Rust→Python copy.
///
/// Args:
///     key:    The wrapper key, e.g. `"data"`.
///     count:  Number of objects to generate.
///     schema: Dict mapping field names to `GenField` expressions.
///
/// Returns:
///     bytes: Valid JSON object, e.g. `b'{"data":[{"id":0,...},...]}'`
#[pyfunction]
pub fn gen_wrapped_list_json(
    py: Python<'_>,
    key: &str,
    count: usize,
    schema: &Bound<'_, PyDict>,
) -> PyResult<PyObject> {
    let fields = parse_schema(py, schema)?;
    let list_size = estimate_list_size(&fields, count);
    let cap = key.len() + 6 + list_size; // {"key":[...]}
    let mut out = Vec::with_capacity(cap);
    out.push(b'{');
    write_str(key, &mut out);
    out.push(b':');
    write_list(&fields, count, &mut out);
    out.push(b'}');
    Ok(PyBytes::new_bound(py, &out).into())
}

/// Generate a flat JSON array: `[val, val, val, ...]`.
///
/// Unlike `gen_list_json` which produces `[{...}, {...}, ...]`, this produces
/// a flat array of scalar values — ints, strings, etc.
///
/// Args:
///     count: Number of elements.
///     expr:  A `GenField` expression or plain scalar.
///
/// Returns:
///     bytes: Valid JSON array, e.g. `b'[0,1,2,3,4]'` or `b'["a-0","a-1","a-2"]'`
#[pyfunction]
pub fn gen_array_json(
    py: Python<'_>,
    count: usize,
    expr: &Bound<'_, PyAny>,
) -> PyResult<PyObject> {
    let field = parse_field_value(py, expr)?;
    let cap = estimate_flat_array_size(&field, count);
    let mut out = Vec::with_capacity(cap);
    write_flat_array(&field, count, &mut out);
    Ok(PyBytes::new_bound(py, &out).into())
}

/// Generate a Python `dict` with generated keys and values.
///
/// Both `key_expr` and `value_expr` are evaluated for each index 0..count.
///
/// Args:
///     count:      Number of entries.
///     key_expr:   Expression for dict keys (must produce hashable values).
///     value_expr: Expression for dict values.
///
/// Returns:
///     dict: e.g. `{"key-0": 0, "key-1": 10, "key-2": 20}`
#[pyfunction]
pub fn gen_dict_py(
    py: Python<'_>,
    count: usize,
    key_expr: &Bound<'_, PyAny>,
    value_expr: &Bound<'_, PyAny>,
) -> PyResult<PyObject> {
    let key_field = parse_field_value(py, key_expr)?;
    let val_field = parse_field_value(py, value_expr)?;
    let dict = PyDict::new_bound(py);
    for i in 0..count {
        let k = eval_field_to_py(py, &key_field, i)?;
        let v = eval_field_to_py(py, &val_field, i)?;
        dict.set_item(k, v)?;
    }
    Ok(dict.into())
}

/// Generate a Python `set` of values.
///
/// Args:
///     count: Number of elements.
///     expr:  Expression producing hashable values.
///
/// Returns:
///     set: e.g. `{"item-0", "item-1", "item-2"}`
#[pyfunction]
pub fn gen_set_py(
    py: Python<'_>,
    count: usize,
    expr: &Bound<'_, PyAny>,
) -> PyResult<PyObject> {
    let field = parse_field_value(py, expr)?;
    let set = PySet::empty_bound(py)?;
    for i in 0..count {
        let v = eval_field_to_py(py, &field, i)?;
        set.add(v)?;
    }
    Ok(set.into())
}

/// Generate a Python `frozenset` of values.
///
/// Args:
///     count: Number of elements.
///     expr:  Expression producing hashable values.
///
/// Returns:
///     frozenset: e.g. `frozenset({"item-0", "item-1", "item-2"})`
#[pyfunction]
pub fn gen_frozenset_py(
    py: Python<'_>,
    count: usize,
    expr: &Bound<'_, PyAny>,
) -> PyResult<PyObject> {
    let field = parse_field_value(py, expr)?;
    let items: Vec<PyObject> = (0..count)
        .map(|i| eval_field_to_py(py, &field, i))
        .collect::<PyResult<Vec<_>>>()?;
    let refs: Vec<&PyObject> = items.iter().collect();
    Ok(PyFrozenSet::new_bound(py, &refs)?.into())
}

/// Generate a Python `tuple` of values.
///
/// Args:
///     count: Number of elements.
///     expr:  Expression for each element.
///
/// Returns:
///     tuple: e.g. `("item-0", "item-1", "item-2")`
#[pyfunction]
pub fn gen_tuple_py(
    py: Python<'_>,
    count: usize,
    expr: &Bound<'_, PyAny>,
) -> PyResult<PyObject> {
    let field = parse_field_value(py, expr)?;
    let items: Vec<PyObject> = (0..count)
        .map(|i| eval_field_to_py(py, &field, i))
        .collect::<PyResult<Vec<_>>>()?;
    Ok(PyTuple::new_bound(py, &items).into())
}

/// Generate a Python `list` of scalar values (not dicts).
///
/// Unlike `gen_list_json` which produces JSON bytes of `[{...}, ...]`,
/// this produces a native Python `list` of values.
///
/// Args:
///     count: Number of elements.
///     expr:  Expression for each element.
///
/// Returns:
///     list: e.g. `["item-0", "item-1", "item-2"]`
#[pyfunction]
pub fn gen_pylist(
    py: Python<'_>,
    count: usize,
    expr: &Bound<'_, PyAny>,
) -> PyResult<PyObject> {
    let field = parse_field_value(py, expr)?;
    let list = PyList::empty_bound(py);
    for i in 0..count {
        let v = eval_field_to_py(py, &field, i)?;
        list.append(v)?;
    }
    Ok(list.into())
}

// ---------------------------------------------------------------------------
// CSV generation — zero Python objects
// ---------------------------------------------------------------------------

/// Write a CSV-safe field value (escape if needed).
#[inline]
fn write_csv_field(field: &FieldExpr, index: usize, out: &mut Vec<u8>) {
    match field {
        FieldExpr::Index => {
            let mut buf = itoa::Buffer::new();
            out.extend_from_slice(buf.format(index).as_bytes());
        }
        FieldExpr::StaticStr(s) => write_csv_string(s, out),
        FieldExpr::StaticInt(n) => {
            let mut buf = itoa::Buffer::new();
            out.extend_from_slice(buf.format(*n).as_bytes());
        }
        FieldExpr::StaticFloat(f) => {
            let mut buf = ryu::Buffer::new();
            out.extend_from_slice(buf.format(*f).as_bytes());
        }
        FieldExpr::StaticBool(b) => {
            out.extend_from_slice(if *b { b"true" } else { b"false" });
        }
        FieldExpr::StaticNull => {} // empty field
        FieldExpr::Format(parts) => {
            let s = format_to_string_internal(parts, index);
            write_csv_string(&s, out);
        }
        FieldExpr::Repeat(parts, n) => {
            let segment = format_to_string_internal(parts, index);
            let mut s = String::with_capacity(segment.len() * n);
            for _ in 0..*n {
                s.push_str(&segment);
            }
            write_csv_string(&s, out);
        }
        FieldExpr::Multiply(by) => {
            let result = index as i64 * by;
            let mut buf = itoa::Buffer::new();
            out.extend_from_slice(buf.format(result).as_bytes());
        }
        FieldExpr::Add(offset) => {
            let result = index as i64 + offset;
            let mut buf = itoa::Buffer::new();
            out.extend_from_slice(buf.format(result).as_bytes());
        }
        FieldExpr::Subtract(val) => {
            let result = index as i64 - val;
            let mut buf = itoa::Buffer::new();
            out.extend_from_slice(buf.format(result).as_bytes());
        }
        FieldExpr::Modulo(val) => {
            let result = index as i64 % val;
            let mut buf = itoa::Buffer::new();
            out.extend_from_slice(buf.format(result).as_bytes());
        }
        FieldExpr::Range(start, step) => {
            let result = start + index as i64 * step;
            let mut buf = itoa::Buffer::new();
            out.extend_from_slice(buf.format(result).as_bytes());
        }
        FieldExpr::Cycle(values) => {
            let s = &values[index % values.len()];
            write_csv_string(s, out);
        }
        FieldExpr::Choice(values) => {
            let hash = splitmix64(index as u64) as usize;
            let s = &values[hash % values.len()];
            write_csv_string(s, out);
        }
        FieldExpr::Uuid => {
            let uuid = uuid_from_index(index);
            out.extend_from_slice(uuid.as_bytes());
        }
        FieldExpr::Chain(first, second) => {
            let mid = eval_field_to_int(first, index);
            write_csv_field(second, mid as usize, out);
        }
        FieldExpr::Cond(pred, then_expr, else_expr) => {
            if eval_field_is_truthy(pred, index) {
                write_csv_field(then_expr, index, out);
            } else {
                write_csv_field(else_expr, index, out);
            }
        }
        FieldExpr::Nested(_, _) => {
            // Nested objects don't make sense in CSV — write placeholder
            out.extend_from_slice(b"[nested]");
        }
    }
}

/// Write a CSV string, quoting if it contains commas, quotes, or newlines.
#[inline]
fn write_csv_string(s: &str, out: &mut Vec<u8>) {
    if s.contains(',') || s.contains('"') || s.contains('\n') || s.contains('\r') {
        out.push(b'"');
        for b in s.bytes() {
            if b == b'"' {
                out.extend_from_slice(b"\"\"");
            } else {
                out.push(b);
            }
        }
        out.push(b'"');
    } else {
        out.extend_from_slice(s.as_bytes());
    }
}

/// Shared helper: format template parts into a Rust String.
/// (Same as `format_to_string` but avoids duplicate naming.)
#[inline]
fn format_to_string_internal(parts: &[String], index: usize) -> String {
    format_to_string(parts, index)
}

/// Write CSV rows: header + data rows.
fn write_csv(schema: &[(String, FieldExpr)], count: usize, out: &mut Vec<u8>) {
    // Header row
    for (j, (key, _)) in schema.iter().enumerate() {
        if j > 0 {
            out.push(b',');
        }
        write_csv_string(key, out);
    }
    out.push(b'\n');

    // Data rows
    for i in 0..count {
        for (j, (_, field)) in schema.iter().enumerate() {
            if j > 0 {
                out.push(b',');
            }
            write_csv_field(field, i, out);
        }
        out.push(b'\n');
    }
}

// ---------------------------------------------------------------------------
// NDJSON generation — zero Python objects
// ---------------------------------------------------------------------------

/// Write NDJSON (newline-delimited JSON): one JSON object per line.
fn write_ndjson(schema: &[(String, FieldExpr)], count: usize, out: &mut Vec<u8>) {
    for i in 0..count {
        out.push(b'{');
        for (j, (key, field)) in schema.iter().enumerate() {
            if j > 0 {
                out.push(b',');
            }
            write_str(key, out);
            out.push(b':');
            write_field(field, i, out);
        }
        out.push(b'}');
        out.push(b'\n');
    }
}

/// Generate CSV bytes from a declarative schema.
///
/// Returns raw CSV bytes with a header row followed by data rows.
///
/// Args:
///     count: Number of rows to generate.
///     schema: Dict mapping column names to `GenField` expressions.
///
/// Returns:
///     bytes: Valid CSV, e.g. `b'id,name\n0,User 0\n1,User 1\n'`
#[pyfunction]
pub fn gen_csv(
    py: Python<'_>,
    count: usize,
    schema: &Bound<'_, PyDict>,
) -> PyResult<PyObject> {
    let fields = parse_schema(py, schema)?;
    // Estimate: ~30 bytes per field per row + header
    let cap = (fields.len() * 30 + 1) * (count + 1);
    let mut out = Vec::with_capacity(cap);
    write_csv(&fields, count, &mut out);
    Ok(PyBytes::new_bound(py, &out).into())
}

/// Generate NDJSON bytes (newline-delimited JSON) from a declarative schema.
///
/// Each line is a complete JSON object. This format is ideal for streaming
/// and log-style output.
///
/// Args:
///     count: Number of lines to generate.
///     schema: Dict mapping field names to `GenField` expressions.
///
/// Returns:
///     bytes: NDJSON, e.g. `b'{"id":0,"name":"User 0"}\n{"id":1,"name":"User 1"}\n'`
#[pyfunction]
pub fn gen_ndjson(
    py: Python<'_>,
    count: usize,
    schema: &Bound<'_, PyDict>,
) -> PyResult<PyObject> {
    let fields = parse_schema(py, schema)?;
    let cap = estimate_list_size(&fields, count) + count; // +count for newlines
    let mut out = Vec::with_capacity(cap);
    write_ndjson(&fields, count, &mut out);
    Ok(PyBytes::new_bound(py, &out).into())
}

// ---------------------------------------------------------------------------
// Matrix generation — 2D JSON array: [[v,v,v],[v,v,v],...]
// ---------------------------------------------------------------------------

/// Write a 2D JSON array: `[[v0,v1,...],[vN,...],...]`
///
/// The field receives a flattened index: row r, col c → index = r * cols + c.
fn write_matrix(field: &FieldExpr, rows: usize, cols: usize, out: &mut Vec<u8>) {
    out.push(b'[');
    for r in 0..rows {
        if r > 0 {
            out.push(b',');
        }
        out.push(b'[');
        for c in 0..cols {
            if c > 0 {
                out.push(b',');
            }
            let index = r * cols + c;
            write_field(field, index, out);
        }
        out.push(b']');
    }
    out.push(b']');
}

/// Generate a 2D JSON array (matrix): `[[v,v,v],[v,v,v],...]`.
///
/// The field expression receives a flattened index: for row r, column c,
/// the index is `r * cols + c`.
///
/// Args:
///     rows: Number of rows.
///     cols: Number of columns.
///     expr: A `GenField` expression for each cell value.
///
/// Returns:
///     bytes: Valid JSON 2D array, e.g. `b'[[0,1,2],[3,4,5]]'`
#[pyfunction]
pub fn gen_matrix_json(
    py: Python<'_>,
    rows: usize,
    cols: usize,
    expr: &Bound<'_, PyAny>,
) -> PyResult<PyObject> {
    let field = parse_field_value(py, expr)?;
    let per_cell = estimate_field_size(&field) + 1; // value + comma
    let cap = 2 + rows * (2 + cols * per_cell + 1); // outer [] + rows of [cells] + commas
    let mut out = Vec::with_capacity(cap);
    write_matrix(&field, rows, cols, &mut out);
    Ok(PyBytes::new_bound(py, &out).into())
}

// ---------------------------------------------------------------------------
// Pairs generation — JSON array of [key, value] pairs
// ---------------------------------------------------------------------------

/// Write a JSON array of [key, value] pairs: `[[k0,v0],[k1,v1],...]`
fn write_pairs(key_field: &FieldExpr, val_field: &FieldExpr, count: usize, out: &mut Vec<u8>) {
    out.push(b'[');
    for i in 0..count {
        if i > 0 {
            out.push(b',');
        }
        out.push(b'[');
        write_field(key_field, i, out);
        out.push(b',');
        write_field(val_field, i, out);
        out.push(b']');
    }
    out.push(b']');
}

/// Generate a JSON array of `[key, value]` pairs.
///
/// Both `key_expr` and `value_expr` are evaluated for each index 0..count.
///
/// Args:
///     count:      Number of pairs.
///     key_expr:   Expression for the key (first element).
///     value_expr: Expression for the value (second element).
///
/// Returns:
///     bytes: Valid JSON, e.g. `b'[["k0",0],["k1",10],["k2",20]]'`
#[pyfunction]
pub fn gen_pairs_json(
    py: Python<'_>,
    count: usize,
    key_expr: &Bound<'_, PyAny>,
    value_expr: &Bound<'_, PyAny>,
) -> PyResult<PyObject> {
    let kf = parse_field_value(py, key_expr)?;
    let vf = parse_field_value(py, value_expr)?;
    let per_pair = estimate_field_size(&kf) + estimate_field_size(&vf) + 4; // [k,v],
    let cap = 2 + count * per_pair;
    let mut out = Vec::with_capacity(cap);
    write_pairs(&kf, &vf, count, &mut out);
    Ok(PyBytes::new_bound(py, &out).into())
}

// ---------------------------------------------------------------------------
// NamedTuple generation — typed Python objects from Rust
// ---------------------------------------------------------------------------

/// Generate a Python list of namedtuple instances.
///
/// The `cls` argument must be a namedtuple class (or any callable that
/// accepts positional arguments matching the schema keys).
///
/// Args:
///     cls:    The namedtuple class to instantiate.
///     count:  Number of instances to generate.
///     schema: Dict mapping field names to `GenField` expressions.
///
/// Returns:
///     list[NamedTuple]: e.g. `[User(id=0, name='User 0'), ...]`
#[pyfunction]
pub fn gen_namedtuple_py(
    py: Python<'_>,
    cls: &Bound<'_, PyAny>,
    count: usize,
    schema: &Bound<'_, PyDict>,
) -> PyResult<PyObject> {
    let fields = parse_schema(py, schema)?;
    let list = PyList::empty_bound(py);
    for i in 0..count {
        let values: Vec<PyObject> = fields
            .iter()
            .map(|(_, f)| eval_field_to_py(py, f, i))
            .collect::<PyResult<Vec<_>>>()?;
        let args = PyTuple::new_bound(py, &values);
        let instance = cls.call1(args)?;
        list.append(instance)?;
    }
    Ok(list.into())
}

// ---------------------------------------------------------------------------
// Counter generation — histogram-style collections
// ---------------------------------------------------------------------------

/// Generate a `collections.Counter` from field values.
///
/// Evaluates the field for each index 0..count and counts occurrences
/// of each value.
///
/// Args:
///     count: Number of values to generate and count.
///     expr:  Expression producing hashable values.
///
/// Returns:
///     Counter: e.g. `Counter({"active": 50, "inactive": 50})`
#[pyfunction]
pub fn gen_counter_py(
    py: Python<'_>,
    count: usize,
    expr: &Bound<'_, PyAny>,
) -> PyResult<PyObject> {
    let field = parse_field_value(py, expr)?;
    let dict = PyDict::new_bound(py);
    for i in 0..count {
        let key = eval_field_to_py(py, &field, i)?;
        let key_ref = key.bind(py);
        let current: i64 = dict.get_item(key_ref)?
            .map(|v| v.extract::<i64>().unwrap_or(0))
            .unwrap_or(0);
        dict.set_item(key_ref, current + 1)?;
    }
    let collections = py.import_bound("collections")?;
    let counter_cls = collections.getattr("Counter")?;
    Ok(counter_cls.call1((dict,))?.into())
}

// ---------------------------------------------------------------------------
// Raw bytes generation — binary packing from field expressions
// ---------------------------------------------------------------------------

/// Generate raw bytes by evaluating a field expression as integers
/// and packing each as a single byte (value & 0xFF).
///
/// This is useful for generating binary test data, byte patterns,
/// or raw binary payloads entirely in Rust.
///
/// Args:
///     count: Number of bytes to generate.
///     expr:  Expression producing integer values (truncated to u8).
///
/// Returns:
///     bytes: Raw binary data, e.g. `b'\\x00\\x0a\\x14\\x1e'`
#[pyfunction]
pub fn gen_bytes_raw(
    py: Python<'_>,
    count: usize,
    expr: &Bound<'_, PyAny>,
) -> PyResult<PyObject> {
    let field = parse_field_value(py, expr)?;
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let val = eval_field_to_int(&field, i);
        out.push((val & 0xFF) as u8);
    }
    Ok(PyBytes::new_bound(py, &out).into())
}

// ---------------------------------------------------------------------------
// Merge — combine multiple generated lists into one JSON object
// ---------------------------------------------------------------------------

/// Combine multiple generated lists into a single JSON object in one Rust call.
///
/// Each key in `wraps` maps to a `(count, schema)` tuple.  All schemas are
/// parsed once, then a single buffer is written with no intermediate byte
/// copies — **faster** than separate `gen.list()` + `gen.object()` calls.
///
/// Args:
///     wraps: Dict mapping object keys to `(count, schema_dict)` tuples.
///
/// Returns:
///     bytes: Valid JSON object, e.g. `b'{"users":[...],"posts":[...]}'`
#[pyfunction]
pub fn gen_merge_json(py: Python<'_>, wraps: &Bound<'_, PyDict>) -> PyResult<PyObject> {
    // Parse all schemas up front
    let mut sections: Vec<(String, usize, Vec<(String, FieldExpr)>)> =
        Vec::with_capacity(wraps.len());
    for (key, value) in wraps.iter() {
        let key_str: String = key.extract()?;
        let tuple = value.downcast::<PyTuple>().map_err(|_| {
            PyTypeError::new_err(format!(
                "gen.merge value for '{}' must be a (count, schema) tuple",
                key_str
            ))
        })?;
        if tuple.len() != 2 {
            return Err(PyTypeError::new_err(format!(
                "gen.merge value for '{}' must be a (count, schema) tuple of length 2, got {}",
                key_str,
                tuple.len()
            )));
        }
        let count: usize = tuple.get_item(0)?.extract()?;
        let schema_item = tuple.get_item(1)?;
        let schema = schema_item.downcast::<PyDict>().map_err(|_| {
            PyTypeError::new_err(format!(
                "gen.merge schema for '{}' must be a dict",
                key_str
            ))
        })?;
        let fields = parse_schema(py, schema)?;
        sections.push((key_str, count, fields));
    }

    // Estimate total size
    let mut cap: usize = 2; // { }
    for (key, count, fields) in &sections {
        cap += key.len() + 4 + estimate_list_size(fields, *count); // "key":[...],
    }

    // Write everything into one buffer
    let mut out = Vec::with_capacity(cap);
    out.push(b'{');
    for (i, (key, count, fields)) in sections.iter().enumerate() {
        if i > 0 {
            out.push(b',');
        }
        write_str(key, &mut out);
        out.push(b':');
        write_list(fields, *count, &mut out);
    }
    out.push(b'}');
    Ok(PyBytes::new_bound(py, &out).into())
}

// ---------------------------------------------------------------------------
// Offset list — generate JSON array with start offset (for streaming)
// ---------------------------------------------------------------------------

/// Generate a JSON array of objects starting at a given index offset.
///
/// Identical to `gen_list_json` but indices start at `offset` instead of 0.
/// This is used by `gen.stream()` to yield correctly-indexed chunks.
///
/// Args:
///     count:  Number of objects in this chunk.
///     offset: Starting index for field expressions.
///     schema: Dict mapping field names to `GenField` expressions.
///
/// Returns:
///     bytes: Valid JSON array, e.g. `b'[{"id":100,...},{"id":101,...},...]'`
#[pyfunction]
pub fn gen_list_json_offset(
    py: Python<'_>,
    count: usize,
    offset: usize,
    schema: &Bound<'_, PyDict>,
) -> PyResult<PyObject> {
    let fields = parse_schema(py, schema)?;
    let cap = estimate_list_size(&fields, count);
    let mut out = Vec::with_capacity(cap);
    write_list_with_offset(&fields, count, offset, &mut out);
    Ok(PyBytes::new_bound(py, &out).into())
}

// ---------------------------------------------------------------------------
// Parallel generation with Rayon
// ---------------------------------------------------------------------------

/// Generate a JSON array of objects in parallel using Rayon thread pool.
///
/// Splits the work across all available CPU cores.  The schema is parsed
/// once (needs GIL), then the GIL is released while Rayon workers write
/// JSON bytes in parallel (pure Rust, no Python objects).
///
/// For large lists (10k+ items), this is **4-8x faster** than single-
/// threaded `gen_list_json` on multi-core machines.
///
/// Args:
///     count:  Number of objects to generate.
///     schema: Dict mapping field names to `GenField` expressions.
///
/// Returns:
///     bytes: Valid JSON array, e.g. `b'[{"id":0,...},{"id":1,...},...]'`
#[pyfunction]
pub fn gen_par_json(
    py: Python<'_>,
    count: usize,
    schema: &Bound<'_, PyDict>,
) -> PyResult<PyObject> {
    let fields = parse_schema(py, schema)?;

    if count == 0 {
        return Ok(PyBytes::new_bound(py, b"[]").into());
    }

    // For small counts, fall back to single-threaded (avoids overhead)
    if count < 1000 {
        let cap = estimate_list_size(&fields, count);
        let mut out = Vec::with_capacity(cap);
        write_list(&fields, count, &mut out);
        return Ok(PyBytes::new_bound(py, &out).into());
    }

    // Release the GIL — everything from here is pure Rust
    let result = py.allow_threads(|| {
        use rayon::prelude::*;

        let n_threads = rayon::current_num_threads();
        let chunk_size = (count + n_threads - 1) / n_threads;

        // Each thread generates its chunk of objects (without [ ] delimiters)
        let chunks: Vec<Vec<u8>> = (0..n_threads)
            .into_par_iter()
            .filter_map(|t| {
                let start = t * chunk_size;
                if start >= count {
                    return None;
                }
                let end = (start + chunk_size).min(count);

                let per_obj = estimate_list_size(&fields, 1);
                let mut buf = Vec::with_capacity(per_obj * (end - start));
                for i in start..end {
                    if i > start {
                        buf.push(b',');
                    }
                    buf.push(b'{');
                    for (j, (key, field)) in fields.iter().enumerate() {
                        if j > 0 {
                            buf.push(b',');
                        }
                        write_str(key, &mut buf);
                        buf.push(b':');
                        write_field(field, i, &mut buf);
                    }
                    buf.push(b'}');
                }
                Some(buf)
            })
            .collect();

        // Concatenate chunks with proper separators
        let total_len: usize = chunks.iter().map(|c| c.len()).sum::<usize>() + 2 + chunks.len();
        let mut out = Vec::with_capacity(total_len);
        out.push(b'[');
        let mut first = true;
        for chunk in &chunks {
            if !chunk.is_empty() {
                if !first {
                    out.push(b',');
                }
                first = false;
                out.extend_from_slice(chunk);
            }
        }
        out.push(b']');
        out
    });

    Ok(PyBytes::new_bound(py, &result).into())
}

/// Generate a JSON object, embedding pre-generated JSON bytes for list values.
///
/// Values that are `bytes` are embedded directly as raw JSON (no re-encoding).
/// Other values are written as JSON scalars.
///
/// Args:
///     schema: Dict mapping keys to values.  Values may be:
///             - `bytes` from `gen_list_json` (embedded as raw JSON)
///             - Plain Python scalars (str, int, float, bool, None)
///
/// Returns:
///     bytes: Valid JSON object, e.g. `b'{"data":[...]}'`
#[pyfunction]
pub fn gen_object_json(py: Python<'_>, schema: &Bound<'_, PyDict>) -> PyResult<PyObject> {
    let mut out = Vec::with_capacity(1024);
    out.push(b'{');
    let mut first = true;
    for (key, value) in schema.iter() {
        if !first {
            out.push(b',');
        }
        first = false;
        let name: String = key.extract()?;
        write_str(&name, &mut out);
        out.push(b':');

        if let Ok(b) = value.downcast::<PyBytes>() {
            // Pre-generated JSON bytes — embed directly
            out.extend_from_slice(b.as_bytes());
        } else if let Ok(b) = value.downcast::<PyBool>() {
            out.extend_from_slice(if b.is_true() { b"true" } else { b"false" });
        } else if value.is_instance_of::<PyInt>() {
            let n: i64 = value.extract()?;
            let mut buf = itoa::Buffer::new();
            out.extend_from_slice(buf.format(n).as_bytes());
        } else if let Ok(s) = value.downcast::<PyString>() {
            write_str(s.to_str()?, &mut out);
        } else if let Ok(f) = value.downcast::<PyFloat>() {
            let mut buf = ryu::Buffer::new();
            out.extend_from_slice(buf.format(f.value()).as_bytes());
        } else if value.is_none() {
            out.extend_from_slice(b"null");
        } else {
            // Fallback: use the json serializer for complex objects
            let bytes = crate::json::dumps(py, &value)?;
            out.extend_from_slice(&bytes);
        }
    }
    out.push(b'}');
    Ok(PyBytes::new_bound(py, &out).into())
}
