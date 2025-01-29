# batchwise

Efficient, windowed input batching for streaming machine learning data in Rust. Designed for real-time and low-latency model serving applications.

## Installation

Add the library to your Cargo.toml:

```toml
[dependencies]
batchwise = "0.1.0"
```

Optionally enable ML crate features:

```toml
batchwise = { version = "0.1.0", features = ["ml-ndarray"] }
```

## Usage

Basic windowed batching:

```rust
use batchwise::{Batcher, BatchingStrategy, Batch};

let strategy = BatchingStrategy::FixedWindow { size: 5 };
let mut batcher = Batcher::new(strategy);

for data_point in stream_of_data_points() {
    if let Some(batch) = batcher.push(data_point) {
        // Feed batch to ML model
    }
}
```

Custom strategy, e.g., time-based window:

```rust
let strategy = BatchingStrategy::TimeWindow { duration_ms: 100 };
let mut batcher = Batcher::new(strategy);
```

Refer to docs and examples folder for advanced use cases and plug-in points for ML frameworks.

## Building & Running Tests

```bash
cargo build
cargo test
```

## License

MIT