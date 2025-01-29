use batchwise::{Batcher, BatchingStrategy};

#[test]
fn test_fixed_window_batching() {
	let mut batcher = Batcher::new(BatchingStrategy::FixedWindow { size: 3 });
	let mut batches = Vec::new();
	for i in 0..7 {
		if let Some(batch) = batcher.push(i) {
			batches.push(batch);
		}
	}
	assert_eq!(batches.len(), 2);
	assert_eq!(batches[0].items, vec![0, 1, 2]);
	assert_eq!(batches[1].items, vec![3, 4, 5]);
	assert!(batcher.flush().map_or(false, |b| b.items == vec![6]));
}

#[test]
fn test_time_window_batching() {
	let mut batcher = Batcher::new(BatchingStrategy::TimeWindow { duration_ms: 1 });
	assert!(batcher.push(1).is_none());
	std::thread::sleep(std::time::Duration::from_millis(2));
	assert!(batcher.push(2).is_some());
}