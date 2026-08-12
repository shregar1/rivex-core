//! Sorted Set implementation.

use pyo3::prelude::*;
use std::collections::BTreeMap;

use super::abstraction::SortedSetDataStructureTrait;

pub struct SortedSetBackend {
    map: BTreeMap<String, f64>,
}

impl SortedSetBackend {
    pub fn new() -> Self {
        Self { map: BTreeMap::new() }
    }
}

impl Default for SortedSetBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl SortedSetDataStructureTrait for SortedSetBackend {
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
        let _target_score = self.map.get(member)?;
        let mut sorted: Vec<(&String, &f64)> = self.map.iter().collect();
        sorted.sort_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal).then(a.0.cmp(b.0)));
        sorted.iter().position(|(k, _)| k.as_str() == member)
    }

    fn top(&self, n: usize) -> Vec<(String, f64)> {
        let mut sorted: Vec<(String, f64)> = self.map.iter().map(|(k, v)| (k.clone(), *v)).collect();
        sorted.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        sorted.truncate(n);
        sorted
    }

    fn bottom(&self, n: usize) -> Vec<(String, f64)> {
        let mut sorted: Vec<(String, f64)> = self.map.iter().map(|(k, v)| (k.clone(), *v)).collect();
        sorted.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        sorted.truncate(n);
        sorted
    }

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
}

#[pyclass(name = "SortedSet")]
pub struct SortedSet {
    inner: SortedSetBackend,
}

#[pymethods]
impl SortedSet {
    #[new]
    fn new() -> Self {
        Self {
            inner: SortedSetBackend::new(),
        }
    }

    fn add(&mut self, member: String, score: f64) {
        self.inner.add(member, score);
    }

    fn remove(&mut self, member: &str) -> bool {
        self.inner.remove(member)
    }

    fn score(&self, member: &str) -> Option<f64> {
        self.inner.score(member)
    }

    fn rank(&self, member: &str) -> Option<usize> {
        self.inner.rank(member)
    }

    fn top(&self, n: usize) -> Vec<(String, f64)> {
        self.inner.top(n)
    }

    fn bottom(&self, n: usize) -> Vec<(String, f64)> {
        self.inner.bottom(n)
    }

    fn range_by_score(&self, min_score: f64, max_score: f64) -> Vec<(String, f64)> {
        self.inner.range_by_score(min_score, max_score)
    }

    fn len(&self) -> usize {
        self.inner.len()
    }

    fn clear(&mut self) {
        self.inner.clear();
    }

    fn __repr__(&self) -> String {
        format!("SortedSet(len={})", self.inner.len())
    }
}
