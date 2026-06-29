//! ID generation utilities — UUID v4/v7, ULID, Snowflake, NanoID.
//!
//! All generators release the GIL and use Rust crates directly.

use pyo3::prelude::*;
use std::sync::atomic::{AtomicU16, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use ::ulid as ulid_crate;

// =========================================================================
// UUID
// =========================================================================

/// Generate a random UUID v4 string (e.g. `"550e8400-e29b-41d4-a716-446655440000"`).
#[pyfunction]
#[pyo3(signature = ())]
fn uuid_v4(py: Python<'_>) -> String {
    py.allow_threads(|| uuid::Uuid::new_v4().to_string())
}

/// Generate a time-ordered UUID v7 string.
///
/// UUID v7 embeds a Unix timestamp (ms) in the high bits, making them
/// sortable by creation time while remaining globally unique.
#[pyfunction]
#[pyo3(signature = ())]
fn uuid_v7(py: Python<'_>) -> String {
    py.allow_threads(|| uuid::Uuid::now_v7().to_string())
}

/// Generate `n` UUID v4 strings in bulk.
///
/// Significantly faster than calling `uuid_v4()` in a Python loop because
/// all work happens in Rust with the GIL released.
#[pyfunction]
#[pyo3(signature = (n))]
fn uuid_v4_bulk(py: Python<'_>, n: usize) -> Vec<String> {
    py.allow_threads(|| (0..n).map(|_| uuid::Uuid::new_v4().to_string()).collect())
}

/// Generate `n` UUID v7 strings in bulk (time-ordered).
#[pyfunction]
#[pyo3(signature = (n))]
fn uuid_v7_bulk(py: Python<'_>, n: usize) -> Vec<String> {
    py.allow_threads(|| (0..n).map(|_| uuid::Uuid::now_v7().to_string()).collect())
}

// =========================================================================
// ULID
// =========================================================================

/// Generate a ULID string (Crockford base32, lexicographically sortable).
///
/// ULIDs embed a 48-bit millisecond timestamp + 80 bits of randomness,
/// encoded as 26 characters: `"01ARZ3NDEKTSV4RRFFQ69G5FAV"`.
#[pyfunction]
#[pyo3(signature = ())]
fn gen_ulid(py: Python<'_>) -> String {
    py.allow_threads(|| ulid_crate::Ulid::new().to_string())
}

/// Generate `n` ULIDs in bulk.
#[pyfunction]
#[pyo3(signature = (n))]
fn ulid_bulk(py: Python<'_>, n: usize) -> Vec<String> {
    py.allow_threads(|| (0..n).map(|_| ulid_crate::Ulid::new().to_string()).collect())
}

/// Extract the timestamp (milliseconds since Unix epoch) from a ULID string.
///
/// Returns `None` if the ULID is invalid.
#[pyfunction]
#[pyo3(signature = (ulid_str))]
fn ulid_timestamp(py: Python<'_>, ulid_str: String) -> PyResult<u64> {
    py.allow_threads(|| {
        let parsed = ulid_crate::Ulid::from_string(&ulid_str)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        Ok(parsed.timestamp_ms())
    })
}

// =========================================================================
// Snowflake ID
// =========================================================================

// Snowflake layout (64-bit):
//   1 bit  — unused (sign)
//  41 bits — milliseconds since custom epoch (2024-01-01 00:00:00 UTC)
//  10 bits — machine/worker ID (0–1023)
//  12 bits — per-millisecond sequence (0–4095)
//
// Custom epoch: 2024-01-01T00:00:00Z = 1704067200000 ms

const SNOWFLAKE_EPOCH_MS: u64 = 1_704_067_200_000; // 2024-01-01 UTC
const MACHINE_BITS: u64 = 10;
const SEQUENCE_BITS: u64 = 12;
const MAX_SEQUENCE: u16 = (1 << SEQUENCE_BITS) - 1; // 4095

static SNOWFLAKE_SEQ: AtomicU16 = AtomicU16::new(0);
static SNOWFLAKE_LAST_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock before Unix epoch")
        .as_millis() as u64
}

fn next_snowflake(machine_id: u16) -> i64 {
    let machine_id = (machine_id as u64) & ((1 << MACHINE_BITS) - 1); // mask to 10 bits
    loop {
        let ts = now_ms();
        let last = SNOWFLAKE_LAST_MS.load(Ordering::Relaxed);
        if ts > last {
            // New millisecond — reset sequence
            SNOWFLAKE_LAST_MS.store(ts, Ordering::Relaxed);
            SNOWFLAKE_SEQ.store(0, Ordering::Relaxed);
            let elapsed = ts.saturating_sub(SNOWFLAKE_EPOCH_MS);
            return ((elapsed << (MACHINE_BITS + SEQUENCE_BITS))
                | (machine_id << SEQUENCE_BITS)
                | 0) as i64;
        }
        // Same millisecond — increment sequence
        let seq = SNOWFLAKE_SEQ.fetch_add(1, Ordering::Relaxed);
        if seq <= MAX_SEQUENCE {
            let elapsed = ts.saturating_sub(SNOWFLAKE_EPOCH_MS);
            return ((elapsed << (MACHINE_BITS + SEQUENCE_BITS))
                | (machine_id << SEQUENCE_BITS)
                | seq as u64) as i64;
        }
        // Sequence exhausted — spin until next millisecond
        std::hint::spin_loop();
    }
}

/// Generate a Twitter-style Snowflake ID (64-bit integer).
///
/// `machine_id` identifies this worker (0–1023). Different workers
/// can generate IDs concurrently without coordination.
///
/// Layout: 1 unused | 41-bit timestamp | 10-bit machine | 12-bit sequence.
/// Epoch: 2024-01-01 UTC.
#[pyfunction]
#[pyo3(signature = (machine_id=0))]
fn snowflake_id(py: Python<'_>, machine_id: u16) -> i64 {
    py.allow_threads(|| next_snowflake(machine_id))
}

/// Generate `n` Snowflake IDs in bulk.
#[pyfunction]
#[pyo3(signature = (n, machine_id=0))]
fn snowflake_id_bulk(py: Python<'_>, n: usize, machine_id: u16) -> Vec<i64> {
    py.allow_threads(|| (0..n).map(|_| next_snowflake(machine_id)).collect())
}

/// Extract the timestamp (milliseconds since Unix epoch) from a Snowflake ID.
#[pyfunction]
#[pyo3(signature = (id))]
fn snowflake_timestamp(py: Python<'_>, id: i64) -> u64 {
    py.allow_threads(|| {
        let elapsed = (id as u64) >> (MACHINE_BITS + SEQUENCE_BITS);
        elapsed + SNOWFLAKE_EPOCH_MS
    })
}

/// Extract the machine ID from a Snowflake ID.
#[pyfunction]
#[pyo3(signature = (id))]
fn snowflake_machine_id(_py: Python<'_>, id: i64) -> u16 {
    let mask = (1u64 << MACHINE_BITS) - 1;
    ((id as u64 >> SEQUENCE_BITS) & mask) as u16
}

// =========================================================================
// NanoID
// =========================================================================

/// Generate a NanoID — a URL-safe, compact, unique string ID.
///
/// Default size is 21 characters using the alphabet
/// `A-Za-z0-9_-`, giving ~126 bits of entropy.
///
/// Custom alphabets and sizes are supported.
#[pyfunction]
#[pyo3(signature = (size=21, alphabet=None))]
fn nano_id(py: Python<'_>, size: usize, alphabet: Option<String>) -> String {
    py.allow_threads(|| match alphabet {
        Some(ref alpha) => {
            let chars: Vec<char> = alpha.chars().collect();
            nanoid::nanoid!(size, &chars)
        }
        None => nanoid::nanoid!(size),
    })
}

/// Generate `n` NanoIDs in bulk.
#[pyfunction]
#[pyo3(signature = (n, size=21, alphabet=None))]
fn nano_id_bulk(py: Python<'_>, n: usize, size: usize, alphabet: Option<String>) -> Vec<String> {
    py.allow_threads(|| match alphabet {
        Some(ref alpha) => {
            let chars: Vec<char> = alpha.chars().collect();
            (0..n).map(|_| nanoid::nanoid!(size, &chars)).collect()
        }
        None => (0..n).map(|_| nanoid::nanoid!(size)).collect(),
    })
}

// =========================================================================
// Module registration
// =========================================================================

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    // UUID
    m.add_function(wrap_pyfunction!(uuid_v4, m)?)?;
    m.add_function(wrap_pyfunction!(uuid_v7, m)?)?;
    m.add_function(wrap_pyfunction!(uuid_v4_bulk, m)?)?;
    m.add_function(wrap_pyfunction!(uuid_v7_bulk, m)?)?;
    // ULID
    m.add_function(wrap_pyfunction!(gen_ulid, m)?)?;
    m.add_function(wrap_pyfunction!(ulid_bulk, m)?)?;
    m.add_function(wrap_pyfunction!(ulid_timestamp, m)?)?;
    // Snowflake
    m.add_function(wrap_pyfunction!(snowflake_id, m)?)?;
    m.add_function(wrap_pyfunction!(snowflake_id_bulk, m)?)?;
    m.add_function(wrap_pyfunction!(snowflake_timestamp, m)?)?;
    m.add_function(wrap_pyfunction!(snowflake_machine_id, m)?)?;
    // NanoID
    m.add_function(wrap_pyfunction!(nano_id, m)?)?;
    m.add_function(wrap_pyfunction!(nano_id_bulk, m)?)?;
    Ok(())
}
