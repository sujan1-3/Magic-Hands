# Sandbox latency

Reproduce with `npm run benchmark` or `cargo run --locked --release -p magichands-core --example latency`.
The [harness](../crates/core/examples/latency.rs) uses the native Rust release
profile, a fixed scripted task, a fake session clock and a real monotonic timer.
The Windows CI job prints its own measurements on every run.

Local sample on a 12th Gen Intel Core i5-12450H, Windows x64, Rust 1.100.1 GNU.
The first 100 tasks warm the executable. The next 1,000 complete runs of **Save an article**
provide the following observations. Times are microseconds.

| Measurement | Samples | p50 | p95 |
| --- | ---: | ---: | ---: |
| Tier 1 check on a copy action | 1,000 | 1.5 | 2.6 |
| One stream, proposal or dispatch tick | 17,000 | 2.0 | 4.3 |
| Full task, including start, parse, policy, events and verification | 1,000 | 39.1 | 73.8 |

These figures describe this small in-memory workload on one machine. They
exclude WebAssembly marshaling, browser rendering, playback delays, network
access and model generation. At default playback the UI deliberately spaces
the 17 ticks about 310 ms apart so a person can watch and intervene.
