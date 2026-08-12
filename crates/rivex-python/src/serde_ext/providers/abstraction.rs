//! SerdeExt provider traits definition.

use pyo3::prelude::*;

/// Trait defining the contract for format-specific serialization / deserialization (JSON, MsgPack, YAML, TOML, CSV, XML).
pub trait SerdeExtProviderTrait: Send + Sync {
    fn json_parse(&self, py: Python<'_>, s: &str) -> PyResult<PyObject>;
    fn json_stringify(&self, obj: &Bound<'_, PyAny>) -> PyResult<String>;
    fn json_stringify_pretty(&self, obj: &Bound<'_, PyAny>) -> PyResult<String>;
    fn msgpack_encode(&self, py: Python<'_>, json_str: &str) -> PyResult<PyObject>;
    fn msgpack_decode(&self, py: Python<'_>, data: Vec<u8>) -> PyResult<String>;
    fn yaml_parse(&self, py: Python<'_>, s: &str) -> PyResult<String>;
    fn yaml_dump(&self, py: Python<'_>, json_str: &str) -> PyResult<String>;
    fn toml_parse(&self, py: Python<'_>, s: &str) -> PyResult<String>;
    fn toml_dump(&self, py: Python<'_>, json_str: &str) -> PyResult<String>;
    fn csv_parse(&self, py: Python<'_>, s: &str) -> PyResult<Vec<Vec<String>>>;
    fn csv_parse_records(&self, py: Python<'_>, s: &str) -> PyResult<String>;
    fn csv_dump(&self, py: Python<'_>, rows: Vec<Vec<String>>) -> PyResult<String>;
    fn xml_to_json(&self, py: Python<'_>, s: &str) -> PyResult<String>;
    fn json_to_xml(&self, py: Python<'_>, json_str: &str, root: &str) -> PyResult<String>;
}
