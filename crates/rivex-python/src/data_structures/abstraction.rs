//! Data structures abstraction traits.


/// Trait defining the contract for probabilistic set membership structures.
pub trait FilterDataStructureTrait: Send + Sync {
    fn add(&mut self, item: &str);
    fn contains(&self, item: &str) -> bool;
    fn clear(&mut self);
}

/// Trait defining the contract for cardinality estimation structures.
pub trait CardinalityDataStructureTrait: Send + Sync {
    fn add(&mut self, item: &str);
    fn count(&self) -> f64;
    fn clear(&mut self);
}

/// Trait defining the contract for priority queue data structures.
pub trait QueueDataStructureTrait: Send + Sync {
    fn push(&mut self, priority: i64, item: String);
    fn pop(&mut self) -> Option<(i64, String)>;
    fn peek(&self) -> Option<(i64, String)>;
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool;
    fn clear(&mut self);
}

/// Trait defining the contract for sorted set data structures.
pub trait SortedSetDataStructureTrait: Send + Sync {
    fn add(&mut self, member: String, score: f64);
    fn remove(&mut self, member: &str) -> bool;
    fn score(&self, member: &str) -> Option<f64>;
    fn rank(&self, member: &str) -> Option<usize>;
    fn top(&self, n: usize) -> Vec<(String, f64)>;
    fn bottom(&self, n: usize) -> Vec<(String, f64)>;
    fn range_by_score(&self, min_score: f64, max_score: f64) -> Vec<(String, f64)>;
    fn len(&self) -> usize;
    fn clear(&mut self);
}

/// Trait defining the contract for fixed-capacity ring buffer data structures.
pub trait BufferDataStructureTrait: Send + Sync {
    fn push(&mut self, item: String);
    fn items(&self) -> Vec<String>;
    fn latest(&self, n: usize) -> Vec<String>;
    fn len(&self) -> usize;
    fn is_full(&self) -> bool;
    fn clear(&mut self);
}
