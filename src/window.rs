//! Window management for dynamic batching strategies.

/// Defines windowing behavior for streamed data.
pub trait Window<T> {
    /// Adds an item to the window.
    fn add(&mut self, item: T);
    /// Returns the current batch if the window is complete.
    fn batch(&self) -> Option<Vec<T>>;
    /// Clears the window.
    fn clear(&mut self);
    /// The current size of the window.
    fn size(&self) -> usize;
}

/// Fixed-size window for batching.
pub struct FixedWindow<T> {
    size: usize,
    items: Vec<T>,
}

impl<T> FixedWindow<T> {
    pub fn new(size: usize) -> Self {
        Self {
            size,
            items: Vec::with_capacity(size),
        }
    }
}

impl<T: Clone> Window<T> for FixedWindow<T> {
    fn add(&mut self, item: T) {
        if self.items.len() < self.size {
            self.items.push(item);
        }
    }

    fn batch(&self) -> Option<Vec<T>> {
        if self.items.len() == self.size {
            Some(self.items.clone())
        } else {
            None
        }
    }

    fn clear(&mut self) {
        self.items.clear();
    }

    fn size(&self) -> usize {
        self.items.len()
    }
}
