use pyo3::prelude::*;
use pyo3::types::PyDict;
use rivex_extras::openapi::builder::{simple_operation, OpenAPIBuilder};
use rivex_extras::openapi::spec::{Operation, ResponseSpec};

#[pyclass(name = "OpenAPIBuilder")]
struct PyOpenAPIBuilder {
    inner: Option<OpenAPIBuilder>,
}

#[pymethods]
impl PyOpenAPIBuilder {
    #[new]
    #[pyo3(signature = (title, version))]
    fn new(title: &str, version: &str) -> Self {
        Self {
            inner: Some(OpenAPIBuilder::new(title, version)),
        }
    }

    #[pyo3(signature = (desc))]
    fn description<'slf>(mut slf: PyRefMut<'slf, Self>, desc: &str) -> PyRefMut<'slf, Self> {
        let builder = slf.inner.take().unwrap();
        slf.inner = Some(builder.description(desc));
        slf
    }

    #[pyo3(signature = (url, description=None))]
    fn server<'slf>(mut slf: PyRefMut<'slf, Self>, url: &str, description: Option<&str>) -> PyRefMut<'slf, Self> {
        let builder = slf.inner.take().unwrap();
        slf.inner = Some(builder.server(url, description));
        slf
    }

    #[pyo3(signature = (name, description=None))]
    fn tag<'slf>(mut slf: PyRefMut<'slf, Self>, name: &str, description: Option<&str>) -> PyRefMut<'slf, Self> {
        let builder = slf.inner.take().unwrap();
        slf.inner = Some(builder.tag(name, description));
        slf
    }

    #[pyo3(signature = (path, method, summary, description=None, operation_id=None, tags=None))]
    fn add_operation<'slf>(
        mut slf: PyRefMut<'slf, Self>,
        path: &str,
        method: &str,
        summary: &str,
        description: Option<&str>,
        operation_id: Option<&str>,
        tags: Option<Vec<String>>,
    ) -> PyRefMut<'slf, Self> {
        let op = Operation {
            summary: Some(summary.to_string()),
            description: description.map(|s| s.to_string()),
            operation_id: operation_id.map(|s| s.to_string()),
            tags: tags.unwrap_or_default(),
            parameters: Vec::new(),
            request_body: None,
            responses: {
                let mut r = indexmap::IndexMap::new();
                r.insert(
                    "200".to_string(),
                    ResponseSpec {
                        description: "Successful response".to_string(),
                        content: indexmap::IndexMap::new(),
                    },
                );
                r
            },
        };
        let builder = slf.inner.take().unwrap();
        slf.inner = Some(builder.path_operation(path, method, op));
        slf
    }

    #[pyo3(signature = (path, method, operation_dict))]
    fn add_operation_raw<'slf>(
        mut slf: PyRefMut<'slf, Self>,
        py: Python<'_>,
        path: &str,
        method: &str,
        operation_dict: &Bound<'_, PyDict>,
    ) -> PyResult<PyRefMut<'slf, Self>> {
        let json_bytes = crate::json::dumps(py, operation_dict.as_any())?;
        let op: Operation = serde_json::from_slice(&json_bytes)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        let builder = slf.inner.take().unwrap();
        slf.inner = Some(builder.path_operation(path, method, op));
        Ok(slf)
    }

    #[pyo3(signature = (name, schema_dict))]
    fn add_schema<'slf>(
        mut slf: PyRefMut<'slf, Self>,
        py: Python<'_>,
        name: &str,
        schema_dict: &Bound<'_, PyDict>,
    ) -> PyResult<PyRefMut<'slf, Self>> {
        let json_bytes = crate::json::dumps(py, schema_dict.as_any())?;
        let schema: serde_json::Value = serde_json::from_slice(&json_bytes)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        let builder = slf.inner.take().unwrap();
        slf.inner = Some(builder.component_schema(name, schema));
        Ok(slf)
    }

    fn build(&mut self, py: Python<'_>) -> PyResult<PyObject> {
        let spec = self.inner.take().unwrap().build();
        let json_bytes = serde_json::to_vec(&spec)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        crate::json::loads(py, &json_bytes)
    }

    fn build_json(&mut self) -> PyResult<String> {
        let spec = self.inner.take().unwrap().build();
        serde_json::to_string_pretty(&spec)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
    }
}

#[pyfunction]
fn openapi_simple_operation(py: Python<'_>, summary: &str) -> PyResult<PyObject> {
    let op = simple_operation(summary);
    let json = serde_json::to_value(&op)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
    crate::json::loads(py, &serde_json::to_vec(&json).unwrap())
}

#[pyfunction]
fn openapi_schema_string(py: Python<'_>) -> PyResult<PyObject> {
    crate::json::loads(py, br#"{"type": "string"}"#)
}

#[pyfunction]
fn openapi_schema_integer(py: Python<'_>) -> PyResult<PyObject> {
    crate::json::loads(py, br#"{"type": "integer"}"#)
}

#[pyfunction]
fn openapi_schema_number(py: Python<'_>) -> PyResult<PyObject> {
    crate::json::loads(py, br#"{"type": "number"}"#)
}

#[pyfunction]
fn openapi_schema_boolean(py: Python<'_>) -> PyResult<PyObject> {
    crate::json::loads(py, br#"{"type": "boolean"}"#)
}

#[pyfunction]
#[pyo3(signature = (items))]
fn openapi_schema_array(py: Python<'_>, items: &Bound<'_, PyDict>) -> PyResult<PyObject> {
    let items_json = crate::json::dumps(py, items.as_any())?;
    let items_val: serde_json::Value = serde_json::from_slice(&items_json)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
    let schema = rivex_extras::openapi::schema::array_schema(items_val);
    let out = serde_json::to_vec(&schema)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
    crate::json::loads(py, &out)
}

#[pyfunction]
#[pyo3(signature = (properties, required=None))]
fn openapi_schema_object<'py>(
    py: Python<'py>,
    properties: &Bound<'py, PyDict>,
    required: Option<Vec<String>>,
) -> PyResult<PyObject> {
    let mut props: Vec<(String, serde_json::Value)> = Vec::new();
    for (k, val) in properties.iter() {
        let key: String = k.extract()?;
        let val_json = crate::json::dumps(py, &val)?;
        let val_value: serde_json::Value = serde_json::from_slice(&val_json)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        props.push((key, val_value));
    }
    let prop_refs: Vec<(&str, serde_json::Value)> = props
        .iter()
        .map(|(k, v)| (k.as_str(), v.clone()))
        .collect();
    let required_refs: Vec<&str> = required
        .as_deref()
        .map(|r| r.iter().map(|s| s.as_str()).collect())
        .unwrap_or_default();
    let schema = rivex_extras::openapi::schema::object_schema(prop_refs, required_refs);
    let out = serde_json::to_vec(&schema)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
    crate::json::loads(py, &out)
}

#[pyfunction]
fn openapi_schema_ref(py: Python<'_>, ref_path: &str) -> PyResult<PyObject> {
    let schema = rivex_extras::openapi::schema::ref_schema(ref_path);
    let out = serde_json::to_vec(&schema)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
    crate::json::loads(py, &out)
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyOpenAPIBuilder>()?;
    m.add_function(wrap_pyfunction!(openapi_simple_operation, m)?)?;
    m.add_function(wrap_pyfunction!(openapi_schema_string, m)?)?;
    m.add_function(wrap_pyfunction!(openapi_schema_integer, m)?)?;
    m.add_function(wrap_pyfunction!(openapi_schema_number, m)?)?;
    m.add_function(wrap_pyfunction!(openapi_schema_boolean, m)?)?;
    m.add_function(wrap_pyfunction!(openapi_schema_array, m)?)?;
    m.add_function(wrap_pyfunction!(openapi_schema_object, m)?)?;
    m.add_function(wrap_pyfunction!(openapi_schema_ref, m)?)?;
    Ok(())
}
