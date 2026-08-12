//! Priority Queue implementation.

use pyo3::prelude::*;

use super::abstraction::QueueDataStructureTrait;

pub struct PriorityQueueBackend {
    heap: Vec<(i64, String)>,
}

impl PriorityQueueBackend {
    pub fn new() -> Self {
        Self { heap: Vec::new() }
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
}

impl Default for PriorityQueueBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl QueueDataStructureTrait for PriorityQueueBackend {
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
}

#[pyclass(name = "PriorityQueue")]
pub struct PriorityQueue {
    inner: PriorityQueueBackend,
}

#[pymethods]
impl PriorityQueue {
    #[new]
    fn new() -> Self {
        Self {
            inner: PriorityQueueBackend::new(),
        }
    }

    fn push(&mut self, priority: i64, item: String) {
        self.inner.push(priority, item);
    }

    fn pop(&mut self) -> Option<(i64, String)> {
        self.inner.pop()
    }

    fn peek(&self) -> Option<(i64, String)> {
        self.inner.peek()
    }

    fn len(&self) -> usize {
        self.inner.len()
    }

    fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    fn clear(&mut self) {
        self.inner.clear();
    }

    fn __repr__(&self) -> String {
        format!("PriorityQueue(len={})", self.inner.len())
    }
}
