//! Extended serialization utilities -- JSON, MessagePack, YAML, TOML, CSV, XML.
//!
//! All CPU-bound operations release the GIL via `py.allow_threads`.
//! JSON parse/stringify convert between Python objects and `serde_json::Value`.
//! The remaining formats use JSON strings as an interchange representation
//! so Python can `json.loads()` / `json.dumps()` on either side.

use pyo3::prelude::*;
use pyo3::types::{PyBool, PyBytes, PyDict, PyList};

// ---------------------------------------------------------------------------
// Helpers: serde_json::Value <-> PyObject
// ---------------------------------------------------------------------------

/// Convert a `serde_json::Value` into a Python object (dict/list/str/int/float/bool/None).
fn value_to_py(py: Python<'_>, val: &serde_json::Value) -> PyResult<PyObject> {
    match val {
        serde_json::Value::Null => Ok(py.None()),
        serde_json::Value::Bool(b) => Ok(b.into_py(py)),
        serde_json::Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Ok(i.into_py(py))
            } else if let Some(f) = n.as_f64() {
                Ok(f.into_py(py))
            } else {
                Ok(py.None())
            }
        }
        serde_json::Value::String(s) => Ok(s.into_py(py)),
        serde_json::Value::Array(arr) => {
            let list = PyList::empty_bound(py);
            for v in arr {
                list.append(value_to_py(py, v)?)?;
            }
            Ok(list.into())
        }
        serde_json::Value::Object(map) => {
            let dict = PyDict::new_bound(py);
            for (k, v) in map {
                dict.set_item(k, value_to_py(py, v)?)?;
            }
            Ok(dict.into())
        }
    }
}

/// Convert a Python object into a `serde_json::Value`.
fn py_to_value(obj: &Bound<'_, pyo3::PyAny>) -> PyResult<serde_json::Value> {
    if obj.is_none() {
        Ok(serde_json::Value::Null)
    } else if let Ok(b) = obj.downcast::<PyBool>() {
        Ok(serde_json::Value::Bool(b.is_true()))
    } else if let Ok(i) = obj.extract::<i64>() {
        Ok(serde_json::json!(i))
    } else if let Ok(f) = obj.extract::<f64>() {
        Ok(serde_json::json!(f))
    } else if let Ok(s) = obj.extract::<String>() {
        Ok(serde_json::Value::String(s))
    } else if let Ok(list) = obj.downcast::<PyList>() {
        let arr: Vec<serde_json::Value> = list
            .iter()
            .map(|item| py_to_value(&item))
            .collect::<PyResult<_>>()?;
        Ok(serde_json::Value::Array(arr))
    } else if let Ok(dict) = obj.downcast::<PyDict>() {
        let mut map = serde_json::Map::new();
        for (k, v) in dict.iter() {
            let key = k.extract::<String>()?;
            map.insert(key, py_to_value(&v)?);
        }
        Ok(serde_json::Value::Object(map))
    } else {
        // Fallback: convert to string representation
        Ok(serde_json::Value::String(obj.str()?.to_string()))
    }
}

// ---------------------------------------------------------------------------
// JSON (using serde_json -- fast path)
// ---------------------------------------------------------------------------

/// Parse a JSON string into a Python dict/list/str/int/float/bool/None.
#[pyfunction]
#[pyo3(signature = (s))]
fn json_parse(py: Python<'_>, s: &str) -> PyResult<PyObject> {
    let val: serde_json::Value = serde_json::from_str(s)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
    value_to_py(py, &val)
}

/// Serialize a Python object to a compact JSON string.
#[pyfunction]
#[pyo3(signature = (obj))]
fn json_stringify(obj: &Bound<'_, pyo3::PyAny>) -> PyResult<String> {
    let val = py_to_value(obj)?;
    serde_json::to_string(&val)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
}

/// Serialize a Python object to a pretty-printed JSON string.
#[pyfunction]
#[pyo3(signature = (obj))]
fn json_stringify_pretty(obj: &Bound<'_, pyo3::PyAny>) -> PyResult<String> {
    let val = py_to_value(obj)?;
    serde_json::to_string_pretty(&val)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
}

// ---------------------------------------------------------------------------
// MessagePack
// ---------------------------------------------------------------------------

/// Encode a JSON string as MessagePack bytes.
///
/// Parses the JSON string to `serde_json::Value`, then serializes to msgpack.
#[pyfunction]
#[pyo3(signature = (json_str))]
fn msgpack_encode(py: Python<'_>, json_str: &str) -> PyResult<PyObject> {
    let json_str = json_str.to_string();
    let result = py.allow_threads(move || {
        let val: serde_json::Value = serde_json::from_str(&json_str)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        rmp_serde::to_vec(&val)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
    })?;
    Ok(PyBytes::new_bound(py, &result).into())
}

/// Decode MessagePack bytes to a JSON string.
#[pyfunction]
#[pyo3(signature = (data))]
fn msgpack_decode(py: Python<'_>, data: Vec<u8>) -> PyResult<String> {
    py.allow_threads(move || {
        let val: serde_json::Value = rmp_serde::from_slice(&data)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        serde_json::to_string(&val)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
    })
}

// ---------------------------------------------------------------------------
// YAML
// ---------------------------------------------------------------------------

/// Parse a YAML string and return the equivalent JSON string.
#[pyfunction]
#[pyo3(signature = (s))]
fn yaml_parse(py: Python<'_>, s: &str) -> PyResult<String> {
    let s = s.to_string();
    py.allow_threads(move || {
        let val: serde_json::Value = serde_yaml::from_str(&s)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        serde_json::to_string(&val)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
    })
}

/// Convert a JSON string to a YAML string.
#[pyfunction]
#[pyo3(signature = (json_str))]
fn yaml_dump(py: Python<'_>, json_str: &str) -> PyResult<String> {
    let json_str = json_str.to_string();
    py.allow_threads(move || {
        let val: serde_json::Value = serde_json::from_str(&json_str)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        serde_yaml::to_string(&val)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
    })
}

// ---------------------------------------------------------------------------
// TOML
// ---------------------------------------------------------------------------

/// Parse a TOML string and return the equivalent JSON string.
#[pyfunction]
#[pyo3(signature = (s))]
fn toml_parse(py: Python<'_>, s: &str) -> PyResult<String> {
    let s = s.to_string();
    py.allow_threads(move || {
        let val: serde_json::Value = toml::from_str(&s)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        serde_json::to_string(&val)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
    })
}

/// Convert a JSON string to a TOML string.
#[pyfunction]
#[pyo3(signature = (json_str))]
fn toml_dump(py: Python<'_>, json_str: &str) -> PyResult<String> {
    let json_str = json_str.to_string();
    py.allow_threads(move || {
        let val: serde_json::Value = serde_json::from_str(&json_str)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        toml::to_string(&val)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
    })
}

// ---------------------------------------------------------------------------
// CSV
// ---------------------------------------------------------------------------

/// Parse a CSV string into a list of rows (each row is a list of strings).
#[pyfunction]
#[pyo3(signature = (s))]
fn csv_parse(py: Python<'_>, s: &str) -> PyResult<Vec<Vec<String>>> {
    let s = s.to_string();
    py.allow_threads(move || {
        let mut reader = csv::ReaderBuilder::new()
            .has_headers(false)
            .from_reader(s.as_bytes());
        let mut rows = Vec::new();
        for result in reader.records() {
            let record = result
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
            rows.push(record.iter().map(|f| f.to_string()).collect());
        }
        Ok(rows)
    })
}

/// Parse a CSV string with headers into a JSON array of objects.
///
/// The first row is treated as column headers. Each subsequent row becomes
/// a JSON object mapping header names to cell values.
#[pyfunction]
#[pyo3(signature = (s))]
fn csv_parse_records(py: Python<'_>, s: &str) -> PyResult<String> {
    let s = s.to_string();
    py.allow_threads(move || {
        let mut reader = csv::ReaderBuilder::new()
            .has_headers(true)
            .from_reader(s.as_bytes());
        let headers: Vec<String> = reader
            .headers()
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?
            .iter()
            .map(|h| h.to_string())
            .collect();
        let mut records = Vec::new();
        for result in reader.records() {
            let record = result
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
            let mut map = serde_json::Map::new();
            for (i, field) in record.iter().enumerate() {
                if let Some(header) = headers.get(i) {
                    map.insert(
                        header.clone(),
                        serde_json::Value::String(field.to_string()),
                    );
                }
            }
            records.push(serde_json::Value::Object(map));
        }
        serde_json::to_string(&records)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
    })
}

/// Convert a list of rows (list of list of strings) to a CSV string.
#[pyfunction]
#[pyo3(signature = (rows))]
fn csv_dump(py: Python<'_>, rows: Vec<Vec<String>>) -> PyResult<String> {
    py.allow_threads(move || {
        let mut writer = csv::Writer::from_writer(Vec::new());
        for row in &rows {
            writer
                .write_record(row)
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        }
        writer
            .flush()
            .map_err(|e| pyo3::exceptions::PyIOError::new_err(e.to_string()))?;
        let data = writer
            .into_inner()
            .map_err(|e| pyo3::exceptions::PyIOError::new_err(e.to_string()))?;
        String::from_utf8(data)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
    })
}

// ---------------------------------------------------------------------------
// XML (simplified, using quick-xml + serde)
// ---------------------------------------------------------------------------

/// Parse an XML string and return a JSON string representation.
///
/// Uses `quick-xml`'s serde integration to deserialize XML into
/// `serde_json::Value` and then serializes to JSON.
#[pyfunction]
#[pyo3(signature = (s))]
fn xml_to_json(py: Python<'_>, s: &str) -> PyResult<String> {
    let s = s.to_string();
    py.allow_threads(move || {
        let val: serde_json::Value = quick_xml::de::from_str(&s)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        serde_json::to_string(&val)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
    })
}

/// Convert a JSON string to an XML string with the given root element name.
#[pyfunction]
#[pyo3(signature = (json_str, root))]
fn json_to_xml(py: Python<'_>, json_str: &str, root: &str) -> PyResult<String> {
    let json_str = json_str.to_string();
    let root = root.to_string();
    py.allow_threads(move || {
        let val: serde_json::Value = serde_json::from_str(&json_str)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        let mut buffer = String::new();
        buffer.push_str(&format!("<{}>", root));
        value_to_xml_inner(&val, &mut buffer);
        buffer.push_str(&format!("</{}>", root));
        Ok(buffer)
    })
}

/// Recursively convert a `serde_json::Value` to XML elements.
fn value_to_xml_inner(val: &serde_json::Value, buf: &mut String) {
    match val {
        serde_json::Value::Null => {}
        serde_json::Value::Bool(b) => buf.push_str(&b.to_string()),
        serde_json::Value::Number(n) => buf.push_str(&n.to_string()),
        serde_json::Value::String(s) => {
            // Escape XML special characters
            for ch in s.chars() {
                match ch {
                    '&' => buf.push_str("&amp;"),
                    '<' => buf.push_str("&lt;"),
                    '>' => buf.push_str("&gt;"),
                    '"' => buf.push_str("&quot;"),
                    '\'' => buf.push_str("&apos;"),
                    _ => buf.push(ch),
                }
            }
        }
        serde_json::Value::Array(arr) => {
            for item in arr {
                buf.push_str("<item>");
                value_to_xml_inner(item, buf);
                buf.push_str("</item>");
            }
        }
        serde_json::Value::Object(map) => {
            for (k, v) in map {
                buf.push_str(&format!("<{}>", k));
                value_to_xml_inner(v, buf);
                buf.push_str(&format!("</{}>", k));
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Module registration helper
// ---------------------------------------------------------------------------

/// Register all serde extension functions onto the parent PyModule.
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    // JSON
    m.add_function(wrap_pyfunction!(json_parse, m)?)?;
    m.add_function(wrap_pyfunction!(json_stringify, m)?)?;
    m.add_function(wrap_pyfunction!(json_stringify_pretty, m)?)?;
    // MessagePack
    m.add_function(wrap_pyfunction!(msgpack_encode, m)?)?;
    m.add_function(wrap_pyfunction!(msgpack_decode, m)?)?;
    // YAML
    m.add_function(wrap_pyfunction!(yaml_parse, m)?)?;
    m.add_function(wrap_pyfunction!(yaml_dump, m)?)?;
    // TOML
    m.add_function(wrap_pyfunction!(toml_parse, m)?)?;
    m.add_function(wrap_pyfunction!(toml_dump, m)?)?;
    // CSV
    m.add_function(wrap_pyfunction!(csv_parse, m)?)?;
    m.add_function(wrap_pyfunction!(csv_parse_records, m)?)?;
    m.add_function(wrap_pyfunction!(csv_dump, m)?)?;
    // XML
    m.add_function(wrap_pyfunction!(xml_to_json, m)?)?;
    m.add_function(wrap_pyfunction!(json_to_xml, m)?)?;
    Ok(())
}
