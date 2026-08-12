//! Ring Buffer implementation.

use pyo3::prelude::*;

use super::abstraction::BufferDataStructureTrait;

pub struct RingBufferBackend {
    buffer: Vec<String>,
    capacity: usize,
    head: usize,
    count: usize,
}

impl RingBufferBackend {
    pub fn new(capacity: usize) -> Self {
        Self {
            buffer: vec![String::new(); capacity],
            capacity,
            head: 0,
            count: 0,
        }
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }
}

impl BufferDataStructureTrait for RingBufferBackend {
    fn push(&mut self, item: String) {
        self.buffer[self.head] = item;
        self.head = (self.head + 1) % self.capacity;
        if self.count < self.capacity {
            self.count += 1;
        }
    }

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
}

#[pyclass(name = "RingBuffer")]
pub struct RingBuffer {
    inner: RingBufferBackend,
}

#[pymethods]
impl RingBuffer {
    #[new]
    #[pyo3(signature = (capacity))]
    fn new(capacity: usize) -> Self {
        Self {
            inner: RingBufferBackend::new(capacity),
        }
    }

    fn push(&mut self, item: String) {
        self.inner.push(item);
    }

    fn items(&self) -> Vec<String> {
        self.inner.items()
    }

    fn latest(&self, n: usize) -> Vec<String> {
        self.inner.latest(n)
    }

    fn len(&self) -> usize {
        self.inner.len()
    }

    fn is_full(&self) -> bool {
        self.inner.is_full()
    }

    fn clear(&mut self) {
        self.inner.clear();
    }

    fn __repr__(&self) -> String {
        format!("RingBuffer(capacity={}, len={})", self.inner.capacity(), self.inner.len())
    }
}
