//! Data structures module.

pub mod abstraction;
pub mod bloom_filter;
pub mod hyperloglog;
pub mod priority_queue;
pub mod ring_buffer;
pub mod sorted_set;

#[allow(unused_imports)]
pub use abstraction::*;
pub use bloom_filter::BloomFilter;
pub use hyperloglog::HyperLogLog;
pub use priority_queue::PriorityQueue;
pub use ring_buffer::RingBuffer;
pub use sorted_set::SortedSet;

use pyo3::prelude::*;

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<BloomFilter>()?;
    m.add_class::<HyperLogLog>()?;
    m.add_class::<PriorityQueue>()?;
    m.add_class::<SortedSet>()?;
    m.add_class::<RingBuffer>()?;
    Ok(())
}
