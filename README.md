# drone-telemetry-ingestion-engine

A high-concurrency telemetry node built in Rust for sub-millisecond data ingestion. Implements a tokio-based asynchronous watchdog and zero-cost error handling to ensure deterministic safety in signal-denied environments.

## Key Features

- **Fearless Concurrency:** Uses `tokio::select!` to race network I/O against safety timers without data races.
- **Zero-Null Architecture:** Leverages `Option` and `Result` types to eradicate runtime NullReferenceExceptions.
- **High-Frequency Ingestion:** Optimized for UDP streams using non-blocking asynchronous sockets.

---

### Interview Talking Point

While I spent years in the C# ecosystem, I moved to Rust for defense applications because I need to guarantee that memory safety doesn't come at the cost of Garbage Collector pauses. In a flight control scenario, determinism is non-negotiable.
