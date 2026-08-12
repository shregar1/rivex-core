//! HyperLogLog implementation.

use pyo3::prelude::*;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use super::abstraction::CardinalityDataStructureTrait;

pub struct HyperLogLogBackend {
    registers: Vec<u8>,
    precision: u8,
}

impl HyperLogLogBackend {
    pub fn new(precision: u8) -> Self {
        let m = 1 << precision;
        Self {
            registers: vec![0u8; m],
            precision,
        }
    }

    pub fn precision(&self) -> u8 {
        self.precision
    }
}

impl CardinalityDataStructureTrait for HyperLogLogBackend {
    fn add(&mut self, item: &str) {
        let mut hasher = DefaultHasher::new();
        item.hash(&mut hasher);
        let hash = hasher.finish();
        let m = self.registers.len();
        let idx = (hash as usize) & (m - 1);
        let w = hash >> self.precision;
        let rank = (w.leading_zeros() + 1 - self.precision as u32) as u8;
        if rank > self.registers[idx] {
            self.registers[idx] = rank;
        }
    }

    fn count(&self) -> f64 {
        let m = self.registers.len() as f64;
        let alpha = match self.registers.len() {
            16 => 0.673,
            32 => 0.697,
            64 => 0.709,
            _ => 0.7213 / (1.0 + 1.079 / m),
        };
        let sum: f64 = self.registers.iter().map(|&r| 2.0_f64.powi(-(r as i32))).sum();
        let estimate = alpha * m * m / sum;

        if estimate <= 2.5 * m {
            let zeros = self.registers.iter().filter(|&&r| r == 0).count() as f64;
            if zeros > 0.0 {
                return m * (m / zeros).ln();
            }
        }
        estimate
    }

    fn clear(&mut self) {
        self.registers.fill(0);
    }
}

#[pyclass(name = "HyperLogLog")]
pub struct HyperLogLog {
    inner: HyperLogLogBackend,
}

#[pymethods]
impl HyperLogLog {
    #[new]
    #[pyo3(signature = (precision=14))]
    fn new(precision: u8) -> Self {
        Self {
            inner: HyperLogLogBackend::new(precision),
        }
    }

    fn add(&mut self, item: &str) {
        self.inner.add(item);
    }

    fn count(&self) -> f64 {
        self.inner.count()
    }

    fn clear(&mut self) {
        self.inner.clear();
    }

    fn __repr__(&self) -> String {
        format!("HyperLogLog(precision={}, estimate={})", self.inner.precision(), self.inner.count() as u64)
    }
}
