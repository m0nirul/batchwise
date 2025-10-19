//! Windowed batch implementation for streaming ML data batching.

use crate::window::{Window, WindowStrategy};
use crate::batching::{Batch, BatchProcessor};

/// Represents a batch with an associated window.
#[derive(Debug, Clone)]
pub struct WindowedBatch<T> {
    /// The window in which the batch belongs.
    pub window: Window,
    /// The batched data items.
    pub data: Vec<T>,
}

impl<T> WindowedBatch<T> {
    /// Creates a new WindowedBatch with given window and data.
    pub fn new(window: Window, data: Vec<T>) -> Self {
        Self { window, data }
    }
}

/// A batch processor with windowing strategy support.
pub struct WindowedBatchProcessor<T, S: WindowStrategy> {
    strategy: S,
    buffer: Vec<T>,
    window: Option<Window>,
}

impl<T, S: WindowStrategy> WindowedBatchProcessor<T, S> {
    /// Creates a new windowed batch processor.
    pub fn new(strategy: S) -> Self {
        Self {
            strategy,
            buffer: Vec::new(),
            window: None,
        }
    }

    /// Ingests a new data item and forms batches by window.
    pub fn ingest(&mut self, item: T) -> Option<WindowedBatch<T>> {
        // Placeholder logic. In actual use, relies on window boundaries.
        self.buffer.push(item);
        // ...
        None
    }
}
