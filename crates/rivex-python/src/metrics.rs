use pyo3::prelude::*;
use pyo3::Bound;

// Re-export the rivex-http metrics types
use rivex_http::metrics::*;

#[pyclass]
pub struct PyCounter {
    inner: std::sync::Arc<Counter>,
}

#[pymethods]
impl PyCounter {
    #[new]
    #[pyo3(signature = (name, description="", labels=None))]
    fn new(name: &str, description: &str, labels: Option<Vec<String>>) -> Self {
        Self {
            inner: Counter::new(name, description, labels.unwrap_or_default()).into(),
        }
    }

    #[pyo3(signature = (amount, labels=None))]
    fn inc(&self, amount: f64, labels: Option<Vec<String>>) {
        let vals: Vec<&str> = labels.as_deref().unwrap_or_default().iter().map(|s| s.as_str()).collect();
        self.inner.inc(amount, &vals);
    }

    fn collect(&self) -> String { self.inner.collect() }
}

#[pyclass]
pub struct PyGauge {
    inner: std::sync::Arc<Gauge>,
}

#[pymethods]
impl PyGauge {
    #[new]
    #[pyo3(signature = (name, description=""))]
    fn new(name: &str, description: &str) -> Self {
        Self {
            inner: Gauge::new(name, description).into(),
        }
    }

    fn set(&self, value: f64) { self.inner.set(value); }
    fn inc(&self, amount: f64) { self.inner.inc(amount); }
    fn dec(&self, amount: f64) { self.inner.dec(amount); }
    fn collect(&self) -> String { self.inner.collect() }
}

#[pyclass]
pub struct PyHistogram {
    inner: std::sync::Arc<Histogram>,
}

#[pymethods]
impl PyHistogram {
    #[new]
    #[pyo3(signature = (name, description="", buckets=None, labels=None))]
    fn new(name: &str, description: &str, buckets: Option<Vec<f64>>, labels: Option<Vec<String>>) -> Self {
        Self {
            inner: Histogram::new(name, description, buckets.as_deref(), labels.unwrap_or_default()).into(),
        }
    }

    #[pyo3(signature = (value, labels=None))]
    fn observe(&self, value: f64, labels: Option<Vec<String>>) {
        let vals: Vec<&str> = labels.as_deref().unwrap_or_default().iter().map(|s| s.as_str()).collect();
        self.inner.observe(value, &vals);
    }

    fn collect(&self) -> String { self.inner.collect() }
}

#[pyclass]
pub struct PyMetricsRegistry {
    inner: MetricsRegistry,
}

#[pymethods]
impl PyMetricsRegistry {
    #[new]
    fn new() -> Self {
        Self { inner: MetricsRegistry::new() }
    }

    #[pyo3(signature = (name, description, labels=None))]
    fn counter(&self, name: &str, description: &str, labels: Option<Vec<String>>) -> PyCounter {
        PyCounter { inner: self.inner.counter(name, description, labels.unwrap_or_default()) }
    }

    fn gauge(&self, name: &str, description: &str) -> PyGauge {
        PyGauge { inner: self.inner.gauge(name, description) }
    }

    #[pyo3(signature = (name, description, buckets=None, labels=None))]
    fn histogram(&self, name: &str, description: &str, buckets: Option<Vec<f64>>, labels: Option<Vec<String>>) -> PyHistogram {
        PyHistogram { inner: self.inner.histogram(name, description, buckets.as_deref(), labels.unwrap_or_default()) }
    }

    fn collect(&self) -> String { self.inner.collect() }
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyCounter>()?;
    m.add_class::<PyGauge>()?;
    m.add_class::<PyHistogram>()?;
    m.add_class::<PyMetricsRegistry>()?;
    Ok(())
}
