use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// Supported batching strategies for windowed input.
#[derive(Debug, Clone)]
pub enum BatchingStrategy {
	FixedWindow { size: usize },
	TimeWindow { duration_ms: u64 },
}

/// A single batch of items.
#[derive(Debug)]
pub struct Batch<T> {
	pub items: Vec<T>,
	pub created_at: Instant,
}

/// Batcher: collects items according to a windowed strategy.
pub struct Batcher<T> {
	strategy: BatchingStrategy,
	buffer: VecDeque<(Instant, T)>,
}

impl<T> Batcher<T> {
	pub fn new(strategy: BatchingStrategy) -> Self {
		Batcher {
			strategy,
			buffer: VecDeque::new(),
		}
	}

	/// Pushes an item. Returns Some(Batch) if a batch should be emitted.
	pub fn push(&mut self, item: T) -> Option<Batch<T>> {
		let now = Instant::now();
		self.buffer.push_back((now, item));

		match &self.strategy {
			BatchingStrategy::FixedWindow { size } => {
				if self.buffer.len() >= *size {
					let items: Vec<_> = self.buffer.drain(..*size).map(|(_, i)| i).collect();
					Some(Batch {
						items,
						created_at: now,
					})
				} else {
					None
				}
			}
			BatchingStrategy::TimeWindow { duration_ms } => {
				let window = Duration::from_millis(*duration_ms);
				let first = self.buffer.front().map(|(ts, _)| *ts);
				if let Some(first_time) = first {
					if now.duration_since(first_time) >= window {
						let items: Vec<_> = self.buffer.drain(..).map(|(_, i)| i).collect();
						Some(Batch {
							items,
							created_at: now,
						})
					} else {
						None
					}
				} else {
					None
				}
			}
		}
	}

	/// Manually flush remaining items as a batch.
	pub fn flush(&mut self) -> Option<Batch<T>> {
		if !self.buffer.is_empty() {
			let now = Instant::now();
			let items: Vec<_> = self.buffer.drain(..).map(|(_, i)| i).collect();
			Some(Batch {
				items,
				created_at: now,
			})
		} else {
			None
		}
	}
}
