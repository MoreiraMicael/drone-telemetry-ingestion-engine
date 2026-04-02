# drone-telemetry-ingestion-engine

A high-concurrency telemetry node built in Rust for sub-millisecond data ingestion. Implements a tokio-based asynchronous watchdog and zero-cost error handling to ensure deterministic safety in signal-denied environments.

## Key Features

- **Fearless Concurrency:** Uses `tokio::select!` to race network I/O against safety timers without data races.
- **Zero-Null Architecture:** Leverages `Option` and `Result` types to eradicate runtime NullReferenceExceptions.
- **High-Frequency Ingestion:** Optimized for UDP streams using non-blocking asynchronous sockets.


## Telemetry Packet Format

Incoming UDP packets must be JSON objects with the following fields (all optional unless otherwise noted):

```
{
	"altitude": 120.5,                // Altitude in meters (f64)
	"battery": 87.0,                  // Battery percentage (0-100, f64)
	"gps": [40.1, -74.0, 120.5],      // GPS coordinates: [latitude, longitude, altitude] (f64, f64, f64)
	"orientation": [0.0, 0.0, 0.0],   // Orientation: [pitch, roll, yaw] in degrees (f64, f64, f64)
	"temperature": 22.5,              // Temperature in Celsius (f64)
	"signal_strength": -70.0,         // Signal strength (arbitrary units or dBm, f64)
	"timestamp": "2026-04-02T12:34:56Z" // ISO 8601 timestamp (String)
}
```

### Example

```
{
	"altitude": 350.0,
	"battery": 92.5,
	"gps": [40.7128, -74.0060, 350.0],
	"orientation": [2.0, 0.0, 180.0],
	"temperature": 21.0,
	"signal_strength": -65.0,
	"timestamp": "2026-04-02T12:34:56Z"
}
```

#### Field Descriptions
- **altitude**: Altitude in meters above sea level.
- **battery**: Battery charge as a percentage (0–100).
- **gps**: Array of latitude, longitude, and altitude (in meters).
- **orientation**: Array of pitch, roll, and yaw in degrees.
- **temperature**: Temperature in Celsius.
- **signal_strength**: Signal strength (arbitrary units or dBm).
- **timestamp**: ISO 8601 formatted timestamp of the telemetry reading.

### Interview Talking Point

While I spent years in the C# ecosystem, I moved to Rust for defense applications because I need to guarantee that memory safety doesn't come at the cost of Garbage Collector pauses. In a flight control scenario, determinism is non-negotiable.
