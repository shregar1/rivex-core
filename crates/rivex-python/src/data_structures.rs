use pyo3::prelude::*;
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};
use std::collections::hash_map::DefaultHasher;

// ── Bloom Filter ─────────────────────────────────────────────────

#[pyclass]
struct BloomFilter {
    bits: Vec<bool>,
    num_hashes: usize,
    size: usize,
}

#[pymethods]
impl BloomFilter {
    #[new]
    #[pyo3(signature = (capacity=10000, false_positive_rate=0.01))]
    fn new(capacity: usize, false_positive_rate: f64) -> Self {
        let size = optimal_bits(capacity, false_positive_rate);
        let num_hashes = optimal_hashes(size, capacity);
        Self {
            bits: vec![false; size],
            num_hashes,
            size,
        }
    }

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

    fn __repr__(&self) -> String {
        format!("BloomFilter(size={}, hashes={})", self.size, self.num_hashes)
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

// ── HyperLogLog ──────────────────────────────────────────────────

#[pyclass]
struct HyperLogLog {
    registers: Vec<u8>,
    precision: u8, // number of bits for register index
}

#[pymethods]
impl HyperLogLog {
    #[new]
    #[pyo3(signature = (precision=14))]
    fn new(precision: u8) -> Self {
        let m = 1 << precision;
        Self {
            registers: vec![0u8; m],
            precision,
        }
    }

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

        // Small range correction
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

    fn __repr__(&self) -> String {
        format!("HyperLogLog(precision={}, estimate={})", self.precision, self.count() as u64)
    }
}

// ── Priority Queue (min-heap) ────────────────────────────────────

#[pyclass]
struct PriorityQueue {
    heap: Vec<(i64, String)>, // (priority, item) — min-heap
}

#[pymethods]
impl PriorityQueue {
    #[new]
    fn new() -> Self {
        Self { heap: Vec::new() }
    }

    fn push(&mut self, priority: i64, item: String) {
        self.heap.push((priority, item));
        self._sift_up(self.heap.len() - 1);
    }

    fn pop(&mut self) -> Option<(i64, String)> {
        if self.heap.is_empty() { return None; }
        let len = self.heap.len();
        self.heap.swap(0, len - 1);
        let result = self.heap.pop();
        if !self.heap.is_empty() {
            self._sift_down(0);
        }
        result
    }

    fn peek(&self) -> Option<(i64, String)> {
        self.heap.first().cloned()
    }

    fn len(&self) -> usize {
        self.heap.len()
    }

    fn is_empty(&self) -> bool {
        self.heap.is_empty()
    }

    fn clear(&mut self) {
        self.heap.clear();
    }

    fn _sift_up(&mut self, mut idx: usize) {
        while idx > 0 {
            let parent = (idx - 1) / 2;
            if self.heap[idx].0 < self.heap[parent].0 {
                self.heap.swap(idx, parent);
                idx = parent;
            } else {
                break;
            }
        }
    }

    fn _sift_down(&mut self, mut idx: usize) {
        let len = self.heap.len();
        loop {
            let left = 2 * idx + 1;
            let right = 2 * idx + 2;
            let mut smallest = idx;
            if left < len && self.heap[left].0 < self.heap[smallest].0 {
                smallest = left;
            }
            if right < len && self.heap[right].0 < self.heap[smallest].0 {
                smallest = right;
            }
            if smallest != idx {
                self.heap.swap(idx, smallest);
                idx = smallest;
            } else {
                break;
            }
        }
    }

    fn __repr__(&self) -> String {
        format!("PriorityQueue(len={})", self.heap.len())
    }
}

// ── Sorted Set (BTreeMap-based) ──────────────────────────────────

#[pyclass]
struct SortedSet {
    map: BTreeMap<String, f64>,  // member → score
}

#[pymethods]
impl SortedSet {
    #[new]
    fn new() -> Self {
        Self { map: BTreeMap::new() }
    }

    fn add(&mut self, member: String, score: f64) {
        self.map.insert(member, score);
    }

    fn remove(&mut self, member: &str) -> bool {
        self.map.remove(member).is_some()
    }

    fn score(&self, member: &str) -> Option<f64> {
        self.map.get(member).copied()
    }

    fn rank(&self, member: &str) -> Option<usize> {
        // Rank by score ascending
        let _target_score = self.map.get(member)?;
        let mut sorted: Vec<(&String, &f64)> = self.map.iter().collect();
        sorted.sort_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal).then(a.0.cmp(b.0)));
        sorted.iter().position(|(k, _)| k.as_str() == member)
    }

    /// Get top N members by score (descending).
    fn top(&self, n: usize) -> Vec<(String, f64)> {
        let mut sorted: Vec<(String, f64)> = self.map.iter().map(|(k, v)| (k.clone(), *v)).collect();
        sorted.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        sorted.truncate(n);
        sorted
    }

    /// Get bottom N members by score (ascending).
    fn bottom(&self, n: usize) -> Vec<(String, f64)> {
        let mut sorted: Vec<(String, f64)> = self.map.iter().map(|(k, v)| (k.clone(), *v)).collect();
        sorted.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        sorted.truncate(n);
        sorted
    }

    /// Get members with scores in range [min_score, max_score], sorted by score ascending.
    fn range_by_score(&self, min_score: f64, max_score: f64) -> Vec<(String, f64)> {
        let mut result: Vec<(String, f64)> = self.map.iter()
            .filter(|(_, &s)| s >= min_score && s <= max_score)
            .map(|(k, &v)| (k.clone(), v))
            .collect();
        result.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal).then(a.0.cmp(&b.0)));
        result
    }

    fn len(&self) -> usize {
        self.map.len()
    }

    fn clear(&mut self) {
        self.map.clear();
    }

    fn __repr__(&self) -> String {
        format!("SortedSet(len={})", self.map.len())
    }
}

// ── Ring Buffer ──────────────────────────────────────────────────

#[pyclass]
struct RingBuffer {
    buffer: Vec<String>,
    capacity: usize,
    head: usize,
    count: usize,
}

#[pymethods]
impl RingBuffer {
    #[new]
    #[pyo3(signature = (capacity))]
    fn new(capacity: usize) -> Self {
        Self {
            buffer: vec![String::new(); capacity],
            capacity,
            head: 0,
            count: 0,
        }
    }

    fn push(&mut self, item: String) {
        self.buffer[self.head] = item;
        self.head = (self.head + 1) % self.capacity;
        if self.count < self.capacity {
            self.count += 1;
        }
    }

    /// Get all items in insertion order (oldest first).
    fn items(&self) -> Vec<String> {
        if self.count < self.capacity {
            self.buffer[..self.count].to_vec()
        } else {
            let mut result = Vec::with_capacity(self.capacity);
            for i in 0..self.capacity {
                let idx = (self.head + i) % self.capacity;
                result.push(self.buffer[idx].clone());
            }
            result
        }
    }

    /// Get the latest N items (newest first).
    fn latest(&self, n: usize) -> Vec<String> {
        let n = n.min(self.count);
        let mut result = Vec::with_capacity(n);
        for i in 0..n {
            let idx = (self.head + self.capacity - 1 - i) % self.capacity;
            result.push(self.buffer[idx].clone());
        }
        result
    }

    fn len(&self) -> usize {
        self.count
    }

    fn is_full(&self) -> bool {
        self.count == self.capacity
    }

    fn clear(&mut self) {
        self.count = 0;
        self.head = 0;
    }

    fn __repr__(&self) -> String {
        format!("RingBuffer(capacity={}, len={})", self.capacity, self.count)
    }
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<BloomFilter>()?;
    m.add_class::<HyperLogLog>()?;
    m.add_class::<PriorityQueue>()?;
    m.add_class::<SortedSet>()?;
    m.add_class::<RingBuffer>()?;
    Ok(())
}
