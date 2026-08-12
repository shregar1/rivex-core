//! Standard SerdeExtProvider implementation.

use pyo3::prelude::*;
use pyo3::types::{PyBool, PyBytes, PyDict, PyList};

use super::abstraction::SerdeExtProviderTrait;

pub struct StandardSerdeExtProvider;

impl StandardSerdeExtProvider {
    pub fn new() -> Self {
        Self
    }
}

impl Default for StandardSerdeExtProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl SerdeExtProviderTrait for StandardSerdeExtProvider {
    fn json_parse(&self, py: Python<'_>, s: &str) -> PyResult<PyObject> {
        let val: serde_json::Value = serde_json::from_str(s)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        value_to_py(py, &val)
    }

    fn json_stringify(&self, obj: &Bound<'_, PyAny>) -> PyResult<String> {
        let val = py_to_value(obj)?;
        serde_json::to_string(&val)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
    }

    fn json_stringify_pretty(&self, obj: &Bound<'_, PyAny>) -> PyResult<String> {
        let val = py_to_value(obj)?;
        serde_json::to_string_pretty(&val)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
    }

    fn msgpack_encode(&self, py: Python<'_>, json_str: &str) -> PyResult<PyObject> {
        let json_str = json_str.to_string();
        let result = py.allow_threads(move || {
            let val: serde_json::Value = serde_json::from_str(&json_str)
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
            rmp_serde::to_vec(&val)
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
        })?;
        Ok(PyBytes::new_bound(py, &result).into())
    }

    fn msgpack_decode(&self, py: Python<'_>, data: Vec<u8>) -> PyResult<String> {
        py.allow_threads(move || {
            let val: serde_json::Value = rmp_serde::from_slice(&data)
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
            serde_json::to_string(&val)
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
        })
    }

    fn yaml_parse(&self, py: Python<'_>, s: &str) -> PyResult<String> {
        let s = s.to_string();
        py.allow_threads(move || {
            let val: serde_yaml::Value = serde_yaml::from_str(&s)
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
            serde_json::to_string(&val)
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
        })
    }

    fn yaml_dump(&self, py: Python<'_>, json_str: &str) -> PyResult<String> {
        let json_str = json_str.to_string();
        py.allow_threads(move || {
            let val: serde_json::Value = serde_json::from_str(&json_str)
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
            serde_yaml::to_string(&val)
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
        })
    }

    fn toml_parse(&self, py: Python<'_>, s: &str) -> PyResult<String> {
        let s = s.to_string();
        py.allow_threads(move || {
            let val: serde_json::Value = toml::from_str(&s)
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
            serde_json::to_string(&val)
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
        })
    }

    fn toml_dump(&self, py: Python<'_>, json_str: &str) -> PyResult<String> {
        let json_str = json_str.to_string();
        py.allow_threads(move || {
            let val: serde_json::Value = serde_json::from_str(&json_str)
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
            toml::to_string(&val)
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
        })
    }

    fn csv_parse(&self, py: Python<'_>, s: &str) -> PyResult<Vec<Vec<String>>> {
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

    fn csv_parse_records(&self, py: Python<'_>, s: &str) -> PyResult<String> {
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

    fn csv_dump(&self, py: Python<'_>, rows: Vec<Vec<String>>) -> PyResult<String> {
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

    fn xml_to_json(&self, py: Python<'_>, s: &str) -> PyResult<String> {
        let s = s.to_string();
        py.allow_threads(move || {
            let val: serde_json::Value = quick_xml::de::from_str(&s)
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
            serde_json::to_string(&val)
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
        })
    }

    fn json_to_xml(&self, py: Python<'_>, json_str: &str, root: &str) -> PyResult<String> {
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
}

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
        Ok(serde_json::Value::String(obj.str()?.to_string()))
    }
}

fn value_to_xml_inner(val: &serde_json::Value, buf: &mut String) {
    match val {
        serde_json::Value::Null => {}
        serde_json::Value::Bool(b) => buf.push_str(&b.to_string()),
        serde_json::Value::Number(n) => buf.push_str(&n.to_string()),
        serde_json::Value::String(s) => {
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
