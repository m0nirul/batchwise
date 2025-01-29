//! batchwise: Efficient batch processing for streaming ML data.

mod batching;
pub use batching::{Batcher, BatchingStrategy, Batch};
