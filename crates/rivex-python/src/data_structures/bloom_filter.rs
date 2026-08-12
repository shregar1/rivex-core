//! BloomFilter implementation.

use pyo3::prelude::*;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use super::abstraction::FilterDataStructureTrait;

pub struct BloomFilterBackend {
    bits: Vec<bool>,
    num_hashes: usize,
    size: usize,
}

impl BloomFilterBackend {
    pub fn new(capacity: usize, false_positive_rate: f64) -> Self {
        let size = optimal_bits(capacity, false_positive_rate);
        let num_hashes = optimal_hashes(size, capacity);
        Self {
            bits: vec![false; size],
            num_hashes,
            size,
        }
    }

    pub fn size(&self) -> usize {
        self.size
    }

    pub fn num_hashes(&self) -> usize {
        self.num_hashes
    }
}

impl FilterDataStructureTrait for BloomFilterBackend {
    fn add(&mut self, item: &str) {
        for i in 0..self.num_hashes {
            let idx = bloom_hash(item, i) % self.size;
            self.bits[idx] = true;
        }
    }

    fn contains(&self, item: &str) -> bool {
        (0..self.num_hashes).all(|i| {
            let idx = bloom_hash(item, i) % self.size;
            self.bits[idx]
        })
    }

    fn clear(&mut self) {
        self.bits.fill(false);
    }
}

fn optimal_bits(n: usize, p: f64) -> usize {
    let m = -(n as f64 * p.ln()) / (2.0_f64.ln().powi(2));
    m.ceil() as usize
}

fn optimal_hashes(m: usize, n: usize) -> usize {
    let k = (m as f64 / n as f64) * 2.0_f64.ln();
    k.ceil().max(1.0) as usize
}

fn bloom_hash(item: &str, seed: usize) -> usize {
    let mut hasher = DefaultHasher::new();
    seed.hash(&mut hasher);
    item.hash(&mut hasher);
    hasher.finish() as usize
}

#[pyclass(name = "BloomFilter")]
pub struct BloomFilter {
    inner: BloomFilterBackend,
}

#[pymethods]
impl BloomFilter {
    #[new]
    #[pyo3(signature = (capacity=10000, false_positive_rate=0.01))]
    fn new(capacity: usize, false_positive_rate: f64) -> Self {
        Self {
            inner: BloomFilterBackend::new(capacity, false_positive_rate),
        }
    }

    fn add(&mut self, item: &str) {
        self.inner.add(item);
    }

    fn contains(&self, item: &str) -> bool {
        self.inner.contains(item)
    }

    fn clear(&mut self) {
        self.inner.clear();
    }

    fn __repr__(&self) -> String {
        format!("BloomFilter(size={}, hashes={})", self.inner.size(), self.inner.num_hashes())
    }
}
