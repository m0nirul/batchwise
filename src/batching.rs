use crate::window::Window;
use crate::windowed_batch::{WindowedBatch, BatchStrategy};

pub struct Batcher<T> {
    strategy: BatchStrategy,
    buffer: Vec<T>,
}

impl<T> Batcher<T> {
    pub fn new(strategy: BatchStrategy) -> Self {
        Self {
            strategy,
            buffer: Vec::new(),
        }
    }

    pub fn ingest(&mut self, item: T) -> Option<WindowedBatch<T>> {
        self.buffer.push(item);
        if self.strategy.should_emit(&self.buffer) {
            let batch = WindowedBatch::from_buffer(&mut self.buffer);
            return Some(batch);
        }
        None
    }
}
