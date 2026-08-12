//! SerdeExt PyO3 module functions and registration.

pub mod abstraction;
pub mod providers;

use pyo3::prelude::*;
use providers::standard_provider::StandardSerdeExtProvider;
use providers::abstraction::SerdeExtProviderTrait;

// ---------------------------------------------------------------------------
// JSON
// ---------------------------------------------------------------------------

#[pyfunction]
#[pyo3(signature = (s))]
pub fn json_parse(py: Python<'_>, s: &str) -> PyResult<PyObject> {
    let provider = StandardSerdeExtProvider::new();
    provider.json_parse(py, s)
}

#[pyfunction]
#[pyo3(signature = (obj))]
pub fn json_stringify(obj: &Bound<'_, pyo3::PyAny>) -> PyResult<String> {
    let provider = StandardSerdeExtProvider::new();
    provider.json_stringify(obj)
}

#[pyfunction]
#[pyo3(signature = (obj))]
pub fn json_stringify_pretty(obj: &Bound<'_, pyo3::PyAny>) -> PyResult<String> {
    let provider = StandardSerdeExtProvider::new();
    provider.json_stringify_pretty(obj)
}

// ---------------------------------------------------------------------------
// MessagePack
// ---------------------------------------------------------------------------

#[pyfunction]
#[pyo3(signature = (json_str))]
pub fn msgpack_encode(py: Python<'_>, json_str: &str) -> PyResult<PyObject> {
    let provider = StandardSerdeExtProvider::new();
    provider.msgpack_encode(py, json_str)
}

#[pyfunction]
#[pyo3(signature = (data))]
pub fn msgpack_decode(py: Python<'_>, data: Vec<u8>) -> PyResult<String> {
    let provider = StandardSerdeExtProvider::new();
    provider.msgpack_decode(py, data)
}

// ---------------------------------------------------------------------------
// YAML
// ---------------------------------------------------------------------------

#[pyfunction]
#[pyo3(signature = (s))]
pub fn yaml_parse(py: Python<'_>, s: &str) -> PyResult<String> {
    let provider = StandardSerdeExtProvider::new();
    provider.yaml_parse(py, s)
}

#[pyfunction]
#[pyo3(signature = (json_str))]
pub fn yaml_dump(py: Python<'_>, json_str: &str) -> PyResult<String> {
    let provider = StandardSerdeExtProvider::new();
    provider.yaml_dump(py, json_str)
}

// ---------------------------------------------------------------------------
// TOML
// ---------------------------------------------------------------------------

#[pyfunction]
#[pyo3(signature = (s))]
pub fn toml_parse(py: Python<'_>, s: &str) -> PyResult<String> {
    let provider = StandardSerdeExtProvider::new();
    provider.toml_parse(py, s)
}

#[pyfunction]
#[pyo3(signature = (json_str))]
pub fn toml_dump(py: Python<'_>, json_str: &str) -> PyResult<String> {
    let provider = StandardSerdeExtProvider::new();
    provider.toml_dump(py, json_str)
}

// ---------------------------------------------------------------------------
// CSV
// ---------------------------------------------------------------------------

#[pyfunction]
#[pyo3(signature = (s))]
pub fn csv_parse(py: Python<'_>, s: &str) -> PyResult<Vec<Vec<String>>> {
    let provider = StandardSerdeExtProvider::new();
    provider.csv_parse(py, s)
}

#[pyfunction]
#[pyo3(signature = (s))]
pub fn csv_parse_records(py: Python<'_>, s: &str) -> PyResult<String> {
    let provider = StandardSerdeExtProvider::new();
    provider.csv_parse_records(py, s)
}

#[pyfunction]
#[pyo3(signature = (rows))]
pub fn csv_dump(py: Python<'_>, rows: Vec<Vec<String>>) -> PyResult<String> {
    let provider = StandardSerdeExtProvider::new();
    provider.csv_dump(py, rows)
}

// ---------------------------------------------------------------------------
// XML
// ---------------------------------------------------------------------------

#[pyfunction]
#[pyo3(signature = (s))]
pub fn xml_to_json(py: Python<'_>, s: &str) -> PyResult<String> {
    let provider = StandardSerdeExtProvider::new();
    provider.xml_to_json(py, s)
}

#[pyfunction]
#[pyo3(signature = (json_str, root))]
pub fn json_to_xml(py: Python<'_>, json_str: &str, root: &str) -> PyResult<String> {
    let provider = StandardSerdeExtProvider::new();
    provider.json_to_xml(py, json_str, root)
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(json_parse, m)?)?;
    m.add_function(wrap_pyfunction!(json_stringify, m)?)?;
    m.add_function(wrap_pyfunction!(json_stringify_pretty, m)?)?;
    m.add_function(wrap_pyfunction!(msgpack_encode, m)?)?;
    m.add_function(wrap_pyfunction!(msgpack_decode, m)?)?;
    m.add_function(wrap_pyfunction!(yaml_parse, m)?)?;
    m.add_function(wrap_pyfunction!(yaml_dump, m)?)?;
    m.add_function(wrap_pyfunction!(toml_parse, m)?)?;
    m.add_function(wrap_pyfunction!(toml_dump, m)?)?;
    m.add_function(wrap_pyfunction!(csv_parse, m)?)?;
    m.add_function(wrap_pyfunction!(csv_parse_records, m)?)?;
    m.add_function(wrap_pyfunction!(csv_dump, m)?)?;
    m.add_function(wrap_pyfunction!(xml_to_json, m)?)?;
    m.add_function(wrap_pyfunction!(json_to_xml, m)?)?;
    Ok(())
}
