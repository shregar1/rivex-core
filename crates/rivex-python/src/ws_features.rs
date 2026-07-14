use pyo3::prelude::*;
use rivex_ws::features::*;

// ---------------------------------------------------------------------------
// PyMessageSizeValidator
// ---------------------------------------------------------------------------

#[pyclass]
pub struct PyMessageSizeValidator {
    inner: MessageSizeValidator,
}

#[pymethods]
impl PyMessageSizeValidator {
    #[new]
    #[pyo3(signature = (max_text_bytes=65536, max_binary_bytes=262144))]
    fn new(max_text_bytes: usize, max_binary_bytes: usize) -> Self {
        Self {
            inner: MessageSizeValidator::new(max_text_bytes, max_binary_bytes),
        }
    }

    fn validate_text(&self, data: &str) -> PyResult<()> {
        self.inner
            .validate_text(data)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e))
    }

    fn validate_bytes(&self, data: &[u8]) -> PyResult<()> {
        self.inner
            .validate_bytes(data)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e))
    }
}

// ---------------------------------------------------------------------------
// PyOriginValidator
// ---------------------------------------------------------------------------

#[pyclass]
pub struct PyOriginValidator {
    inner: OriginValidator,
}

#[pymethods]
impl PyOriginValidator {
    #[new]
    #[pyo3(signature = (allowed_origins=None, allow_missing=false))]
    fn new(allowed_origins: Option<Vec<String>>, allow_missing: bool) -> Self {
        Self {
            inner: OriginValidator::new(allowed_origins.unwrap_or_default(), allow_missing),
        }
    }

    fn validate(&self, headers: Vec<(String, String)>) -> PyResult<()> {
        let map: std::collections::HashMap<String, String> = headers.into_iter().collect();
        self.inner
            .validate(&map)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e))
    }

    fn allowed_origins(&self) -> Vec<String> {
        self.inner.allowed_origins().to_vec()
    }
}

// ---------------------------------------------------------------------------
// PyRateLimiter
// ---------------------------------------------------------------------------

#[pyclass]
pub struct PyRateLimiter {
    inner: RateLimiter,
}

#[pymethods]
impl PyRateLimiter {
    #[new]
    #[pyo3(signature = (max_messages=100, window_seconds=10.0))]
    fn new(max_messages: usize, window_seconds: f64) -> Self {
        Self {
            inner: RateLimiter::new(max_messages, window_seconds),
        }
    }

    fn check(&mut self, key: &str) -> bool {
        self.inner.check(key)
    }

    fn remaining(&self, key: &str) -> usize {
        self.inner.remaining(key)
    }

    fn reset(&mut self, key: &str) {
        self.inner.reset(key);
    }

    fn clear_all(&mut self) {
        self.inner.clear_all();
    }
}

// ---------------------------------------------------------------------------
// PyPresenceTracker
// ---------------------------------------------------------------------------

#[pyclass]
pub struct PyPresenceTracker {
    inner: PresenceTracker,
}

#[pymethods]
impl PyPresenceTracker {
    #[new]
    #[pyo3(signature = (idle_timeout=300.0))]
    fn new(idle_timeout: f64) -> Self {
        Self {
            inner: PresenceTracker::new(idle_timeout),
        }
    }

    fn track(&mut self, connection_id: u64, room: &str, user_id: &str, meta: &str) {
        self.inner.track(connection_id, room, user_id, meta);
    }

    fn untrack(&mut self, connection_id: u64) -> Vec<String> {
        self.inner.untrack(connection_id)
    }

    fn get_room_users<'py>(&self, py: Python<'py>, room: &str) -> Vec<Vec<PyObject>> {
        self.inner
            .get_room_users(room)
            .iter()
            .map(|info| {
                vec![
                    info.user_id.to_object(py),
                    info.connection_id.to_object(py),
                    info.meta.to_object(py),
                    info.joined_at.to_object(py),
                ]
            })
            .collect()
    }

    fn get_user_rooms(&self, user_id: &str) -> Vec<String> {
        self.inner.get_user_rooms(user_id)
    }

    fn room_count(&self, room: &str) -> usize {
        self.inner.room_count(room)
    }

    fn total_connections(&self) -> usize {
        self.inner.total_connections()
    }

    fn active_rooms(&self) -> Vec<String> {
        self.inner.active_rooms()
    }

    fn cleanup_idle(&mut self) -> Vec<u64> {
        self.inner.cleanup_idle()
    }

    fn touch(&mut self, connection_id: u64) {
        self.inner.touch(connection_id);
    }
}

// ---------------------------------------------------------------------------
// PyTypingTracker
// ---------------------------------------------------------------------------

#[pyclass]
pub struct PyTypingTracker {
    inner: TypingTracker,
}

#[pymethods]
impl PyTypingTracker {
    #[new]
    #[pyo3(signature = (throttle_seconds=1.0))]
    fn new(throttle_seconds: f64) -> Self {
        Self {
            inner: TypingTracker::new(throttle_seconds),
        }
    }

    fn can_send(&mut self, room: &str, user_id: &str) -> bool {
        self.inner.can_send(room, user_id)
    }

    fn stop(&mut self, room: &str, user_id: &str) {
        self.inner.stop(room, user_id);
    }

    fn is_typing(&self, room: &str, user_id: &str) -> bool {
        self.inner.is_typing(room, user_id)
    }
}

// ---------------------------------------------------------------------------
// PyReconnectionTracker
// ---------------------------------------------------------------------------

#[pyclass]
pub struct PyReconnectionTracker {
    inner: ReconnectionTracker,
}

#[pymethods]
impl PyReconnectionTracker {
    #[new]
    #[pyo3(signature = (max_deliver=100))]
    fn new(max_deliver: usize) -> Self {
        Self {
            inner: ReconnectionTracker::new(max_deliver),
        }
    }

    fn create_resume_token(&self, connection_id: &str) -> String {
        self.inner.create_resume_token(connection_id)
    }

    fn record_message(&mut self, connection_id: &str, message: &str) -> u64 {
        self.inner.record_message(connection_id, message)
    }

    fn get_missed(&self, connection_id: &str, last_seq: u64) -> Vec<String> {
        self.inner
            .get_missed(connection_id, last_seq)
            .into_iter()
            .map(|s| s.to_string())
            .collect()
    }

    fn cleanup(&mut self, connection_id: &str) {
        self.inner.cleanup(connection_id);
    }

    fn last_seq(&self, connection_id: &str) -> u64 {
        self.inner.last_seq(connection_id)
    }
}

// ---------------------------------------------------------------------------
// PyMessageAckTracker
// ---------------------------------------------------------------------------

#[pyclass]
pub struct PyMessageAckTracker {
    inner: MessageAckTracker,
}

#[pymethods]
impl PyMessageAckTracker {
    #[new]
    #[pyo3(signature = (max_retries=3, retry_timeout=30.0))]
    fn new(max_retries: u32, retry_timeout: f64) -> Self {
        Self {
            inner: MessageAckTracker::new(max_retries, retry_timeout),
        }
    }

    fn send(&mut self, msg_id: &str, message: &str) {
        self.inner.send(msg_id, message);
    }

    fn ack(&mut self, msg_id: &str) -> Option<String> {
        self.inner.ack(msg_id)
    }

    fn nack(&mut self, msg_id: &str) -> Option<String> {
        self.inner.nack(msg_id).map(|e| e.message)
    }

    fn pending_messages(&self) -> Vec<&str> {
        self.inner.pending_messages()
    }

    fn is_delivered(&self, msg_id: &str) -> bool {
        self.inner.is_delivered(msg_id)
    }

    fn check_timeouts(&mut self) -> Vec<String> {
        self.inner.check_timeouts()
    }

    fn clear(&mut self) {
        self.inner.clear();
    }
}

// ---------------------------------------------------------------------------
// PyBackpressureTracker
// ---------------------------------------------------------------------------

#[pyclass]
pub struct PyBackpressureTracker {
    inner: BackpressureTracker,
}

#[pymethods]
impl PyBackpressureTracker {
    #[new]
    #[pyo3(signature = (high_water=256, low_water=128))]
    fn new(high_water: usize, low_water: usize) -> Self {
        Self {
            inner: BackpressureTracker::new(high_water, low_water),
        }
    }

    fn increment(&mut self, connection_id: u64) -> bool {
        self.inner.increment(connection_id)
    }

    fn decrement(&mut self, connection_id: u64) {
        self.inner.decrement(connection_id);
    }

    fn is_throttled(&self, connection_id: u64) -> bool {
        self.inner.is_throttled(connection_id)
    }

    fn can_resume(&self, connection_id: u64) -> bool {
        self.inner.can_resume(connection_id)
    }

    fn pending_count(&self, connection_id: u64) -> usize {
        self.inner.pending_count(connection_id)
    }

    fn remove(&mut self, connection_id: u64) {
        self.inner.remove(connection_id);
    }

    fn clear_all(&mut self) {
        self.inner.clear_all();
    }
}

// ---------------------------------------------------------------------------
// PySchemaValidator
// ---------------------------------------------------------------------------

#[pyclass]
pub struct PySchemaValidator {
    inner: SchemaValidator,
}

#[pymethods]
impl PySchemaValidator {
    #[new]
    fn new() -> Self {
        Self {
            inner: SchemaValidator::new(),
        }
    }

    fn register_schema(&mut self, msg_type: &str, schema: &str) -> PyResult<()> {
        let parsed: serde_json::Value =
            serde_json::from_str(schema)
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(format!("invalid JSON schema: {}", e)))?;
        self.inner.register_schema(msg_type, parsed);
        Ok(())
    }

    fn validate(&self, message: &str) -> PyResult<()> {
        let parsed: serde_json::Value =
            serde_json::from_str(message)
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(format!("invalid JSON: {}", e)))?;
        self.inner
            .validate(&parsed)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e))
    }

    fn clear(&mut self) {
        self.inner.clear();
    }
}

// ---------------------------------------------------------------------------
// PyConnectionPool
// ---------------------------------------------------------------------------

#[pyclass]
pub struct PyConnectionPool {
    inner: ConnectionPool,
}

#[pymethods]
impl PyConnectionPool {
    #[new]
    fn new() -> Self {
        Self {
            inner: ConnectionPool::new(),
        }
    }

    fn register(&mut self, url: &str) -> u64 {
        self.inner.register(url)
    }

    fn next(&mut self) -> Option<u64> {
        self.inner.next()
    }

    fn mark_disconnected(&mut self, id: u64) {
        self.inner.mark_disconnected(id);
    }

    fn mark_connected(&mut self, id: u64) {
        self.inner.mark_connected(id);
    }

    fn remove(&mut self, id: u64) {
        self.inner.remove(id);
    }

    fn active_count(&self) -> usize {
        self.inner.active_count()
    }

    fn total_count(&self) -> usize {
        self.inner.total_count()
    }
}

// ---------------------------------------------------------------------------
// Codec functions (module-level)
// ---------------------------------------------------------------------------

#[pyfunction]
#[pyo3(signature = (data, preferred="json"))]
fn ws_codec_encode(py: Python<'_>, data: &str, preferred: &str) -> PyResult<PyObject> {
    let parsed: serde_json::Value =
        serde_json::from_str(data)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(format!("invalid JSON: {}", e)))?;
    let result = codec_encode(&parsed, preferred)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e))?;
    Ok(pyo3::types::PyBytes::new_bound(py, &result).into())
}

#[pyfunction]
fn ws_codec_decode(data: &[u8]) -> PyResult<String> {
    let value = codec_decode(data)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e))?;
    serde_json::to_string(&value)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(format!("serialization error: {}", e)))
}

// ---------------------------------------------------------------------------
// GracefulShutdownState
// ---------------------------------------------------------------------------

#[pyclass]
pub struct PyGracefulShutdownState {
    inner: GracefulShutdownState,
}

#[pymethods]
impl PyGracefulShutdownState {
    #[new]
    #[pyo3(signature = (drain_timeout=30.0))]
    fn new(drain_timeout: f64) -> Self {
        Self {
            inner: GracefulShutdownState::new(drain_timeout),
        }
    }

    fn start_shutdown(&mut self, connection_count: usize) {
        self.inner.start_shutdown(connection_count);
    }

    fn is_drain_expired(&self) -> bool {
        self.inner.is_drain_expired()
    }

    fn connection_closed(&mut self) -> usize {
        self.inner.connection_closed()
    }

    fn reset(&mut self) {
        self.inner.reset();
    }

    #[getter]
    fn shutting_down(&self) -> bool {
        self.inner.shutting_down
    }

    #[getter]
    fn connection_count(&self) -> usize {
        self.inner.connection_count
    }
}

// ---------------------------------------------------------------------------
// Module registration
// ---------------------------------------------------------------------------

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyMessageSizeValidator>()?;
    m.add_class::<PyOriginValidator>()?;
    m.add_class::<PyRateLimiter>()?;
    m.add_class::<PyPresenceTracker>()?;
    m.add_class::<PyTypingTracker>()?;
    m.add_class::<PyReconnectionTracker>()?;
    m.add_class::<PyMessageAckTracker>()?;
    m.add_class::<PyBackpressureTracker>()?;
    m.add_class::<PySchemaValidator>()?;
    m.add_class::<PyConnectionPool>()?;
    m.add_class::<PyGracefulShutdownState>()?;
    m.add_function(wrap_pyfunction!(ws_codec_encode, m)?)?;
    m.add_function(wrap_pyfunction!(ws_codec_decode, m)?)?;
    Ok(())
}
