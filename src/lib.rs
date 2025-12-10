//! batchwise
//! Efficient batch processing of streaming machine learning data.

pub mod batching;
pub mod window;
pub mod windowed_batch;

// Re-export key structs and traits for ergonomic access
pub use batching::{Batcher, Batch};
pub use window::{DynamicWindow};
pub use windowed_batch::{WindowedBatcher};
