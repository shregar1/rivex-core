use std::collections::HashMap;
use std::fmt::Write;
use std::sync::Arc;

use parking_lot::Mutex;

const DEFAULT_BUCKETS: [f64; 11] = [
    0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0, 10.0,
];

pub struct Counter {
    name: String,
    description: String,
    labels: Vec<String>,
    values: Mutex<HashMap<Vec<String>, f64>>,
}

impl Counter {
    pub fn new(name: &str, description: &str, labels: Vec<String>) -> Self {
        Self {
            name: name.to_string(),
            description: description.to_string(),
            labels,
            values: Mutex::new(HashMap::new()),
        }
    }

    pub fn inc(&self, amount: f64, label_values: &[&str]) {
        let key: Vec<String> = label_values.iter().map(|&s| s.to_string()).collect();
        let mut values = self.values.lock();
        *values.entry(key).or_insert(0.0) += amount;
    }

    pub fn collect(&self) -> String {
        let values = self.values.lock();
        let n_entries = if values.is_empty() { 1 } else { values.len() };
        let mut out = String::with_capacity(128 + n_entries * 64);
        if !self.description.is_empty() {
            let _ = writeln!(out, "# HELP {} {}", self.name, self.description);
        }
        let _ = writeln!(out, "# TYPE {} counter", self.name);
        if values.is_empty() {
            let _ = writeln!(out, "{} 0", self.name);
        } else {
            let mut sorted: Vec<_> = values.iter().collect();
            sorted.sort_by(|a, b| a.0.cmp(b.0));
            for (key, value) in &sorted {
                let ls = format_labels(&self.labels, key);
                let _ = writeln!(out, "{}{} {}", self.name, ls, format_value(**value));
            }
        }
        out
    }
}

pub struct Gauge {
    name: String,
    description: String,
    value: Mutex<f64>,
}

impl Gauge {
    pub fn new(name: &str, description: &str) -> Self {
        Self {
            name: name.to_string(),
            description: description.to_string(),
            value: Mutex::new(0.0),
        }
    }

    pub fn set(&self, value: f64) { *self.value.lock() = value; }
    pub fn inc(&self, amount: f64) { *self.value.lock() += amount; }
    pub fn dec(&self, amount: f64) { *self.value.lock() -= amount; }

    pub fn collect(&self) -> String {
        let mut out = String::with_capacity(128);
        if !self.description.is_empty() {
            let _ = writeln!(out, "# HELP {} {}", self.name, self.description);
        }
        let _ = writeln!(out, "# TYPE {} gauge", self.name);
        let value = *self.value.lock();
        let _ = writeln!(out, "{} {}", self.name, format_value(value));
        out
    }
}

pub struct Histogram {
    name: String,
    description: String,
    buckets: Vec<f64>,
    labels: Vec<String>,
    bucket_counts: Mutex<HashMap<Vec<String>, Vec<u64>>>,
    sums: Mutex<HashMap<Vec<String>, f64>>,
    counts: Mutex<HashMap<Vec<String>, u64>>,
}

impl Histogram {
    pub fn new(name: &str, description: &str, buckets: Option<&[f64]>, labels: Vec<String>) -> Self {
        Self {
            name: name.to_string(),
            description: description.to_string(),
            buckets: buckets.map(|b| b.to_vec()).unwrap_or_else(|| DEFAULT_BUCKETS.to_vec()),
            labels,
            bucket_counts: Mutex::new(HashMap::new()),
            sums: Mutex::new(HashMap::new()),
            counts: Mutex::new(HashMap::new()),
        }
    }

    pub fn observe(&self, value: f64, label_values: &[&str]) {
        let key: Vec<String> = label_values.iter().map(|&s| s.to_string()).collect();
        let mut bucket_counts = self.bucket_counts.lock();
        let entry = bucket_counts.entry(key.clone()).or_insert_with(|| vec![0u64; self.buckets.len()]);
        for (i, bound) in self.buckets.iter().enumerate() {
            if value <= *bound {
                entry[i] += 1;
                break;
            }
        }
        drop(bucket_counts);
        *self.sums.lock().entry(key.clone()).or_insert(0.0) += value;
        *self.counts.lock().entry(key).or_insert(0) += 1;
    }

    pub fn collect(&self) -> String {
        let bucket_counts = self.bucket_counts.lock();
        let sums = self.sums.lock();
        let counts = self.counts.lock();
        let n_keys = bucket_counts.len();
        let n_buckets = self.buckets.len();
        let mut out = String::with_capacity(256 + n_keys * (n_buckets + 4) * 64);
        if !self.description.is_empty() {
            let _ = writeln!(out, "# HELP {} {}", self.name, self.description);
        }
        let _ = writeln!(out, "# TYPE {} histogram", self.name);
        let mut sorted_keys: Vec<_> = bucket_counts.keys().collect();
        sorted_keys.sort();
        for key in &sorted_keys {
            let ls = format_labels(&self.labels, key);
            let mut cumulative = 0u64;
            for (i, bound) in self.buckets.iter().enumerate() {
                cumulative += bucket_counts.get(*key).map(|b| b[i]).unwrap_or(0);
                let bls = format_bucket_labels(&self.labels, key, &format_value(*bound));
                let _ = writeln!(out, "{}_bucket{} {}", self.name, bls, cumulative);
            }
            let inf_ls = format_bucket_labels(&self.labels, key, "+Inf");
            let count = counts.get(*key).copied().unwrap_or(0);
            let _ = writeln!(out, "{}_bucket{} {}", self.name, inf_ls, count);
            let sum = sums.get(*key).copied().unwrap_or(0.0);
            let _ = writeln!(out, "{}_sum{} {}", self.name, ls, format_value(sum));
            let _ = writeln!(out, "{}_count{} {}", self.name, ls, count);
        }
        out
    }
}

pub struct MetricsRegistry {
    counters: Mutex<Vec<Arc<Counter>>>,
    gauges: Mutex<Vec<Arc<Gauge>>>,
    histograms: Mutex<Vec<Arc<Histogram>>>,
}

impl MetricsRegistry {
    pub fn new() -> Self {
        Self {
            counters: Mutex::new(Vec::with_capacity(16)),
            gauges: Mutex::new(Vec::with_capacity(16)),
            histograms: Mutex::new(Vec::with_capacity(16)),
        }
    }

    pub fn counter(&self, name: &str, description: &str, labels: Vec<String>) -> Arc<Counter> {
        let c = Arc::new(Counter::new(name, description, labels));
        self.counters.lock().push(Arc::clone(&c));
        c
    }

    pub fn gauge(&self, name: &str, description: &str) -> Arc<Gauge> {
        let g = Arc::new(Gauge::new(name, description));
        self.gauges.lock().push(Arc::clone(&g));
        g
    }

    pub fn histogram(&self, name: &str, description: &str, buckets: Option<&[f64]>, labels: Vec<String>) -> Arc<Histogram> {
        let h = Arc::new(Histogram::new(name, description, buckets, labels));
        self.histograms.lock().push(Arc::clone(&h));
        h
    }

    pub fn collect(&self) -> String {
        let counters = self.counters.lock();
        let gauges = self.gauges.lock();
        let histograms = self.histograms.lock();
        let mut out = String::with_capacity(256 + (counters.len() + gauges.len() + histograms.len()) * 128);
        for c in counters.iter() { let _ = write!(out, "{}\n\n", c.collect()); }
        for g in gauges.iter() { let _ = write!(out, "{}\n\n", g.collect()); }
        for h in histograms.iter() { let _ = write!(out, "{}\n\n", h.collect()); }
        out
    }
}

fn format_value(v: f64) -> String {
    if v == v.round() && v.is_finite() {
        format!("{}", v as i64)
    } else {
        format!("{}", v)
    }
}

fn format_labels(labels: &[String], key: &[String]) -> String {
    if labels.is_empty() { return String::new(); }
    let mut out = String::with_capacity(16 + labels.len() * 32);
    out.push('{');
    for (i, (name, value)) in labels.iter().zip(key.iter()).enumerate() {
        if i > 0 { out.push(','); }
        let _ = write!(out, "{}=\"{}\"", name, value);
    }
    out.push('}');
    out
}

fn format_bucket_labels(labels: &[String], key: &[String], le: &str) -> String {
    let mut out = String::with_capacity(32 + labels.len() * 32);
    out.push('{');
    for (i, (name, value)) in labels.iter().zip(key.iter()).enumerate() {
        if i > 0 { out.push(','); }
        let _ = write!(out, "{}=\"{}\"", name, value);
    }
    if !labels.is_empty() { out.push(','); }
    let _ = write!(out, "le=\"{}\"", le);
    out.push('}');
    out
}
