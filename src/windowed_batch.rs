pub enum BatchStrategy {
    Fixed(usize),
    Dynamic(Box<dyn Fn(&[impl std::fmt::Debug]) -> bool + Send + Sync>),
}

impl BatchStrategy {
    pub fn should_emit<T>(&self, buffer: &[T]) -> bool {
        match self {
            BatchStrategy::Fixed(n) => buffer.len() >= *n,
            BatchStrategy::Dynamic(f) => f(buffer),
        }
    }
}

pub struct WindowedBatch<T> {
    pub items: Vec<T>,
}

impl<T> WindowedBatch<T> {
    pub fn from_buffer(buffer: &mut Vec<T>) -> Self {
        let items = std::mem::take(buffer);
        Self { items }
    }
}
