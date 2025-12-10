//! Provides core batching utilities for batchwise.

/// Trait for managing batches efficiently.
pub trait Batcher<T> {
    /// Adds an item to the current batch.
    fn push(&mut self, item: T);

    /// Returns current batch and clears it.
    fn take_batch(&mut self) -> Batch<T>;
}

/// Represents a batch of items.
pub struct Batch<T> {
    items: Vec<T>,
}

impl<T> Batch<T> {
    /// Creates a new batch from given items.
    pub fn new(items: Vec<T>) -> Self {
        Batch { items }
    }
    /// Returns number of items in batch.
    pub fn len(&self) -> usize {
        self.items.len()
    }
    /// Checks if batch is empty.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
    /// Exposes a reference to batch items.
    pub fn items(&self) -> &Vec<T> {
        &self.items
    }
}
