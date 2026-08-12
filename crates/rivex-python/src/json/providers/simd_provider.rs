//! SimdJsonProvider implementation.

use std::io::Write as _;

use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyDict, PyFloat, PyInt, PyList, PyString, PyTuple};
use simd_json::Node;
use simd_json::StaticNode;

use super::abstraction::JsonProviderTrait;

const MAX_DEPTH: usize = 256;

pub struct SimdJsonProvider;

impl SimdJsonProvider {
    pub fn new() -> Self {
        Self
    }
}

impl Default for SimdJsonProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl JsonProviderTrait for SimdJsonProvider {
    fn dumps(&self, py: Python<'_>, obj: &Bound<'_, PyAny>) -> PyResult<Vec<u8>> {
        let capacity = estimate_size(py, obj, 0);
        let mut out = Vec::with_capacity(capacity);
        write_value(py, obj, &mut out, 0)?;
        Ok(out)
    }

    fn loads(&self, py: Python<'_>, data: &[u8]) -> PyResult<PyObject> {
        let mut buf = data.to_vec();
        let tape = simd_json::to_tape(&mut buf).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let mut idx = 0;
        walk_tape(py, &tape.0, &mut idx)
    }
}

#[inline]
fn estimate_size(py: Python<'_>, obj: &Bound<'_, PyAny>, depth: usize) -> usize {
    if depth > 2 {
        return 64;
    }
    if let Ok(dict) = obj.downcast::<PyDict>() {
        let len = dict.len();
        if depth < 2 && len > 0 {
            let per_entry = dict
                .iter()
                .next()
                .map(|(_, v)| estimate_size(py, &v, depth + 1) + 16)
                .unwrap_or(32);
            2 + len * per_entry
        } else {
            2 + len * 32
        }
    } else if let Ok(list) = obj.downcast::<PyList>() {
        let len = list.len();
        if depth < 2 && len > 0 {
            let first = list.get_item(0).ok();
            let per_item = first
                .as_ref()
                .map(|v| estimate_size(py, v, depth + 1) + 1)
                .unwrap_or(16);
            2 + len * per_item
        } else {
            2 + len * 16
        }
    } else if obj.downcast::<PyString>().is_ok() {
        32
    } else {
        8
    }
}

fn write_value(
    py: Python<'_>,
    obj: &Bound<'_, PyAny>,
    out: &mut Vec<u8>,
    depth: usize,
) -> PyResult<()> {
    if depth > MAX_DEPTH {
        return Err(PyValueError::new_err(
            "exceeded maximum recursion depth while serialising",
        ));
    }

    if let Ok(dict) = obj.downcast::<PyDict>() {
        out.push(b'{');
        let mut first = true;
        for (k, v) in dict.iter() {
            if !first {
                out.push(b',');
            }
            first = false;
            let key = k
                .downcast::<PyString>()
                .map_err(|_| PyTypeError::new_err("JSON object keys must be strings"))?;
            write_string(key.to_str()?, out);
            out.push(b':');
            write_value(py, &v, out, depth + 1)?;
        }
        out.push(b'}');
        return Ok(());
    }

    if let Ok(s) = obj.downcast::<PyString>() {
        write_string(s.to_str()?, out);
        return Ok(());
    }

    if let Ok(list) = obj.downcast::<PyList>() {
        out.push(b'[');
        for (i, item) in list.iter().enumerate() {
            if i > 0 {
                out.push(b',');
            }
            write_value(py, &item, out, depth + 1)?;
        }
        out.push(b']');
        return Ok(());
    }

    if let Ok(b) = obj.downcast::<PyBool>() {
        out.extend_from_slice(if b.is_true() { b"true" } else { b"false" });
        return Ok(());
    }

    if obj.is_instance_of::<PyInt>() {
        if let Ok(n) = obj.extract::<i64>() {
            let mut buf = itoa::Buffer::new();
            out.extend_from_slice(buf.format(n).as_bytes());
        } else if let Ok(n) = obj.extract::<u64>() {
            let mut buf = itoa::Buffer::new();
            out.extend_from_slice(buf.format(n).as_bytes());
        } else {
            let s = obj.str()?;
            out.extend_from_slice(s.to_str()?.as_bytes());
        }
        return Ok(());
    }

    if let Ok(f) = obj.downcast::<PyFloat>() {
        let v = f.value();
        if v.is_nan() || v.is_infinite() {
            return Err(PyValueError::new_err(
                "JSON does not allow NaN or Infinity values",
            ));
        }
        let mut buf = ryu::Buffer::new();
        out.extend_from_slice(buf.format(v).as_bytes());
        return Ok(());
    }

    if obj.is_none() {
        out.extend_from_slice(b"null");
        return Ok(());
    }

    if let Ok(tup) = obj.downcast::<PyTuple>() {
        out.push(b'[');
        for (i, item) in tup.iter().enumerate() {
            if i > 0 {
                out.push(b',');
            }
            write_value(py, &item, out, depth + 1)?;
        }
        out.push(b']');
        return Ok(());
    }

    Err(PyTypeError::new_err(format!(
        "Object of type '{}' is not JSON serialisable",
        obj.get_type().name()?,
    )))
}

#[inline]
fn write_string(s: &str, out: &mut Vec<u8>) {
    out.push(b'"');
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
    out.push(b'"');
}

fn walk_tape(py: Python<'_>, nodes: &[Node<'_>], idx: &mut usize) -> PyResult<PyObject> {
    let node = nodes
        .get(*idx)
        .ok_or_else(|| PyValueError::new_err("unexpected end of JSON tape"))?;
    *idx += 1;

    match node {
        Node::Static(StaticNode::Null) => Ok(py.None()),
        Node::Static(StaticNode::Bool(b)) => Ok(b.to_object(py)),
        Node::Static(StaticNode::I64(i)) => Ok(i.to_object(py)),
        Node::Static(StaticNode::U64(u)) => Ok(u.to_object(py)),
        Node::Static(StaticNode::F64(f)) => Ok(f.to_object(py)),
        Node::String(s) => Ok(s.to_object(py)),
        Node::Array { len, .. } => {
            let list = PyList::empty_bound(py);
            for _ in 0..*len {
                let value = walk_tape(py, nodes, idx)?;
                list.append(value)?;
            }
            Ok(list.into())
        }
        Node::Object { len, .. } => {
            let dict = PyDict::new_bound(py);
            for _ in 0..*len {
                let key_node = nodes.get(*idx).ok_or_else(|| {
                    PyValueError::new_err("unexpected end of JSON tape (missing key)")
                })?;
                *idx += 1;
                let key = match key_node {
                    Node::String(s) => *s,
                    _ => return Err(PyValueError::new_err("JSON object key was not a string")),
                };
                let value = walk_tape(py, nodes, idx)?;
                dict.set_item(key, value)?;
            }
            Ok(dict.into())
        }
    }
}
