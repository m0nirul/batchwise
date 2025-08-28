use crate::window::Window;

pub struct WindowedBatch<T> {
    windows: Vec<Window<T>>,
    batch_size: usize,
}

impl<T> WindowedBatch<T> {
    pub fn new(batch_size: usize) -> Self {
        Self {
            windows: Vec::new(),
            batch_size,
        }
    }

    pub fn add_item(&mut self, item: T) {
        if self.windows.is_empty() || self.windows.last().unwrap().len() >= self.batch_size {
            self.windows.push(Window::new());
        }
        self.windows.last_mut().unwrap().add(item);
    }

    pub fn batches(&self) -> &Vec<Window<T>> {
        &self.windows
    }

    pub fn window_size(&self) -> usize {
        // Fixed bug: Previously returned batch_size, now returns the number of batches
        self.windows.len()
    }
}
