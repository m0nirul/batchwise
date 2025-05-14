/// Provides windowed batching strategies for streaming data.
use crate::window::{Window, WindowConfig};

pub struct WindowedBatcher<T> {
    window: Window<T>,
    max_batch_size: usize,
}

impl<T> WindowedBatcher<T> {
    pub fn new(config: WindowConfig, max_batch_size: usize) -> Self {
        WindowedBatcher {
            window: Window::new(config),
            max_batch_size,
        }
    }

    pub fn push(&mut self, item: T) {
        self.window.push(item);
    }

    /// Try to build a batch; returns None if not enough data in the window.
    pub fn next_batch(&mut self) -> Option<Vec<T>> where T: Clone {
        if self.window.len() >= self.max_batch_size {
            let batch = self.window.drain(self.max_batch_size);
            Some(batch)
        } else {
            None
        }
    }
}
